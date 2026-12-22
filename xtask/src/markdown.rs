//! The subset of markdown the guards need: which text is code or comment,
//! where the links are, where they point, and which anchors a page offers.
//!
//! This is a scanner, not a renderer. It follows CommonMark for fenced code
//! blocks, code spans, inline links and reference definitions, places each
//! line in its block quote and list item, and applies the anchor rule
//! published by GitHub (lower-case, spaces to hyphens, punctuation dropped,
//! duplicates suffixed `-1`, `-2`...).
//!
//! Known limits. On the strict side, where the guard objects to a page that
//! renders well: a link written in an indented code block or in a raw HTML
//! block is still checked as a link, though nobody can follow it; an HTML
//! comment that never closes hides nothing. On the lax side, where the guard
//! does not see a defect: raw HTML `href` and `src` attributes are not
//! links; an HTML block opened by a processing instruction, a declaration or
//! CDATA is read as prose; a fenced block opened in a list item runs to its
//! closing fence even past the end of the item; a heading's text is
//! approximated from its source (emoji short codes and named entities other
//! than the common five are kept as written).

use std::collections::HashMap;

/// A document with its non-prose regions replaced by spaces. Both views keep
/// the byte length and the line breaks of the source, so an offset or a line
/// number means the same thing in all three.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Masked {
    /// Fenced code blocks and HTML comments blanked.
    pub blocks: String,
    /// As `blocks`, with code spans blanked too.
    pub inline: String,
    /// The lines read outside fenced code, in order. A line that starts
    /// inside a code span or a comment running over several lines belongs to
    /// the line that opened it and has no record.
    pub lines: Vec<Line>,
}

impl Masked {
    /// The record of the line holding the byte at `offset`.
    fn line_at(&self, offset: usize) -> Option<&Line> {
        let after = self.lines.partition_point(|line| line.start <= offset);
        after.checked_sub(1).map(|index| &self.lines[index])
    }

    /// True when a renderer shows the text at `offset` as written.
    fn is_literal(&self, offset: usize) -> bool {
        self.line_at(offset).is_some_and(|line| line.literal)
    }
}

/// Where the block structure places one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// Offset of the first byte of the line.
    pub start: usize,
    /// Offset where its content starts: past the block-quote markers, the
    /// list markers and the indentation.
    pub content: usize,
    /// Columns of indentation relative to the list item holding the line.
    pub indent: usize,
    /// The line belongs to an indented code block or to a raw HTML block: a
    /// renderer shows it as written, and markdown in it is not markdown.
    pub literal: bool,
}

/// Blanks what a reader of the rendered page never sees as prose.
pub fn mask(text: &str) -> Masked {
    let src = text.as_bytes();
    let mut blocks = src.to_vec();
    let mut inline = src.to_vec();
    let mut lines = Vec::new();
    let mut structure = Structure::default();
    let mut pos = 0;
    while pos < src.len() {
        let end = line_end(src, pos);
        let (line, fence) = structure.place(src, pos, end);
        if let Some(fence) = fence {
            let close = fence_block_end(src, end, &fence);
            blank(&mut blocks, pos, close);
            blank(&mut inline, pos, close);
            pos = close + 1;
        } else {
            lines.push(line);
            pos = scan_inline(src, pos, &mut blocks, &mut inline);
        }
    }
    Masked {
        blocks: String::from_utf8_lossy(&blocks).into_owned(),
        inline: String::from_utf8_lossy(&inline).into_owned(),
        lines,
    }
}

/// What ends the raw HTML block a line opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HtmlEnd {
    BlankLine,
    /// The closing tag of `pre`, `script`, `style` or `textarea`.
    ClosingTag,
}

/// The block structure as the lines read so far leave it.
#[derive(Debug, Default)]
struct Structure {
    /// Column where the content of each open list item starts, innermost
    /// last.
    items: Vec<usize>,
    /// The previous line was text of a paragraph: an indented line continues
    /// it instead of opening a code block.
    paragraph: bool,
    /// The previous line was inside a block quote.
    quoted: bool,
    html: Option<HtmlEnd>,
    /// An HTML comment opened at the start of a line and never closed: a
    /// renderer shows nothing after it.
    unclosed_comment: bool,
}

/// Columns of the spaces and tabs at `line[from..]`, counted from column
/// `column`, and how many bytes they take. A tab stops every four columns.
fn indentation(line: &[u8], from: usize, column: usize) -> (usize, usize) {
    let mut reached = column;
    let mut bytes = 0;
    for byte in &line[from..] {
        match byte {
            b' ' => reached += 1,
            b'\t' => reached += 4 - reached % 4,
            _ => break,
        }
        bytes += 1;
    }
    (reached - column, bytes)
}

impl Structure {
    /// Places the line `src[start..end]` and, when it opens a fenced code
    /// block, gives the fence.
    fn place(&mut self, src: &[u8], start: usize, end: usize) -> (Line, Option<Fence>) {
        let line = &src[start..end];
        let mut at = 0;
        let mut quoted = false;
        loop {
            let spaces = line[at..].iter().take_while(|&&byte| byte == b' ').count();
            if spaces > 3 || line.get(at + spaces) != Some(&b'>') {
                break;
            }
            at += spaces + 1;
            if line.get(at) == Some(&b' ') {
                at += 1;
            }
            quoted = true;
        }
        if quoted != self.quoted {
            self.quoted = quoted;
            self.items.clear();
            self.paragraph = false;
        }
        let (mut column, bytes) = indentation(line, at, 0);
        at += bytes;
        let placed = |at: usize, indent: usize, literal: bool| Line {
            start,
            content: start + at,
            indent,
            literal,
        };
        if line[at..].iter().all(u8::is_ascii_whitespace) {
            self.paragraph = false;
            if self.html == Some(HtmlEnd::BlankLine) {
                self.html = None;
            }
            return (placed(at, 0, self.unclosed_comment), None);
        }
        while self.items.last().is_some_and(|&item| column < item) {
            self.items.pop();
        }
        let mut base = self.items.last().copied().unwrap_or(0);
        if self.unclosed_comment {
            return (placed(at, column - base, true), None);
        }
        if let Some(html) = self.html {
            if html == HtmlEnd::ClosingTag && closes_verbatim_tag(&line[at..]) {
                self.html = None;
            }
            return (placed(at, column - base, true), None);
        }
        // A list item opens here and its content starts on the same line.
        while column - base <= 3
            && let Some(width) = list_marker_width(&line[at..])
        {
            let (spaces, bytes) = indentation(line, at + width, column + width);
            let empty = line[at + width + bytes..]
                .iter()
                .all(u8::is_ascii_whitespace);
            // Five columns or more after the marker: the content starts one
            // column in and holds an indented code block.
            let (inside, skipped) = if empty || spaces >= 5 {
                (1, 1.min(bytes))
            } else {
                (spaces, bytes)
            };
            base = column + width + inside;
            self.items.push(base);
            self.paragraph = false;
            at += width + skipped;
            let (rest, bytes) = indentation(line, at, base);
            column = base + rest;
            at += bytes;
        }
        let content = &line[at..];
        let indent = column - base;
        if indent <= 3
            && let Some(fence) = fence_open(content)
        {
            self.paragraph = false;
            return (placed(at, indent, false), Some(fence));
        }
        let literal = if indent > 3 {
            !self.paragraph
        } else if content.starts_with(b"<!--") {
            self.unclosed_comment = find(src, start + at + 4, b"-->").is_none();
            self.unclosed_comment
        } else if let Some(html) = html_block_start(content, self.paragraph) {
            self.html = html;
            true
        } else {
            false
        };
        self.paragraph = !literal && !ends_a_paragraph(content);
        (placed(at, indent, literal), None)
    }
}

/// Width of the list marker (`-`, `*`, `+`, `1.`, `1)`) that starts `rest`.
/// A marker is followed by white space or by the end of the line.
fn list_marker_width(rest: &[u8]) -> Option<usize> {
    let width = match rest.first()? {
        b'-' | b'*' | b'+' => 1,
        byte if byte.is_ascii_digit() => {
            let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
            if digits > 9 || !matches!(rest.get(digits), Some(b'.' | b')')) {
                return None;
            }
            digits + 1
        }
        _ => return None,
    };
    match rest.get(width) {
        None | Some(b' ' | b'\t' | b'\r') => Some(width),
        _ => None,
    }
}

/// A heading or a rule: the line after it starts afresh, so an indented
/// line there is code and not the rest of a paragraph.
fn ends_a_paragraph(content: &[u8]) -> bool {
    let text = String::from_utf8_lossy(content);
    let body = text.trim();
    let rule = |mark: char| {
        body.chars().filter(|&c| c == mark).count() >= 3
            && body.chars().all(|c| c == mark || c == ' ' || c == '\t')
    };
    atx_heading(body).is_some() || ['-', '=', '*', '_'].into_iter().any(rule)
}

/// Tags whose content is shown as written up to their closing tag.
const VERBATIM_TAGS: [&str; 4] = ["pre", "script", "style", "textarea"];

/// Tags that open a raw HTML block wherever they start a line.
const BLOCK_TAGS: &[&str] = &[
    "address",
    "article",
    "aside",
    "base",
    "basefont",
    "blockquote",
    "body",
    "caption",
    "center",
    "col",
    "colgroup",
    "dd",
    "details",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hr",
    "html",
    "iframe",
    "legend",
    "li",
    "link",
    "main",
    "menu",
    "menuitem",
    "nav",
    "noframes",
    "ol",
    "optgroup",
    "option",
    "p",
    "param",
    "search",
    "section",
    "summary",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "title",
    "tr",
    "track",
    "ul",
];

/// The tag name that starts `content` (`<name` or `</name`), in lower case,
/// whether it is a closing tag, and what follows the name.
fn tag_name(content: &[u8]) -> Option<(String, bool, &[u8])> {
    let rest = content.strip_prefix(b"<")?;
    let (closing, rest) = match rest.strip_prefix(b"/") {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    if !rest.first()?.is_ascii_alphabetic() {
        return None;
    }
    let length = rest
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'-')
        .count();
    let name = String::from_utf8_lossy(&rest[..length]).to_ascii_lowercase();
    Some((name, closing, &rest[length..]))
}

fn closes_verbatim_tag(line: &[u8]) -> bool {
    let lower = line.to_ascii_lowercase();
    VERBATIM_TAGS.iter().any(|tag| {
        let closing = format!("</{tag}>");
        find(&lower, 0, closing.as_bytes()).is_some()
    })
}

/// Tells whether `content` opens a raw HTML block, and what ends the block
/// when it runs past this line. A tag that is no block-level tag opens one
/// only alone on its line and outside a paragraph.
fn html_block_start(content: &[u8], in_paragraph: bool) -> Option<Option<HtmlEnd>> {
    let (name, closing, after) = tag_name(content)?;
    let ends_name = matches!(after.first(), None | Some(b' ' | b'\t' | b'\r' | b'>'));
    if VERBATIM_TAGS.contains(&name.as_str()) {
        let opens = !closing && ends_name;
        return opens.then(|| (!closes_verbatim_tag(content)).then_some(HtmlEnd::ClosingTag));
    }
    if BLOCK_TAGS.contains(&name.as_str()) {
        return (ends_name || after.starts_with(b"/>")).then_some(Some(HtmlEnd::BlankLine));
    }
    let close = after.iter().position(|&byte| byte == b'>')?;
    let whole_tag = ends_name || after.starts_with(b"/");
    let alone = after[close + 1..].iter().all(u8::is_ascii_whitespace);
    (whole_tag && alone && !in_paragraph).then_some(Some(HtmlEnd::BlankLine))
}

/// Index of the line feed ending the line that starts at `from`, or the
/// length of the source for a last line without one.
fn line_end(src: &[u8], from: usize) -> usize {
    src[from..]
        .iter()
        .position(|&byte| byte == b'\n')
        .map_or(src.len(), |offset| from + offset)
}

/// Replaces `buffer[from..to]` by spaces, keeping line feeds.
fn blank(buffer: &mut [u8], from: usize, to: usize) {
    let to = to.min(buffer.len());
    for byte in &mut buffer[from..to] {
        if *byte != b'\n' {
            *byte = b' ';
        }
    }
}

struct Fence {
    marker: u8,
    len: usize,
}

/// Strips indentation and block-quote markers, whatever their number.
fn container_prefix(line: &[u8]) -> &[u8] {
    let skip = line
        .iter()
        .take_while(|&&byte| matches!(byte, b' ' | b'\t' | b'>'))
        .count();
    &line[skip..]
}

/// True when the line could open a fence at some depth of containers. The
/// search for the end of a code span stops there, whatever the indentation.
fn looks_like_a_fence(line: &[u8]) -> bool {
    let rest = container_prefix(line);
    let rest = match list_marker_width(rest) {
        Some(width) => container_prefix(&rest[width..]),
        None => rest,
    };
    fence_open(rest).is_some()
}

/// Counts the fence characters opening `rest`.
fn fence_run(rest: &[u8], marker: u8) -> usize {
    rest.iter().take_while(|&&byte| byte == marker).count()
}

/// The fence that `rest` opens, `rest` being the content of a line once its
/// containers are set aside.
fn fence_open(rest: &[u8]) -> Option<Fence> {
    let marker = *rest.first()?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let len = fence_run(rest, marker);
    if len < 3 {
        return None;
    }
    // A backtick fence carries no backtick in its info string: such a line
    // is a code span.
    if marker == b'`' && rest[len..].contains(&b'`') {
        return None;
    }
    Some(Fence { marker, len })
}

fn fence_close(line: &[u8], fence: &Fence) -> bool {
    let rest = container_prefix(line);
    let len = fence_run(rest, fence.marker);
    len >= fence.len && rest[len..].iter().all(u8::is_ascii_whitespace)
}

/// End of the fenced block whose opening line ends at `open_end`: the end of
/// its closing line, or the end of the source for a fence left open.
fn fence_block_end(src: &[u8], open_end: usize, fence: &Fence) -> usize {
    let mut next = open_end + 1;
    while next < src.len() {
        let end = line_end(src, next);
        if fence_close(&src[next..end], fence) {
            return end;
        }
        next = end + 1;
    }
    src.len()
}

/// Scans prose from `start` to the end of its line, blanking code spans and
/// closed HTML comments, both of which may run over several lines. Returns
/// where the next line starts.
fn scan_inline(src: &[u8], start: usize, blocks: &mut [u8], inline: &mut [u8]) -> usize {
    let mut k = start;
    while k < src.len() {
        match src[k] {
            b'\n' => return k + 1,
            // An escaped character opens nothing.
            b'\\' if src.get(k + 1).is_some_and(|&next| next != b'\n') => k += 2,
            b'`' => {
                let run = fence_run(&src[k..], b'`');
                match code_span_close(src, k + run, run) {
                    Some(close) => {
                        blank(inline, k, close + run);
                        k = close + run;
                    }
                    None => k += run,
                }
            }
            // A comment that never closes is text.
            b'<' if src[k..].starts_with(b"<!--") => match find(src, k + 4, b"-->") {
                Some(at) => {
                    blank(blocks, k, at + 3);
                    blank(inline, k, at + 3);
                    k = at + 3;
                }
                None => k += 4,
            },
            _ => k += 1,
        }
    }
    src.len()
}

/// Start of the backtick run closing a code span opened by `run` backticks,
/// searched within the paragraph: a blank line or a fence ends the search.
fn code_span_close(src: &[u8], from: usize, run: usize) -> Option<usize> {
    let mut k = from;
    while k < src.len() {
        match src[k] {
            b'`' => {
                let len = fence_run(&src[k..], b'`');
                if len == run {
                    return Some(k);
                }
                k += len;
            }
            b'\n' => {
                let next = k + 1;
                let line = &src[next..line_end(src, next)];
                if line.iter().all(u8::is_ascii_whitespace) || looks_like_a_fence(line) {
                    return None;
                }
                k = next;
            }
            _ => k += 1,
        }
    }
    None
}

fn find(src: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from > src.len() {
        return None;
    }
    src[from..]
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|offset| from + offset)
}

/// True when the byte at `at` follows an odd number of backslashes.
fn is_escaped(src: &[u8], at: usize) -> bool {
    let backslashes = src[..at]
        .iter()
        .rev()
        .take_while(|&&byte| byte == b'\\')
        .count();
    backslashes % 2 == 1
}

fn line_of(src: &[u8], offset: usize) -> usize {
    1 + src[..offset].iter().filter(|&&byte| byte == b'\n').count()
}

/// A link as written in a markdown source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// 1-based line of the link (of its definition for a reference link).
    pub line: usize,
    /// The destination as written, escapes resolved, not percent-decoded.
    pub dest: String,
    /// True when a reader can follow it: an inline link whose text shows a
    /// letter or a digit, or a reference definition that the page uses with
    /// such a text, outside indented code and raw HTML blocks. An image is
    /// not navigable.
    pub navigable: bool,
}

/// Every link outside fenced code blocks, HTML comments and code spans.
pub fn links(text: &str) -> Vec<Link> {
    let masked = mask(text);
    let page = Page {
        src: masked.inline.as_bytes(),
        raw: text.as_bytes(),
        masked: &masked,
    };
    let mut found = inline_links(&page);
    found.extend(reference_links(&page));
    found.sort_by_key(|link| link.line);
    found
}

/// A page under scan: the masked source in which links are searched, the
/// source as written, of the same length, and the place of each line.
struct Page<'a> {
    src: &'a [u8],
    raw: &'a [u8],
    masked: &'a Masked,
}

impl Page<'_> {
    /// True when the link text `raw[open + 1..close]` shows something to
    /// follow, on a line that a renderer reads as markdown.
    fn shows(&self, open: usize, close: usize) -> bool {
        !self.masked.is_literal(open) && shows_text(&self.raw[open + 1..close])
    }
}

/// True when the text shows a letter or a digit once its HTML tags and its
/// character references are set aside.
fn shows_text(raw: &[u8]) -> bool {
    let chars: Vec<char> = String::from_utf8_lossy(raw).chars().collect();
    let mut k = 0;
    while k < chars.len() {
        if chars[k] == '<'
            && let Some(end) = html_tag_end(&chars, k)
        {
            k = end;
        } else if chars[k] == '&'
            && let Some(length) = character_reference_len(&chars[k..])
        {
            k += length;
        } else if chars[k].is_alphanumeric() {
            return true;
        } else {
            k += 1;
        }
    }
    false
}

/// Length of the character reference (`&name;`, `&#38;`, `&#x26;`) that
/// starts `chars`.
fn character_reference_len(chars: &[char]) -> Option<usize> {
    let end = chars.iter().take(34).position(|&c| c == ';')?;
    let name = &chars[1..end];
    let well_formed = match name {
        ['#', 'x' | 'X', hex @ ..] => !hex.is_empty() && hex.iter().all(char::is_ascii_hexdigit),
        ['#', digits @ ..] => !digits.is_empty() && digits.iter().all(char::is_ascii_digit),
        letters => !letters.is_empty() && letters.iter().all(char::is_ascii_alphanumeric),
    };
    well_formed.then_some(end + 1)
}

fn inline_links(page: &Page) -> Vec<Link> {
    let src = page.src;
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(close) = find(src, from, b"](") {
        from = close + 2;
        if is_escaped(src, close) {
            continue;
        }
        let Some(open) = matching_open_bracket(src, close) else {
            continue;
        };
        let Some(dest) = inline_destination(src, close + 2) else {
            continue;
        };
        let image = open > 0 && src[open - 1] == b'!';
        out.push(Link {
            line: line_of(src, close),
            dest,
            navigable: !image && page.shows(open, close),
        });
    }
    out
}

/// The `[` matching the `]` at `close`, searched back within the paragraph.
fn matching_open_bracket(src: &[u8], close: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut k = close;
    while k > 0 {
        k -= 1;
        match src[k] {
            b']' if !is_escaped(src, k) => depth += 1,
            b'[' if !is_escaped(src, k) => {
                if depth == 0 {
                    return Some(k);
                }
                depth -= 1;
            }
            b'\n' => {
                let start = src[..k]
                    .iter()
                    .rposition(|&byte| byte == b'\n')
                    .map_or(0, |at| at + 1);
                if src[start..k].iter().all(u8::is_ascii_whitespace) {
                    return None;
                }
            }
            _ => {}
        }
    }
    None
}

/// Parses `dest`, `<dest>` or `dest "title"` after the `(` of an inline
/// link. `None` when what follows is not a link destination. The
/// destination may start on the next line, after one line break.
fn inline_destination(src: &[u8], from: usize) -> Option<String> {
    let blanks = |from: usize| {
        from + src[from..]
            .iter()
            .take_while(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
            .count()
    };
    let mut k = blanks(from);
    if src.get(k) == Some(&b'\n') {
        k = blanks(k + 1);
    }
    let mut dest = Vec::new();
    if src.get(k) == Some(&b'<') {
        let end = k
            + 1
            + src[k + 1..]
                .iter()
                .position(|&byte| matches!(byte, b'>' | b'\n'))?;
        if src[end] != b'>' {
            return None;
        }
        dest.extend_from_slice(&src[k + 1..end]);
        k = end + 1;
    } else {
        let mut depth = 0usize;
        while k < src.len() {
            match src[k] {
                b'\\' if src.get(k + 1).is_some_and(u8::is_ascii_punctuation) => {
                    dest.push(src[k + 1]);
                    k += 2;
                    continue;
                }
                b'(' => depth += 1,
                b')' => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                byte if byte.is_ascii_whitespace() => break,
                _ => {}
            }
            dest.push(src[k]);
            k += 1;
        }
    }
    while src.get(k).is_some_and(u8::is_ascii_whitespace) {
        k += 1;
    }
    match src.get(k) {
        Some(b')' | b'"' | b'\'' | b'(') => Some(String::from_utf8_lossy(&dest).into_owned()),
        _ => None,
    }
}

struct Definition {
    offset: usize,
    label: String,
    dest: String,
}

/// Reference definitions (`[label]: dest`), each navigable when the page
/// refers to its label. A definition starts a line of prose, in a block
/// quote and in a list item too, at an indentation of three columns or less.
fn reference_links(page: &Page) -> Vec<Link> {
    let src = page.src;
    let definitions: Vec<Definition> = page
        .masked
        .lines
        .iter()
        .filter(|line| line.indent <= 3)
        .filter_map(|line| reference_definition(src, line.content, line_end(src, line.start)))
        .collect();
    let offsets: Vec<usize> = definitions.iter().map(|def| def.offset).collect();
    definitions
        .iter()
        .map(|definition| Link {
            line: line_of(src, definition.offset),
            dest: definition.dest.clone(),
            navigable: !page.masked.is_literal(definition.offset)
                && label_is_used(page, &definition.label, &offsets),
        })
        .collect()
}

/// The definition whose label opens at `start`, on the line ending at `end`.
fn reference_definition(src: &[u8], start: usize, end: usize) -> Option<Definition> {
    let line = &src[start..end];
    if line.first() != Some(&b'[') {
        return None;
    }
    let close = (1..line.len()).find(|&at| line[at] == b']' && !is_escaped(line, at))?;
    if line.get(close + 1) != Some(&b':') {
        return None;
    }
    let label = &line[1..close];
    // A label starting with `^` is a footnote, not a link.
    if label.first() == Some(&b'^') || label.contains(&b'[') {
        return None;
    }
    let label = normalize_label(&String::from_utf8_lossy(label));
    if label.is_empty() {
        return None;
    }
    let mut rest = line[close + 2..].trim_ascii_start();
    if rest.is_empty() && end < src.len() {
        // The destination sits on the next line, inside the same containers.
        let next = &src[end + 1..line_end(src, end + 1)];
        rest = container_prefix(next);
    }
    let dest = if rest.first() == Some(&b'<') {
        let end = rest.iter().position(|&byte| byte == b'>')?;
        &rest[1..end]
    } else {
        let len = rest
            .iter()
            .take_while(|byte| !byte.is_ascii_whitespace())
            .count();
        &rest[..len]
    };
    if dest.is_empty() && rest.first() != Some(&b'<') {
        return None;
    }
    Some(Definition {
        offset: start,
        label,
        dest: String::from_utf8_lossy(dest).into_owned(),
    })
}

/// Labels match without regard to case or to the amount of white space.
fn normalize_label(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// True when `[label]` appears as a reference a reader can follow: not at a
/// definition, not as the text of an inline link, not as an image, and with
/// a text that shows.
fn label_is_used(page: &Page, label: &str, definitions: &[usize]) -> bool {
    let src = page.src;
    let mut k = 0;
    while k < src.len() {
        if src[k] != b'[' || is_escaped(src, k) {
            k += 1;
            continue;
        }
        let open = k;
        let Some(close) = (open + 1..src.len()).find(|&at| matches!(src[at], b'[' | b']')) else {
            return false;
        };
        k = close;
        if src[close] != b']' {
            continue;
        }
        let content = normalize_label(&String::from_utf8_lossy(&src[open + 1..close]));
        let image = open > 0 && src[open - 1] == b'!';
        let inline_text = src.get(close + 1) == Some(&b'(');
        if content != label || image || inline_text || definitions.contains(&open) {
            continue;
        }
        // In `[text][label]` the reader sees the text, not the label.
        let text_open = (open > 0 && src[open - 1] == b']')
            .then(|| matching_open_bracket(src, open - 1))
            .flatten();
        let shown = match text_open {
            Some(text_open) => page.shows(text_open, open - 1),
            None => page.shows(open, close),
        };
        if shown {
            return true;
        }
    }
    false
}

/// Where a link destination leads, seen from the file that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A scheme (`https:`, `mailto:`...) or a protocol-relative `//host`.
    External,
    /// Nothing between the parentheses.
    Empty,
    /// More `..` than there are directories above the file.
    Escapes,
    /// The page itself, with the fragment it names.
    SamePage { fragment: Option<String> },
    /// A path from the repository top level, `.` and `..` resolved.
    Path {
        path: String,
        /// The destination ends with `/`: only a directory satisfies it.
        directory: bool,
        fragment: Option<String>,
    },
}

/// Resolves `dest`, written in the file `from`, the way GitHub does: relative
/// to the directory of the file, or to the top level when it starts with `/`.
pub fn resolve(from: &str, dest: &str) -> Target {
    let dest = dest.trim();
    if dest.is_empty() {
        return Target::Empty;
    }
    if dest.starts_with("//") || has_scheme(dest) {
        return Target::External;
    }
    let (before_fragment, fragment) = match dest.split_once('#') {
        Some((before, fragment)) => (before, Some(percent_decode(fragment))),
        None => (dest, None),
    };
    let raw_path = before_fragment
        .split_once('?')
        .map_or(before_fragment, |(path, _)| path);
    if raw_path.is_empty() {
        return Target::SamePage { fragment };
    }
    let mut parts: Vec<String> = Vec::new();
    if !raw_path.starts_with('/')
        && let Some((dir, _)) = from.rsplit_once('/')
    {
        parts.extend(dir.split('/').map(str::to_string));
    }
    // The path is split where it is written with a slash: an escaped slash
    // (`%2F`) separates nothing and stays as written.
    for part in raw_path.split('/') {
        match decode(part, true).as_str() {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Target::Escapes;
                }
            }
            name => parts.push(name.to_string()),
        }
    }
    Target::Path {
        path: parts.join("/"),
        directory: raw_path.ends_with('/'),
        fragment,
    }
}

/// `scheme:` with a scheme of two characters or more, so that a drive
/// letter is not taken for one.
fn has_scheme(dest: &str) -> bool {
    let Some((scheme, _)) = dest.split_once(':') else {
        return false;
    };
    scheme.len() >= 2
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
}

/// Decodes `%XX`; a `%` that does not start an escape stays as written.
pub fn percent_decode(text: &str) -> String {
    decode(text, false)
}

/// As [`percent_decode`]; with `keep_slash` an escaped slash stays escaped.
fn decode(text: &str, keep_slash: bool) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut k = 0;
    while k < bytes.len() {
        if bytes[k] == b'%'
            && let Some(hex) = bytes.get(k + 1..k + 3)
            && let Some(byte) = hex_byte(hex)
            && !(keep_slash && byte == b'/')
        {
            out.push(byte);
            k += 3;
        } else {
            out.push(bytes[k]);
            k += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_byte(hex: &[u8]) -> Option<u8> {
    let high = (hex[0] as char).to_digit(16)?;
    let low = (hex[1] as char).to_digit(16)?;
    u8::try_from(high * 16 + low).ok()
}

/// Every fragment a link to this page may name: one anchor per heading, by
/// GitHub's rule, plus the `id` and `name` attributes of raw HTML tags.
pub fn anchors(text: &str) -> Vec<String> {
    let masked = mask(text);
    let mut occurrences: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::new();
    for heading in headings(&masked.blocks) {
        let base = slug(&plain_text(&heading));
        let mut anchor = base.clone();
        // A repeated anchor takes the first free `-N` suffix.
        while occurrences.contains_key(&anchor) {
            let count = occurrences.entry(base.clone()).or_insert(0);
            *count += 1;
            anchor = format!("{base}-{count}");
        }
        occurrences.insert(anchor.clone(), 0);
        out.push(anchor);
    }
    out.extend(html_anchor_ids(&masked.inline));
    out
}

/// GitHub's anchor rule: lower-case, every space becomes a hyphen, and every
/// character that is not a letter, a digit, a hyphen or an underscore is
/// dropped. Hyphens are never merged.
pub fn slug(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// The source text of every heading, in document order: ATX (`# Title`) and
/// setext (a paragraph underlined with `===` or `---`). A YAML front matter
/// block is not prose.
fn headings(blocks: &str) -> Vec<String> {
    let lines: Vec<&str> = blocks.lines().collect();
    let start = front_matter_end(&lines);
    let mut out = Vec::new();
    let mut paragraph: Vec<&str> = Vec::new();
    for line in &lines[start..] {
        let indent = line.chars().take_while(|&c| c == ' ').count();
        let mut body = line.trim();
        if body.starts_with('>') {
            body = body.trim_start_matches(['>', ' ']);
        }
        if body.is_empty() {
            paragraph.clear();
            continue;
        }
        if indent <= 3 {
            if let Some(content) = atx_heading(body) {
                out.push(content.to_string());
                paragraph.clear();
                continue;
            }
            if is_setext_underline(body) {
                if !paragraph.is_empty() {
                    out.push(paragraph.join(" "));
                }
                paragraph.clear();
                continue;
            }
        }
        let continues_paragraph = !paragraph.is_empty();
        if starts_other_block(body) || (indent > 3 && !continues_paragraph) {
            paragraph.clear();
        } else {
            paragraph.push(body);
        }
    }
    out
}

/// Number of leading lines taken by a `---` ... `---` front matter block.
fn front_matter_end(lines: &[&str]) -> usize {
    if lines.first().map(|line| line.trim_end()) != Some("---") {
        return 0;
    }
    lines
        .iter()
        .skip(1)
        .position(|line| matches!(line.trim_end(), "---" | "..."))
        .map_or(0, |offset| offset + 2)
}

fn atx_heading(body: &str) -> Option<&str> {
    let level = body.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &body[level..];
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let content = rest.trim();
    // A closing run of `#` belongs to the syntax when a space precedes it.
    let unclosed = content.trim_end_matches('#');
    if unclosed.len() < content.len() && (unclosed.is_empty() || unclosed.ends_with([' ', '\t'])) {
        return Some(unclosed.trim_end());
    }
    Some(content)
}

fn is_setext_underline(body: &str) -> bool {
    body.chars().all(|c| c == '=') || body.chars().all(|c| c == '-')
}

/// A list item or a table row: its text is not a paragraph a setext
/// underline could turn into a heading.
fn starts_other_block(body: &str) -> bool {
    let bullet = body.starts_with("- ") || body.starts_with("* ") || body.starts_with("+ ");
    let digits = body.chars().take_while(char::is_ascii_digit).count();
    let ordered = digits > 0 && body[digits..].starts_with([')', '.']);
    bullet || ordered || body.starts_with('|')
}

/// The text a reader sees for a heading: markup removed, contents kept.
/// The flag marks a character as literal: it came from a code span or an
/// escape and is never read as markup again.
fn plain_text(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let mut out: Vec<(char, bool)> = Vec::new();
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        match c {
            '\\' if chars.get(k + 1).is_some_and(char::is_ascii_punctuation) => {
                out.push((chars[k + 1], true));
                k += 2;
            }
            '`' => {
                let run = chars[k..].iter().take_while(|&&c| c == '`').count();
                match char_code_span_close(&chars, k + run, run) {
                    Some(close) => {
                        let content = trim_code_span(&chars[k + run..close]);
                        out.extend(content.iter().map(|&c| (c, true)));
                        k = close + run;
                    }
                    None => {
                        out.extend(std::iter::repeat_n(('`', true), run));
                        k += run;
                    }
                }
            }
            // An image shows no text.
            '!' if chars.get(k + 1) == Some(&'[') => match link_end(&chars, k + 1) {
                Some(end) => k = end,
                None => {
                    out.push((c, false));
                    k += 1;
                }
            },
            // The destination or the label after a link text is not shown.
            ']' => {
                k = match chars.get(k + 1) {
                    Some('(') => balanced_close(&chars, k + 1, '(', ')').map_or(k + 1, |at| at + 1),
                    Some('[') => balanced_close(&chars, k + 1, '[', ']').map_or(k + 1, |at| at + 1),
                    _ => k + 1,
                };
            }
            '<' => match html_tag_end(&chars, k) {
                Some(end) => k = end,
                None => {
                    out.push((c, false));
                    k += 1;
                }
            },
            '&' => match known_entity_len(&chars[k..]) {
                Some(len) => k += len,
                None => {
                    out.push((c, false));
                    k += 1;
                }
            },
            _ => {
                out.push((c, false));
                k += 1;
            }
        }
    }
    strip_underscore_emphasis(&out)
}

fn char_code_span_close(chars: &[char], from: usize, run: usize) -> Option<usize> {
    let mut k = from;
    while k < chars.len() {
        if chars[k] == '`' {
            let len = chars[k..].iter().take_while(|&&c| c == '`').count();
            if len == run {
                return Some(k);
            }
            k += len;
        } else {
            k += 1;
        }
    }
    None
}

/// A code span drops one space on each side when it has both and is not
/// made of spaces only.
fn trim_code_span(content: &[char]) -> &[char] {
    let padded = content.len() >= 2
        && content.first() == Some(&' ')
        && content.last() == Some(&' ')
        && content.iter().any(|&c| c != ' ');
    if padded {
        &content[1..content.len() - 1]
    } else {
        content
    }
}

/// Index of the bracket closing the one at `open`, nesting respected.
fn balanced_close(chars: &[char], open: usize, opening: char, closing: char) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, &c) in chars[open..].iter().enumerate() {
        if c == opening {
            depth += 1;
        } else if c == closing {
            depth -= 1;
            if depth == 0 {
                return Some(open + offset);
            }
        }
    }
    None
}

/// End of the `[text](dest)` or `[text][label]` starting at the `[` at `open`.
fn link_end(chars: &[char], open: usize) -> Option<usize> {
    let text_end = balanced_close(chars, open, '[', ']')?;
    match chars.get(text_end + 1) {
        Some('(') => balanced_close(chars, text_end + 1, '(', ')').map(|at| at + 1),
        Some('[') => balanced_close(chars, text_end + 1, '[', ']').map(|at| at + 1),
        _ => None,
    }
}

/// End of the HTML tag starting at `open`. An autolink (`<https://...>`) is
/// not a tag: its text is shown.
fn html_tag_end(chars: &[char], open: usize) -> Option<usize> {
    let mut k = open + 1;
    if chars.get(k) == Some(&'/') {
        k += 1;
    }
    if !chars.get(k).is_some_and(char::is_ascii_alphabetic) {
        return None;
    }
    while chars
        .get(k)
        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '-')
    {
        k += 1;
    }
    if !chars
        .get(k)
        .is_some_and(|c| c.is_whitespace() || matches!(c, '>' | '/'))
    {
        return None;
    }
    chars[k..]
        .iter()
        .position(|&c| c == '>')
        .map(|offset| k + offset + 1)
}

/// Length of a character reference whose character GitHub's rule drops
/// anyway, so that removing the reference gives the same anchor.
fn known_entity_len(chars: &[char]) -> Option<usize> {
    const ENTITIES: [&str; 7] = [
        "&amp;", "&lt;", "&gt;", "&quot;", "&apos;", "&#39;", "&nbsp;",
    ];
    ENTITIES
        .iter()
        .find(|entity| {
            chars.len() >= entity.len() && chars.iter().zip(entity.chars()).all(|(a, b)| *a == b)
        })
        .map(|entity| entity.len())
}

/// Removes the underscores that mark emphasis (`_text_`, `__text__`). An
/// underscore inside a word, or left without its pair, is text and stays:
/// it is the one markup character GitHub's rule keeps in an anchor.
fn strip_underscore_emphasis(chars: &[(char, bool)]) -> String {
    let is_marker = |at: usize| chars[at] == ('_', false);
    let mut removed = vec![false; chars.len()];
    let mut openers: Vec<(usize, usize)> = Vec::new();
    let mut k = 0;
    while k < chars.len() {
        if !is_marker(k) {
            k += 1;
            continue;
        }
        let start = k;
        while k < chars.len() && is_marker(k) {
            k += 1;
        }
        let before = start.checked_sub(1).map(|at| chars[at].0);
        let after = chars.get(k).map(|pair| pair.0);
        let boundary = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        let opens = after.is_some_and(|c| !c.is_whitespace()) && boundary(before);
        let closes = before.is_some_and(|c| !c.is_whitespace()) && boundary(after);
        if closes && let Some((open_start, open_end)) = openers.pop() {
            removed[open_start..open_end].fill(true);
            removed[start..k].fill(true);
        } else if opens {
            openers.push((start, k));
        }
    }
    chars
        .iter()
        .zip(&removed)
        .filter(|(_, removed)| !**removed)
        .map(|(pair, _)| pair.0)
        .collect()
}

/// Values of the `id` and `name` attributes of raw HTML tags: the explicit
/// anchors a page can declare.
fn html_anchor_ids(inline: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in inline.lines() {
        let mut rest = line;
        while let Some(open) = rest.find('<') {
            let after = &rest[open + 1..];
            let Some(close) = after.find('>') else {
                break;
            };
            let tag = &after[..close];
            for attribute in ["id", "name"] {
                out.extend(attribute_value(tag, attribute));
            }
            rest = &after[close + 1..];
        }
    }
    out
}

/// The quoted value of ` attribute="..."` inside a tag.
fn attribute_value(tag: &str, attribute: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let needle = format!(" {attribute}={quote}");
        if let Some(at) = tag.find(&needle) {
            let value = &tag[at + needle.len()..];
            if let Some(end) = value.find(quote) {
                return Some(value[..end].to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dests(text: &str) -> Vec<String> {
        links(text).into_iter().map(|link| link.dest).collect()
    }

    #[test]
    fn mask_keeps_length_and_line_breaks() {
        let text = "a `b` c\n```\ncode é\n```\n<!-- x\ny -->z\n";
        let masked = mask(text);
        assert_eq!(masked.blocks.len(), text.len());
        assert_eq!(masked.inline.len(), text.len());
        assert_eq!(
            masked.inline.matches('\n').count(),
            text.matches('\n').count()
        );
        assert_eq!(masked.blocks.lines().next(), Some("a `b` c"));
        assert_eq!(masked.inline.lines().next(), Some("a     c"));
        assert_eq!(masked.inline.lines().last(), Some("     z"));
    }

    #[test]
    fn a_link_in_prose_is_found_with_its_line() {
        let found = links("intro\n\nsee [the guide](docs/guide.md) now\n");
        assert_eq!(
            found,
            vec![Link {
                line: 3,
                dest: "docs/guide.md".to_string(),
                navigable: true
            }]
        );
    }

    #[test]
    fn a_link_inside_a_backtick_fence_is_ignored() {
        assert_eq!(dests("```md\n[x](gone.md)\n```\n"), Vec::<String>::new());
        // A blank line ends a code span, never a fenced block.
        assert_eq!(
            dests("```md\n\n[x](gone.md)\n\n```\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_link_inside_a_tilde_fence_is_ignored() {
        assert_eq!(dests("~~~\n[x](gone.md)\n~~~\n"), Vec::<String>::new());
    }

    #[test]
    fn a_fence_closes_only_on_a_fence_at_least_as_long() {
        let text = "````\n```\n[x](inside.md)\n```\n````\n[y](outside.md)\n";
        assert_eq!(dests(text), vec!["outside.md"]);
    }

    #[test]
    fn a_tilde_fence_is_not_closed_by_backticks() {
        let text = "~~~\n```\n[x](inside.md)\n~~~\n[y](outside.md)\n";
        assert_eq!(dests(text), vec!["outside.md"]);
    }

    #[test]
    fn a_fence_left_open_hides_the_rest_of_the_page() {
        assert_eq!(dests("```\n[x](inside.md)\n"), Vec::<String>::new());
    }

    #[test]
    fn a_fence_under_a_list_item_or_a_quote_is_a_fence() {
        let nested = "1. step\n\n    ```sh\n    [x](inside.md)\n    ```\n\n[y](after.md)\n";
        assert_eq!(dests(nested), vec!["after.md"]);
        let quoted = "> ```\n> [x](inside.md)\n> ```\n[y](after.md)\n";
        assert_eq!(dests(quoted), vec!["after.md"]);
        let quoted_tildes = "> ~~~\n> [x](inside.md)\n> ~~~\n[y](after.md)\n";
        assert_eq!(dests(quoted_tildes), vec!["after.md"]);
        let first_line = "- ```\n  [x](inside.md)\n  ```\n[y](after.md)\n";
        assert_eq!(dests(first_line), vec!["after.md"]);
        let first_line_tildes = "- ~~~\n  [x](inside.md)\n  ~~~\n[y](after.md)\n";
        assert_eq!(dests(first_line_tildes), vec!["after.md"]);
    }

    #[test]
    fn a_link_inside_inline_code_is_ignored() {
        assert_eq!(dests("use `[x](gone.md)` here\n"), Vec::<String>::new());
        assert_eq!(
            dests("use ``a ` [x](gone.md)`` here\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_code_span_running_over_two_lines_is_ignored() {
        assert_eq!(
            dests("use `[x](gone.md)\nstill code` here\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_lone_backtick_does_not_hide_the_links_after_it() {
        assert_eq!(dests("a ` b [x](kept.md)\n\nc ` d\n"), vec!["kept.md"]);
        assert_eq!(
            dests("a ` b\n```\ncode ` here\n```\n[x](kept.md)\n"),
            vec!["kept.md"]
        );
    }

    #[test]
    fn an_escaped_backtick_opens_no_code_span() {
        assert_eq!(dests("a \\` [x](kept.md) ` b\n"), vec!["kept.md"]);
    }

    #[test]
    fn a_link_inside_an_html_comment_is_ignored() {
        assert_eq!(
            dests("<!-- [x](gone.md) -->\n[y](kept.md)\n"),
            vec!["kept.md"]
        );
        assert_eq!(
            dests("<!--\n[x](gone.md)\n-->\n[y](kept.md)\n"),
            vec!["kept.md"]
        );
    }

    #[test]
    fn a_comment_that_never_closes_hides_nothing() {
        assert_eq!(
            dests("text <!-- not closed\n\n[x](gone.md)\n"),
            vec!["gone.md"]
        );
        assert_eq!(
            dests("text <!-- not closed\n[x](gone.md)\n```\n[y](inside.md)\n```\n"),
            vec!["gone.md"]
        );
        // At the start of a line it opens a raw HTML block that never ends:
        // nothing after it is markdown, and all of it is still checked.
        assert_eq!(
            dests("<!-- not closed\n[x](gone.md)\n```\n[y](shown.md)\n```\n"),
            vec!["gone.md", "shown.md"]
        );
        // A closed one after it still hides its own content.
        assert_eq!(
            dests("a <!-- open [x](seen.md) <!-- b [y](hidden.md) --> [z](after.md)\n"),
            vec!["after.md"]
        );
        let masked = mask("a <!-- b\n");
        assert_eq!(masked.blocks, "a <!-- b\n");
        assert_eq!(masked.inline, "a <!-- b\n");
    }

    #[test]
    fn a_fence_opens_only_at_an_indentation_of_three_or_less_in_its_container() {
        // Four columns in: the continuation of a paragraph, or indented code.
        assert_eq!(dests("para\n    ```\n[x](seen.md)\n"), vec!["seen.md"]);
        assert_eq!(dests("    ```\n[x](seen.md)\n"), vec!["seen.md"]);
        assert_eq!(dests("\t~~~\n[x](seen.md)\n"), vec!["seen.md"]);
        assert_eq!(
            dests("- item\n\n      ```\n  [x](seen.md)\n"),
            vec!["seen.md"]
        );
        assert_eq!(dests(">     ```\n> [x](seen.md)\n"), vec!["seen.md"]);
        // Three columns in, and as deep under a list item: a fence.
        assert_eq!(
            dests("   ```\n[x](inside.md)\n   ```\n[y](after.md)\n"),
            vec!["after.md"]
        );
        assert_eq!(
            dests("- item\n\n     ```\n  [x](inside.md)\n     ```\n[y](after.md)\n"),
            vec!["after.md"]
        );
        assert_eq!(
            dests("10. item\n\n    ~~~\n    [x](inside.md)\n    ~~~\n[y](after.md)\n"),
            vec!["after.md"]
        );
        assert_eq!(
            dests("- a\n  - b\n\n    ```\n    [x](inside.md)\n    ```\n[y](after.md)\n"),
            vec!["after.md"]
        );
    }

    #[test]
    fn each_line_is_placed_in_its_containers() {
        let text = "\
para
    still the paragraph

    indented code
# Heading
    code after a heading
- item

  under the item
      still under the item

      code under the item
> quoted
>
>     code in the quote
<div>
*raw*

done
";
        let masked = mask(text);
        let placed: Vec<(&str, usize, bool)> = masked
            .lines
            .iter()
            .map(|line| {
                let end = text[line.content..]
                    .find('\n')
                    .map_or(text.len(), |at| line.content + at);
                (&text[line.content..end], line.indent, line.literal)
            })
            .collect();
        assert_eq!(
            placed,
            vec![
                ("para", 0, false),
                ("still the paragraph", 4, false),
                ("", 0, false),
                ("indented code", 4, true),
                ("# Heading", 0, false),
                ("code after a heading", 4, true),
                ("item", 0, false),
                ("", 0, false),
                ("under the item", 0, false),
                ("still under the item", 4, false),
                ("", 0, false),
                ("code under the item", 4, true),
                ("quoted", 0, false),
                ("", 0, false),
                ("code in the quote", 4, true),
                ("<div>", 0, true),
                ("*raw*", 0, true),
                ("", 0, false),
                ("done", 0, false),
            ]
        );
    }

    #[test]
    fn a_link_in_indented_code_or_raw_html_is_checked_and_not_navigable() {
        for text in [
            "    [x](a.md)\n",
            "<pre>\n[x](a.md)\n</pre>\n",
            "<table>\n<tr><td>[x](a.md)</td></tr>\n</table>\n",
            "<!-- open\n\n[x](a.md)\n",
        ] {
            let found = links(text);
            assert_eq!(found.len(), 1, "{text:?}");
            assert_eq!(found[0].dest, "a.md", "{text:?}");
            assert!(!found[0].navigable, "{text:?}");
        }
        for text in [
            "   [x](a.md)\n",
            "<pre>\ncode\n</pre>\n[x](a.md)\n",
            "<pre>one line</pre>\n[x](a.md)\n",
            "<table>\n</table>\n\n[x](a.md)\n",
            "text\n<span>\n[x](a.md)\n",
            "<https://example.org/x>\n[x](a.md)\n",
            "See [x].\n\n[x]: a.md\n",
        ] {
            let found = links(text);
            assert_eq!(found.len(), 1, "{text:?}");
            assert!(found[0].navigable, "{text:?}");
        }
        // The use of a label counts where a reader sees it.
        let used_in_code = links("    see [x]\n\n[x]: a.md\n");
        assert!(!used_in_code[0].navigable);
    }

    #[test]
    fn a_link_text_shows_something_when_a_letter_or_a_digit_is_left() {
        for text in [
            "a",
            "<b>7</b>",
            "`code`",
            "&amp; more",
            "![alt](i.png)",
            "é",
        ] {
            assert!(shows_text(text.as_bytes()), "{text:?}");
        }
        for text in [
            "",
            " ",
            "<span></span>",
            "&nbsp;",
            "&#160;&#xa0;",
            "<br/>",
            "...",
            "<i>&mdash;</i>",
        ] {
            assert!(!shows_text(text.as_bytes()), "{text:?}");
        }
        // Not a character reference: the letters are text.
        assert!(shows_text(b"&nbsp"));
        assert!(shows_text(b"& b;"));
    }

    #[test]
    fn a_definition_whose_destination_is_on_the_next_line_is_read() {
        let found = links("See [r].\n\n[r]:\n  gone.md\n");
        assert_eq!(
            found,
            vec![Link {
                line: 3,
                dest: "gone.md".to_string(),
                navigable: true
            }]
        );
        assert_eq!(dests("[r]:   \r\n<my page.md>\r\n"), vec!["my page.md"]);
        assert_eq!(dests("> [r]:\n> gone.md\n"), vec!["gone.md"]);
        // No destination on the next line either: not a definition.
        assert_eq!(dests("[r]:\n\ngone.md\n"), Vec::<String>::new());
        assert_eq!(dests("[r]:"), Vec::<String>::new());
    }

    #[test]
    fn a_definition_in_a_list_item_or_a_block_quote_is_read() {
        for text in [
            "  - [r]: gone.md\n",
            "> [r]: gone.md\n",
            "1. [r]: gone.md\n",
            "> - [r]: gone.md\n",
            "- a\n  - [r]: gone.md\n",
            "- a\n\n  [r]: gone.md\n",
            "   [r]: gone.md\n",
        ] {
            assert_eq!(dests(text), vec!["gone.md"], "{text:?}");
        }
        // Four columns in, it is code.
        assert_eq!(dests("    [r]: gone.md\n"), Vec::<String>::new());
        assert_eq!(dests("- a\n\n      [r]: gone.md\n"), Vec::<String>::new());
        let used = links("- [r]: gone.md\n\nSee [r].\n");
        assert!(used[0].navigable);
        assert_eq!(used[0].line, 1);
    }

    #[test]
    fn an_inline_destination_may_start_after_one_line_break() {
        assert_eq!(dests("[x](\ngone.md)"), vec!["gone.md"]);
        assert_eq!(dests("[x](  \r\n   gone.md \"title\")"), vec!["gone.md"]);
        assert_eq!(links("a\n[x](\ngone.md)")[0].line, 2);
        assert_eq!(dests("[x](\n\ngone.md)"), Vec::<String>::new());
        assert_eq!(dests("[x](\n \n gone.md)"), Vec::<String>::new());
    }

    #[test]
    fn destinations_accept_titles_angle_brackets_and_nested_parentheses() {
        assert_eq!(dests("[a](b.md \"title\")"), vec!["b.md"]);
        assert_eq!(dests("[a](<my page.md>)"), vec!["my page.md"]);
        assert_eq!(dests("[a](page_(v2).md)"), vec!["page_(v2).md"]);
        assert_eq!(dests("[a](b\\).md)"), vec!["b).md"]);
        assert_eq!(dests("[a]()"), vec![""]);
    }

    #[test]
    fn brackets_followed_by_parentheses_are_not_always_a_link() {
        assert_eq!(dests("a \\[x\\](gone.md)"), Vec::<String>::new());
        assert_eq!(dests("x](gone.md)"), Vec::<String>::new());
        assert_eq!(dests("[a](two words)"), Vec::<String>::new());
    }

    #[test]
    fn an_image_or_an_empty_text_is_a_link_nobody_can_follow() {
        assert!(!links("![diagram](a.png)")[0].navigable);
        assert!(!links("[](a.md)")[0].navigable);
        assert!(!links("[ ](a.md)")[0].navigable);
        assert!(
            links("[![badge](b.png)](a.md)")
                .iter()
                .any(|link| link.dest == "a.md" && link.navigable)
        );
    }

    #[test]
    fn a_reference_definition_is_a_link_navigable_when_its_label_is_used() {
        let used = links("See [the guide][Guide].\n\n[guide]: docs/guide.md\n");
        assert_eq!(
            used,
            vec![Link {
                line: 3,
                dest: "docs/guide.md".to_string(),
                navigable: true
            }]
        );
        let shortcut = links("See [guide].\n\n[guide]: <docs/my guide.md> \"t\"\n");
        assert_eq!(shortcut[0].dest, "docs/my guide.md");
        assert!(shortcut[0].navigable);
        let unused = links("See nothing.\n\n[guide]: docs/guide.md\n");
        assert!(!unused[0].navigable);
        let as_inline_text = links("See [guide](other.md).\n\n[guide]: docs/guide.md\n");
        assert!(
            as_inline_text
                .iter()
                .any(|link| link.dest == "docs/guide.md" && !link.navigable)
        );
    }

    #[test]
    fn a_footnote_definition_is_not_a_link() {
        assert_eq!(dests("text[^1]\n\n[^1]: note.md\n"), Vec::<String>::new());
    }

    #[test]
    fn crlf_line_endings_do_not_leak_into_destinations() {
        assert_eq!(
            dests("[a](b.md)\r\n\r\n[c]: d.md\r\nuse [c]\r\n"),
            vec!["b.md", "d.md"]
        );
    }

    #[test]
    fn resolve_follows_the_directory_of_the_file() {
        assert_eq!(
            resolve("docs/a/page.md", "../b/other.md#part"),
            Target::Path {
                path: "docs/b/other.md".to_string(),
                directory: false,
                fragment: Some("part".to_string())
            }
        );
        assert_eq!(
            resolve("README.md", "./docs/"),
            Target::Path {
                path: "docs".to_string(),
                directory: true,
                fragment: None
            }
        );
    }

    #[test]
    fn resolve_reads_a_leading_slash_from_the_top_level() {
        assert_eq!(
            resolve("docs/a/page.md", "/LICENSE"),
            Target::Path {
                path: "LICENSE".to_string(),
                directory: false,
                fragment: None
            }
        );
    }

    #[test]
    fn resolve_decodes_percent_escapes_and_drops_the_query() {
        assert_eq!(
            resolve("a.md", "my%20page.md?plain=1#my%2Dpart"),
            Target::Path {
                path: "my page.md".to_string(),
                directory: false,
                fragment: Some("my-part".to_string())
            }
        );
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("a%zzb"), "a%zzb");
    }

    #[test]
    fn an_escaped_slash_separates_nothing() {
        let path = |from: &str, dest: &str| match resolve(from, dest) {
            Target::Path { path, .. } => path,
            other => panic!("{dest}: {other:?}"),
        };
        assert_eq!(path("README.md", "docs%2Fguide.md"), "docs%2Fguide.md");
        assert_eq!(path("README.md", "docs%2fguide.md"), "docs%2fguide.md");
        assert_eq!(
            path("a/b.md", "..%2Fdocs%2Fguide.md"),
            "a/..%2Fdocs%2Fguide.md"
        );
        assert_eq!(path("a/b.md", "%2Fguide.md"), "a/%2Fguide.md");
        assert_eq!(path("a/b.md", "c%2F/d.md"), "a/c%2F/d.md");
        // Dots are dots however they are written, and other escapes decode.
        assert_eq!(path("a/b.md", "%2E%2E/guide.md"), "guide.md");
        assert_eq!(path("a/b.md", "%2e/my%20guide.md"), "a/my guide.md");
        assert_eq!(
            resolve("a.md", "x%2F/"),
            Target::Path {
                path: "x%2F".to_string(),
                directory: true,
                fragment: None
            }
        );
    }

    #[test]
    fn resolve_classifies_external_empty_escaping_and_same_page_targets() {
        assert_eq!(resolve("a.md", "https://example.org/x"), Target::External);
        assert_eq!(resolve("a.md", "mailto:someone"), Target::External);
        assert_eq!(resolve("a.md", "//example.org/x"), Target::External);
        assert_eq!(resolve("a.md", "  "), Target::Empty);
        assert_eq!(resolve("docs/a.md", "../../x.md"), Target::Escapes);
        assert_eq!(
            resolve("a.md", "#part"),
            Target::SamePage {
                fragment: Some("part".to_string())
            }
        );
    }

    #[test]
    fn slug_follows_the_published_rule() {
        assert_eq!(slug("Getting Started"), "getting-started");
        assert_eq!(slug("  What's new? (v2.0)  "), "whats-new-v20");
        assert_eq!(slug("a - b"), "a---b");
        assert_eq!(
            slug("snake_case and kebab-case"),
            "snake_case-and-kebab-case"
        );
        assert_eq!(slug("Été 2026"), "été-2026");
        assert_eq!(slug("tab\there"), "tabhere");
    }

    #[test]
    fn anchors_suffix_duplicate_headings() {
        let text = "# Setup\n\n## Setup\n\n### Setup\n";
        assert_eq!(anchors(text), vec!["setup", "setup-1", "setup-2"]);
    }

    #[test]
    fn a_duplicate_takes_the_first_free_suffix() {
        let text = "# Setup\n\n# Setup 1\n\n# Setup\n";
        assert_eq!(anchors(text), vec!["setup", "setup-1", "setup-2"]);
    }

    #[test]
    fn a_heading_with_inline_code_or_punctuation_keeps_only_its_text() {
        assert_eq!(
            anchors("## The `cargo xtask` command\n"),
            vec!["the-cargo-xtask-command"]
        );
        assert_eq!(
            anchors("## Why? Because: reasons!\n"),
            vec!["why-because-reasons"]
        );
        assert_eq!(
            anchors("## `__init__` and _emphasis_\n"),
            vec!["__init__-and-emphasis"]
        );
        assert_eq!(
            anchors("## **Bold** and __strong__ snake_case\n"),
            vec!["bold-and-strong-snake_case"]
        );
        assert_eq!(
            anchors("## A [link](https://example.org/a_b) here\n"),
            vec!["a-link-here"]
        );
        assert_eq!(
            anchors("## Press <kbd>Ctrl</kbd> &amp; go\n"),
            vec!["press-ctrl--go"]
        );
        assert_eq!(anchors("## Escaped \\_name\\_\n"), vec!["escaped-_name_"]);
        assert_eq!(
            anchors("## Logo ![alt text](logo.png) here\n"),
            vec!["logo--here"]
        );
    }

    #[test]
    fn atx_headings_accept_a_closing_run_and_refuse_missing_space() {
        assert_eq!(anchors("## Title ##\n"), vec!["title"]);
        assert_eq!(anchors("## C#\n"), vec!["c"]);
        assert_eq!(anchors("#hashtag\n"), Vec::<String>::new());
        assert_eq!(anchors("####### seven\n"), Vec::<String>::new());
    }

    #[test]
    fn setext_headings_are_anchors_and_a_rule_after_a_blank_line_is_not() {
        assert_eq!(
            anchors("Title One\n=========\n\nPart Two\n---\n"),
            vec!["title-one", "part-two"]
        );
        assert_eq!(anchors("text\n\n---\n\nmore\n"), Vec::<String>::new());
        assert_eq!(anchors("- item\n---\n"), Vec::<String>::new());
    }

    #[test]
    fn a_heading_inside_a_fence_or_a_comment_is_not_an_anchor() {
        assert_eq!(
            anchors("```\n# Not a heading\n```\n<!--\n# Neither\n-->\n# Real\n"),
            vec!["real"]
        );
    }

    #[test]
    fn front_matter_is_not_a_heading() {
        assert_eq!(anchors("---\ntitle: x\n---\n\n# Real\n"), vec!["real"]);
    }

    #[test]
    fn crlf_headings_and_a_last_line_without_newline_are_read() {
        assert_eq!(anchors("# One\r\n\r\n## Two"), vec!["one", "two"]);
    }

    #[test]
    fn an_explicit_html_anchor_is_offered() {
        assert_eq!(
            anchors("<a name=\"custom\"></a>\n\n# Title\n<span id='other'>x</span>\n"),
            vec!["title", "custom", "other"]
        );
    }
}
