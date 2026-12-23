//! The subset of markdown the guards need: which text is code or comment,
//! where the links are, where they point, and which anchors a page offers.
//!
//! This is a scanner, not a renderer. It follows CommonMark for the block
//! structure (block quotes and list items kept as one stack of containers,
//! lazy lines, what interrupts a paragraph, fenced and indented code, raw
//! HTML blocks, headings, the reference definitions that start a
//! paragraph), for HTML tags, code spans and inline links, and applies the
//! anchor rule published by GitHub (lower-case, spaces to hyphens,
//! punctuation dropped, duplicates suffixed `-1`, `-2`...).
//!
//! A fenced block and an HTML comment end with the containers they are
//! opened in. As a safety net that end is read twice (see [`Reading`]) and
//! every answer stands on the strict side of the two readings: [`prose`]
//! gives what any reading shows and what every reading shows, [`links`]
//! gives the links of either reading and calls navigable those both show,
//! [`anchors`] gives the anchors both offer.
//!
//! Known limits. On the strict side, where the guard objects to a page that
//! renders well: a link written in an indented code block, in a raw HTML
//! block or in the title of a reference definition is still checked as a
//! link, though nobody can follow it; an HTML comment that never closes in
//! its container or in its raw HTML block hides nothing; a tag in a raw
//! HTML block is read by CommonMark's grammar, so a spelling only a browser
//! forgives declares no anchor; where the two readings differ (a fence or
//! a comment left open in a list item or a block quote, a closing marker
//! written left of its list item), what one reading alone shows is prose
//! for a rule that forbids and code for a rule that requires. On the lax
//! side, where the guard does not see a defect: raw HTML `href` and `src`
//! attributes are not links; code spans and comments are read before the
//! HTML tags and autolinks around them, so a backtick or a `<!--` inside a
//! tag opens one, and a tag read over a blanked span may declare an anchor;
//! a comment whose text holds `--` is a comment, though some renderers show
//! it; brackets are paired without the rule that links do not nest; of two
//! definitions of one label both count; the rows of a table are read as one
//! paragraph, so a code span may run from one row to the next; a tag alone
//! on a lazy line (a line of a paragraph written left of its container) is
//! text, as the reference implementation reads it, where some renderers
//! open a raw HTML block; a heading's text is approximated from its source
//! (emoji short codes and named entities other than the common five are
//! kept as written). On both sides: a byte order mark stays in front of the
//! first line, which then starts no block.

use std::collections::HashMap;

/// How the end of a fenced code block or of an HTML comment is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// With the containers the block is opened in, as a renderer reads it:
    /// at its closing marker inside them, or where its list item or its
    /// block quote ends.
    Container,
    /// At its closing marker even where a line has left the containers, and
    /// at the end of the source without one: the reading that needs no list
    /// item.
    Marker,
}

/// The two readings every answer of this module is taken from.
const READINGS: [Reading; 2] = [Reading::Container, Reading::Marker];

/// The prose of a document: fenced code blocks, HTML comments and code
/// spans replaced by spaces, in the two views the readings give. Both keep
/// the byte length and the line breaks of the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prose {
    /// What at least one reading shows as prose: a rule that forbids
    /// something in prose reads this view.
    pub any: String,
    /// What both readings show as prose, the lines of raw HTML blocks and
    /// the reference definitions set aside: a rule that requires something
    /// in prose reads this view.
    pub every: String,
}

/// The prose of `text` in its two views.
pub fn prose(text: &str) -> Prose {
    let [container, marker] = READINGS.map(|reading| mask(text, reading));
    let shown = [container.inline.as_bytes(), marker.inline.as_bytes()];
    let required = [container.required(), marker.required()];
    let mut any = text.as_bytes().to_vec();
    let mut every = text.as_bytes().to_vec();
    for (at, &written) in text.as_bytes().iter().enumerate() {
        if shown.iter().all(|view| view[at] != written) {
            any[at] = b' ';
        }
        if required.iter().any(|view| view[at] != written) {
            every[at] = b' ';
        }
    }
    Prose {
        any: String::from_utf8_lossy(&any).into_owned(),
        every: String::from_utf8_lossy(&every).into_owned(),
    }
}

/// A document with its non-prose regions replaced by spaces, in one reading
/// of its blocks. Both views keep the byte length and the line breaks of
/// the source, so an offset or a line number means the same thing in all
/// three.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Masked {
    /// Fenced code blocks and HTML comments blanked.
    blocks: String,
    /// As `blocks`, with code spans blanked too.
    inline: String,
    /// The lines read outside fenced code, in order. The lines a comment
    /// opened at the start of a line runs over belong to the line that
    /// opened it; its last line has a record of its own.
    lines: Vec<Line>,
    /// The stretches of text read as inline markup, in order.
    spans: Vec<Span>,
    /// The reference definitions, in order.
    definitions: Vec<Definition>,
}

impl Masked {
    /// The record of the line holding the byte at `offset`.
    fn line_at(&self, offset: usize) -> Option<&Line> {
        let after = self.lines.partition_point(|line| line.start <= offset);
        after.checked_sub(1).map(|index| &self.lines[index])
    }

    /// True when the text at `offset` is no inline markdown for a renderer.
    fn is_literal(&self, offset: usize) -> bool {
        self.line_at(offset).is_some_and(Line::is_literal)
    }

    /// Offset where the text that holds `offset` ends: the end of its span,
    /// else of its line. An inline link closes before it.
    fn text_end(&self, offset: usize) -> usize {
        let after = self.spans.partition_point(|span| span.start <= offset);
        let span = after.checked_sub(1).map(|index| &self.spans[index]);
        match span.filter(|span| offset < span.end) {
            Some(span) => span.end,
            None => self
                .line_at(offset)
                .map_or(self.inline.len(), |line| line.end),
        }
    }

    /// As `inline`, with the lines of raw HTML blocks and the reference
    /// definitions blanked too: what a rule that requires a line of prose
    /// may count on.
    fn required(&self) -> Vec<u8> {
        let mut view = self.inline.clone().into_bytes();
        let shown_as_no_prose =
            |line: &&Line| matches!(line.kind, Kind::Html | Kind::RawText | Kind::Definition);
        for line in self.lines.iter().filter(shown_as_no_prose) {
            blank(&mut view, line.start, line.end);
        }
        view
    }
}

/// What the block structure makes of one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Blank,
    /// Text of a paragraph. `continues` when it carries on the paragraph of
    /// the line before it.
    Text {
        continues: bool,
    },
    /// A heading written with `#`.
    Heading,
    /// The underline (`===`, `---`) that turns the paragraph above it into
    /// a heading.
    Underline,
    /// A rule: no text.
    Rule,
    /// A line of an indented code block.
    Indented,
    /// A line of a raw HTML block.
    Html,
    /// A line of the raw HTML block that `script`, `style` or `textarea`
    /// opens: a browser reads it as text, which holds no comment and no tag.
    RawText,
    /// A line of a reference definition (`[label]: destination`): it starts
    /// a paragraph and is no text of it.
    Definition,
}

/// Where the block structure places one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Line {
    /// Offset of the first byte of the line.
    start: usize,
    /// Offset where its content starts: past the block-quote markers, the
    /// list markers and the indentation.
    content: usize,
    /// Offset of its line break, or the length of the source.
    end: usize,
    /// Columns of indentation relative to the containers holding the line.
    indent: usize,
    kind: Kind,
}

impl Line {
    /// The line belongs to an indented code block, to a raw HTML block or
    /// to a reference definition: a link written in it is no link a reader
    /// can follow.
    fn is_literal(&self) -> bool {
        matches!(
            self.kind,
            Kind::Indented | Kind::Html | Kind::RawText | Kind::Definition
        )
    }
}

/// A stretch of text read as one piece of inline markup: a paragraph
/// without the definitions that start it, a heading, or a run of lines of
/// raw HTML. A code span, an inline comment, a tag and an inline link each
/// stand inside one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    /// Offset where the content of its first line starts.
    start: usize,
    /// Offset where its last line ends.
    end: usize,
    /// Its lines are raw HTML: no markdown is read in it.
    html: bool,
}

/// The spans of `lines`, in order.
fn spans(lines: &[Line]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut previous = Kind::Blank;
    for line in lines {
        let carries_on = match line.kind {
            Kind::Text { continues } => continues && matches!(previous, Kind::Text { .. }),
            Kind::Html => previous == Kind::Html,
            _ => false,
        };
        previous = line.kind;
        match out.last_mut() {
            Some(span) if carries_on => span.end = line.end,
            _ if matches!(line.kind, Kind::Text { .. } | Kind::Heading | Kind::Html) => {
                out.push(Span {
                    start: line.content,
                    end: line.end,
                    html: line.kind == Kind::Html,
                });
            }
            _ => {}
        }
    }
    out
}

/// Blanks what a reader of the rendered page never sees as prose, the end
/// of each fenced block and of each comment read as `reading` says.
fn mask(text: &str, reading: Reading) -> Masked {
    let src = text.as_bytes();
    let mut blocks = src.to_vec();
    let mut inline = src.to_vec();
    let mut lines: Vec<Line> = Vec::new();
    // Index, in `lines`, of the first line of each raw HTML block.
    let mut html_blocks: Vec<usize> = Vec::new();
    let mut structure = Structure::default();
    let mut pos = 0;
    while pos < src.len() {
        let end = line_end(src, pos);
        let (line, opened) = structure.place(src, pos, end);
        pos = end + 1;
        match opened {
            None => lines.push(line),
            Some(Opened::Html) => {
                html_blocks.push(lines.len());
                lines.push(line);
            }
            Some(Opened::Fence(fence)) => {
                let closes = |line: &[u8], inside: Option<Cursor>| {
                    fence.is_closed_by(line, inside).then_some(line.len())
                };
                let close = match structure.block_end(src, end, reading, closes) {
                    BlockEnd::Closed { end, .. } => end,
                    BlockEnd::Left { next } => next - 1,
                    BlockEnd::Open => src.len(),
                };
                blank(&mut blocks, line.start, close);
                blank(&mut inline, line.start, close);
                pos = close + 1;
            }
            Some(Opened::Comment) => {
                html_blocks.push(lines.len());
                lines.push(line);
                let closed = match comment_close(&src[..end], line.content) {
                    Some(after) => Some((after, None)),
                    None => {
                        let closes = |line: &[u8], _: Option<Cursor>| comment_close(line, 0);
                        match structure.block_end(src, end, reading, closes) {
                            BlockEnd::Closed { start, after, end } => {
                                Some((after, Some((start, end))))
                            }
                            BlockEnd::Left { .. } | BlockEnd::Open => None,
                        }
                    }
                };
                // A comment that never closes is a raw HTML block and hides
                // nothing: the structure keeps it open.
                if let Some((after, last_line)) = closed {
                    blank(&mut blocks, line.content, after);
                    blank(&mut inline, line.content, after);
                    structure.leaf = Leaf::None;
                    if let Some((start, end)) = last_line {
                        lines.push(Line {
                            start,
                            content: after,
                            end,
                            indent: 0,
                            kind: Kind::Html,
                        });
                        pos = end + 1;
                    }
                }
            }
        }
    }
    // The reference definitions that start a paragraph are no text of it.
    let mut definitions = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let first = index;
        index += 1;
        if lines[first].kind != (Kind::Text { continues: false }) {
            continue;
        }
        while lines
            .get(index)
            .is_some_and(|line| line.kind == (Kind::Text { continues: true }))
        {
            index += 1;
        }
        let paragraph: Vec<(usize, usize)> = lines[first..index]
            .iter()
            .map(|line| (line.content, line.end))
            .collect();
        let (taken, found) = leading_definitions(src, &paragraph);
        for line in &mut lines[first..first + taken] {
            line.kind = Kind::Definition;
        }
        definitions.extend(found);
    }
    // The comments written inside a raw HTML block end inside it. A block
    // of raw text holds none.
    for (nth, &first) in html_blocks.iter().enumerate() {
        let limit = html_blocks.get(nth + 1).copied().unwrap_or(lines.len());
        let block = lines[first..limit]
            .iter()
            .take_while(|line| line.kind == Kind::Html);
        if let Some(last) = block.last() {
            let from = lines[first].content;
            blank_comments(&src[..last.end], from, &mut blocks, &mut inline);
        }
    }
    // Code spans and comments written in the text of a paragraph or of a
    // heading end inside it.
    let spans = spans(&lines);
    for span in spans.iter().filter(|span| !span.html) {
        scan_inline(&src[..span.end], span.start, &mut blocks, &mut inline);
    }
    Masked {
        blocks: String::from_utf8_lossy(&blocks).into_owned(),
        inline: String::from_utf8_lossy(&inline).into_owned(),
        lines,
        spans,
        definitions,
    }
}

/// Blanks the HTML comments of a raw HTML block, which runs from `from` to
/// the end of `src`. A comment that nothing closes in the block hides
/// nothing, and neither does any comment opened after it.
fn blank_comments(src: &[u8], from: usize, blocks: &mut [u8], inline: &mut [u8]) {
    let mut at = from;
    while let Some(open) = find(src, at, b"<!--") {
        let Some(after) = comment_close(src, open) else {
            return;
        };
        blank(blocks, open, after);
        blank(inline, open, after);
        at = after;
    }
}

/// A position in a line: the byte reached and the column it stands at. A
/// tab stops every four columns, and a marker may take a part of one: the
/// column then stands inside the tab, which is still the byte reached.
#[derive(Debug, Clone, Copy)]
struct Cursor<'a> {
    line: &'a [u8],
    at: usize,
    column: usize,
}

impl<'a> Cursor<'a> {
    fn new(line: &'a [u8]) -> Self {
        Self {
            line,
            at: 0,
            column: 0,
        }
    }

    /// Columns and bytes of the spaces and tabs ahead.
    fn blanks(&self) -> (usize, usize) {
        let mut reached = self.column;
        let mut bytes = 0;
        for &byte in &self.line[self.at..] {
            let Some(width) = blank_width(byte, reached) else {
                break;
            };
            reached += width;
            bytes += 1;
        }
        (reached - self.column, bytes)
    }

    /// Columns of indentation ahead.
    fn indent(&self) -> usize {
        self.blanks().0
    }

    /// Offset in the line of what follows the indentation.
    fn content(&self) -> usize {
        self.at + self.blanks().1
    }

    /// What follows the indentation.
    fn rest(&self) -> &'a [u8] {
        &self.line[self.content()..]
    }

    /// Nothing but spaces and tabs is left on the line.
    fn is_blank(&self) -> bool {
        is_blank(self.rest())
    }

    /// Moves past `columns` columns of spaces and tabs, or past as many as
    /// there are.
    fn take_columns(&mut self, mut columns: usize) {
        while columns > 0 {
            let next = self.line.get(self.at);
            let Some(width) = next.and_then(|&byte| blank_width(byte, self.column)) else {
                return;
            };
            if columns < width {
                self.column += columns;
                return;
            }
            self.at += 1;
            self.column += width;
            columns -= width;
        }
    }

    /// Moves past the indentation and `bytes` bytes of a marker, each one
    /// column wide.
    fn take_marker(&mut self, bytes: usize) {
        let (columns, blanks) = self.blanks();
        self.at += blanks + bytes;
        self.column += columns + bytes;
    }

    /// Takes a block-quote marker: `>` after `indent` columns at most, then
    /// one column of the white space that follows it. False, and nothing
    /// taken, when no marker stands there.
    fn quote_marker(&mut self, indent: usize) -> bool {
        if self.indent() > indent || self.rest().first() != Some(&b'>') {
            return false;
        }
        self.take_marker(1);
        self.take_columns(1);
        true
    }
}

/// Columns a space or a tab takes at `column`, a tab stopping every four
/// columns. `None` for any other byte.
fn blank_width(byte: u8, column: usize) -> Option<usize> {
    match byte {
        b' ' => Some(1),
        b'\t' => Some(4 - column % 4),
        _ => None,
    }
}

/// True when `rest` holds nothing but spaces and tabs, the carriage return
/// of its line break apart: what CommonMark calls a blank line.
fn is_blank(rest: &[u8]) -> bool {
    rest.iter().all(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
}

/// A block that holds other blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Container {
    Quote,
    /// A list item. A line belongs to it when it is indented by `width`
    /// columns or more inside the containers around the item: the
    /// indentation of the marker, the marker and the spaces after it.
    Item {
        width: usize,
    },
}

/// What ends the raw HTML block a line opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HtmlEnd {
    BlankLine,
    /// The closing tag of `pre`, `script`, `style` or `textarea`.
    ClosingTag,
    /// The line that holds this text: `-->`, `?>`, `>` or `]]>`.
    Text(&'static [u8]),
}

impl HtmlEnd {
    /// True when the block ends with `line`, a line that is not blank.
    fn is_met_by(self, line: &[u8]) -> bool {
        match self {
            Self::BlankLine => false,
            Self::ClosingTag => closes_verbatim_tag(line),
            Self::Text(text) => find(line, 0, text).is_some(),
        }
    }
}

/// A raw HTML block as its first line opens it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HtmlStart {
    /// What ends the block when it runs past its first line.
    end: Option<HtmlEnd>,
    /// The kind of its lines: [`Kind::Html`] or [`Kind::RawText`].
    kind: Kind,
}

/// The block that takes the next line when its containers go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Leaf {
    #[default]
    None,
    Paragraph,
    /// A raw HTML block: what ends it, and the kind of its lines.
    Html {
        end: HtmlEnd,
        kind: Kind,
    },
}

/// A block that the line placed opens, and that is read further once its
/// first line is placed.
enum Opened {
    /// Its end is searched over the lines that follow.
    Fence(Fence),
    /// A raw HTML block that starts with a comment: the end of the comment
    /// is searched over the lines that follow.
    Comment,
    /// Any other raw HTML block.
    Html,
}

/// Where the block opened on a line ends.
enum BlockEnd {
    /// On the line `start..end`, `after` being the offset that follows the
    /// closing marker.
    Closed {
        start: usize,
        after: usize,
        end: usize,
    },
    /// Before the line that starts at `next` and leaves the containers the
    /// block is opened in.
    Left { next: usize },
    /// Nowhere: the block runs to the end of the source.
    Open,
}

/// The block structure as the lines read so far leave it: CommonMark's
/// container blocks and the leaf that is open in the innermost one.
#[derive(Debug, Default)]
struct Structure {
    /// The open block quotes and list items, outermost first.
    containers: Vec<Container>,
    /// The innermost list item holds nothing yet: the previous line opened
    /// it with a marker alone. A blank line ends such an item.
    empty_item: bool,
    leaf: Leaf,
    /// Where the content of each line of the open paragraph starts and ends.
    paragraph: Vec<(usize, usize)>,
}

impl Structure {
    /// Number of open containers `cursor` stays in, moving it past the
    /// marker or the indentation of each. A block quote goes on with its
    /// marker; a list item with a blank line or with its indentation.
    fn matched(&self, cursor: &mut Cursor) -> usize {
        for (index, container) in self.containers.iter().enumerate() {
            let innermost = index + 1 == self.containers.len();
            let kept = match *container {
                Container::Quote => cursor.quote_marker(3),
                Container::Item { .. } if cursor.is_blank() => !(innermost && self.empty_item),
                Container::Item { width } => {
                    let inside = cursor.indent() >= width;
                    if inside {
                        cursor.take_columns(width);
                    }
                    inside
                }
            };
            if !kept {
                return index;
            }
        }
        self.containers.len()
    }

    /// Closes the containers the line has left, once: `matched` is taken.
    fn close(&mut self, matched: &mut Option<usize>) {
        if let Some(kept) = matched.take() {
            self.containers.truncate(kept);
        }
    }

    /// Number of open block quotes.
    fn quotes(&self) -> usize {
        self.containers
            .iter()
            .filter(|container| **container == Container::Quote)
            .count()
    }

    /// Places the line `src[start..end]` and, when it opens a block whose
    /// end lies further, gives that block.
    fn place(&mut self, src: &[u8], start: usize, end: usize) -> (Line, Option<Opened>) {
        let line = &src[start..end];
        let mut cursor = Cursor::new(line);
        let mut matched = Some(self.matched(&mut cursor));
        let all = matched == Some(self.containers.len());
        let placed = |cursor: &Cursor, kind: Kind| Line {
            start,
            content: start + cursor.content(),
            end,
            indent: cursor.indent(),
            kind,
        };
        if cursor.is_blank() {
            self.close(&mut matched);
            self.empty_item = false;
            // A raw HTML block that no blank line ends takes the blank
            // lines of its containers.
            let raw = match self.leaf {
                Leaf::Html { end, kind } if all && end != HtmlEnd::BlankLine => Some(kind),
                _ => None,
            };
            if raw.is_none() {
                self.leaf = Leaf::None;
            }
            return (placed(&cursor, raw.unwrap_or(Kind::Blank)), None);
        }
        self.empty_item = false;
        if let Leaf::Html { end, kind } = self.leaf {
            // A raw HTML block takes every line of its containers, and none
            // that has left them.
            self.leaf = Leaf::None;
            if all {
                if !end.is_met_by(cursor.rest()) {
                    self.leaf = Leaf::Html { end, kind };
                }
                return (placed(&cursor, kind), None);
            }
        }
        // A paragraph is open: the line carries it on unless a block starts
        // here, even when it has left a container (a lazy line).
        let mut continues = self.leaf == Leaf::Paragraph;
        // The line stands in the containers of that paragraph: only some
        // list markers interrupt it, and an underline makes it a heading.
        let mut in_paragraph = all && continues;
        while cursor.indent() <= 3 {
            let rest = cursor.rest();
            if cursor.quote_marker(3) {
                self.close(&mut matched);
                self.containers.push(Container::Quote);
                self.leaf = Leaf::None;
                (continues, in_paragraph) = (false, false);
                if cursor.is_blank() {
                    return (placed(&cursor, Kind::Blank), None);
                }
                continue;
            }
            if rest.first() == Some(&b'#') && atx_heading(&text_of(rest)).is_some() {
                self.close(&mut matched);
                self.leaf = Leaf::None;
                return (placed(&cursor, Kind::Heading), None);
            }
            if let Some((marker, len)) = fence_open(rest) {
                self.close(&mut matched);
                self.leaf = Leaf::None;
                let fence = Fence {
                    marker,
                    len,
                    quotes: self.quotes(),
                    base: cursor.column,
                };
                return (placed(&cursor, Kind::Blank), Some(Opened::Fence(fence)));
            }
            if let Some(html) = html_block_start(rest, continues) {
                self.close(&mut matched);
                let kind = html.kind;
                self.leaf = html.end.map_or(Leaf::None, |end| Leaf::Html { end, kind });
                let comment = html.end == Some(HtmlEnd::Text(COMMENT_END));
                let opened = if comment {
                    Opened::Comment
                } else {
                    Opened::Html
                };
                return (placed(&cursor, kind), Some(opened));
            }
            if in_paragraph && is_setext_underline(rest) {
                self.leaf = Leaf::None;
                let (definitions, _) = leading_definitions(src, &self.paragraph);
                if definitions < self.paragraph.len() {
                    return (placed(&cursor, Kind::Underline), None);
                }
                // A paragraph made of definitions holds no text to
                // underline: it ends here, and the line starts a block.
                (continues, in_paragraph) = (false, false);
            }
            if is_rule(rest) {
                self.close(&mut matched);
                self.leaf = Leaf::None;
                return (placed(&cursor, Kind::Rule), None);
            }
            let Some(marker) = list_marker(rest) else {
                break;
            };
            let empty = is_blank(&rest[marker.width..]);
            // An empty item and an ordered one that does not start at 1 do
            // not interrupt a paragraph: the line is text.
            if in_paragraph && (empty || !marker.starts_a_list) {
                break;
            }
            self.close(&mut matched);
            let indent = cursor.indent();
            cursor.take_marker(marker.width);
            // Five columns or more after the marker: the content starts one
            // column in and holds an indented code block.
            let spaces = cursor.indent();
            let padding = if empty || spaces >= 5 { 1 } else { spaces };
            cursor.take_columns(padding);
            self.containers.push(Container::Item {
                width: indent + marker.width + padding,
            });
            self.leaf = Leaf::None;
            (continues, in_paragraph) = (false, false);
            if empty {
                self.empty_item = true;
                return (placed(&cursor, Kind::Blank), None);
            }
        }
        if continues {
            let line = placed(&cursor, Kind::Text { continues: true });
            self.paragraph.push((line.content, line.end));
            return (line, None);
        }
        self.close(&mut matched);
        if cursor.indent() > 3 {
            return (placed(&cursor, Kind::Indented), None);
        }
        self.leaf = Leaf::Paragraph;
        let line = placed(&cursor, Kind::Text { continues: false });
        self.paragraph = vec![(line.content, line.end)];
        (line, None)
    }

    /// Where the block opened on the line ending at `open_end` ends.
    /// `closes` is asked of each line that follows, with the cursor past
    /// the containers when the line stays in them, and gives the offset in
    /// the line that follows the closing marker.
    ///
    /// In the container reading the line that leaves the containers is
    /// read before the closing marker is looked for: a marker written there
    /// closes nothing, and the line is placed as any other.
    fn block_end(
        &self,
        src: &[u8],
        open_end: usize,
        reading: Reading,
        closes: impl Fn(&[u8], Option<Cursor>) -> Option<usize>,
    ) -> BlockEnd {
        let mut next = open_end + 1;
        while next < src.len() {
            let end = line_end(src, next);
            let line = &src[next..end];
            let mut cursor = Cursor::new(line);
            let inside = self.matched(&mut cursor) == self.containers.len();
            if reading == Reading::Container && !inside {
                return BlockEnd::Left { next };
            }
            if let Some(after) = closes(line, inside.then_some(cursor)) {
                return BlockEnd::Closed {
                    start: next,
                    after: next + after,
                    end,
                };
            }
            next = end + 1;
        }
        BlockEnd::Open
    }
}

/// The text of `rest`, without the white space around it.
fn text_of(rest: &[u8]) -> String {
    String::from_utf8_lossy(rest).trim().to_string()
}

/// A list marker (`-`, `*`, `+`, `1.`, `1)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ListMarker {
    /// Bytes of the marker, its delimiter included.
    width: usize,
    /// A bullet, or the number 1: the markers that start a list right under
    /// a line of a paragraph.
    starts_a_list: bool,
}

/// The list marker that starts `rest`. A marker is followed by white space
/// or by the end of the line; a number holds nine digits at most.
fn list_marker(rest: &[u8]) -> Option<ListMarker> {
    let (width, starts_a_list) = match rest.first()? {
        b'-' | b'*' | b'+' => (1, true),
        byte if byte.is_ascii_digit() => {
            let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
            if digits > 9 || !matches!(rest.get(digits), Some(b'.' | b')')) {
                return None;
            }
            let number = rest[..digits].iter().skip_while(|&&digit| digit == b'0');
            (digits + 1, number.eq(b"1"))
        }
        _ => return None,
    };
    match rest.get(width) {
        None | Some(b' ' | b'\t' | b'\r') => Some(ListMarker {
            width,
            starts_a_list,
        }),
        _ => None,
    }
}

/// True when `rest` is a rule (`---`, `* * *`, `___`): three marks or more
/// of one kind and nothing but blanks between them. Such a line opens no
/// list item. A `+` draws no rule.
fn is_rule(rest: &[u8]) -> bool {
    let Some(&mark) = rest
        .first()
        .filter(|&&byte| matches!(byte, b'-' | b'*' | b'_'))
    else {
        return false;
    };
    rest.iter().filter(|&&byte| byte == mark).count() >= 3
        && rest
            .iter()
            .all(|&byte| byte == mark || matches!(byte, b' ' | b'\t' | b'\r'))
}

/// True when `rest` underlines a paragraph into a heading: `=` alone or `-`
/// alone, any number of them, then blanks.
fn is_setext_underline(rest: &[u8]) -> bool {
    let Some(&mark) = rest.first().filter(|&&byte| matches!(byte, b'=' | b'-')) else {
        return false;
    };
    let run = rest.iter().take_while(|&&byte| byte == mark).count();
    is_blank(&rest[run..])
}

/// Tags whose content is shown as written up to the closing tag of any of
/// them. A browser reads what the last three hold as text.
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

/// True when `line` holds the closing tag of one of the verbatim tags,
/// whichever of them opened the block: CommonMark ends the block there.
fn closes_verbatim_tag(line: &[u8]) -> bool {
    let lower = line.to_ascii_lowercase();
    VERBATIM_TAGS.iter().any(|tag| {
        let closing = format!("</{tag}>");
        find(&lower, 0, closing.as_bytes()).is_some()
    })
}

/// An HTML tag as CommonMark's "Raw HTML" grammar spells it.
#[derive(Debug, PartialEq, Eq)]
struct Tag<'a> {
    /// Bytes from its `<` to its `>`.
    len: usize,
    /// The attributes of an open tag, each with its value when it has one,
    /// the quotation marks around it dropped.
    attributes: Vec<(&'a [u8], Option<&'a [u8]>)>,
}

/// The open or closing tag that starts `text`. An open tag is `<`, a name,
/// attributes, an optional `/` and `>`; a closing tag is `</`, a name and
/// `>`. White space comes before each attribute and may stand around the
/// `=` of a value and before the end of the tag (see [`gap`]). Anything
/// else is text, not a tag:
/// `<owner/repo>`, `<step 1>`, `<a b=>`.
fn html_tag(text: &[u8]) -> Option<Tag<'_>> {
    let (_, closing, after) = tag_name(text)?;
    let mut at = text.len() - after.len();
    let mut attributes = Vec::new();
    loop {
        let blanks = gap(&text[at..]);
        let rest = &text[at + blanks..];
        let end = match rest {
            [b'>', ..] => Some(1),
            [b'/', b'>', ..] if !closing => Some(2),
            _ => None,
        };
        if let Some(end) = end {
            return Some(Tag {
                len: at + blanks + end,
                attributes,
            });
        }
        if closing || blanks == 0 {
            return None;
        }
        let name = attribute_name(rest)?;
        at += blanks + name.len();
        // A value is `=` and what follows it, white space allowed around
        // the sign. With the sign, the value is owed.
        let equals = at + gap(&text[at..]);
        let value = if text.get(equals) == Some(&b'=') {
            let start = equals + 1 + gap(&text[equals + 1..]);
            let (value, len) = attribute_value(&text[start..])?;
            at = start + len;
            Some(value)
        } else {
            None
        };
        attributes.push((name, value));
    }
}

/// The attribute name that starts `rest`: a letter, `_` or `:`, then
/// letters, digits, `_`, `.`, `:` and `-`.
fn attribute_name(rest: &[u8]) -> Option<&[u8]> {
    let starts = |byte: &u8| byte.is_ascii_alphabetic() || matches!(byte, b'_' | b':');
    let goes_on =
        |byte: &u8| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b':' | b'-');
    rest.first().filter(|byte| starts(byte))?;
    let len = rest.iter().take_while(|byte| goes_on(byte)).count();
    Some(&rest[..len])
}

/// The attribute value that starts `text`, and the bytes it takes: a text
/// between two `"` or two `'`, or a run that holds no white space and none
/// of `"`, `'`, `=`, `<`, `>` and the backtick, one character at least.
fn attribute_value(text: &[u8]) -> Option<(&[u8], usize)> {
    match *text.first()? {
        quote @ (b'"' | b'\'') => {
            let close = 1 + text[1..].iter().position(|&byte| byte == quote)?;
            Some((&text[1..close], close + 1))
        }
        _ => {
            let unquoted = |byte: &u8| {
                !byte.is_ascii_whitespace()
                    && !matches!(byte, b'"' | b'\'' | b'=' | b'<' | b'>' | b'`')
            };
            let len = text.iter().take_while(|byte| unquoted(byte)).count();
            (len > 0).then_some((&text[..len], len))
        }
    }
}

/// Bytes of the white space that starts `text`, as it stands between the
/// parts of a tag, of a link or of a definition: spaces, tabs and line
/// endings. The text read is one span or one paragraph, which no blank
/// line of markdown crosses.
fn gap(text: &[u8]) -> usize {
    text.iter()
        .take_while(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
        .count()
}

/// What closes an HTML comment.
const COMMENT_END: &[u8] = b"-->";

/// The raw HTML blocks that end at a text: what opens each, and the text.
/// A declaration is `<!` and a letter.
const HTML_UP_TO_A_TEXT: [(&[u8], &[u8]); 4] = [
    (b"<!--", COMMENT_END),
    (b"<?", b"?>"),
    (b"<![CDATA[", b"]]>"),
    (b"<!", b">"),
];

/// The raw HTML block that `content` opens, if any. A tag that is no
/// block-level tag opens one only when it is a whole tag (see [`html_tag`]),
/// alone on its line and outside a paragraph.
fn html_block_start(content: &[u8], in_paragraph: bool) -> Option<HtmlStart> {
    if !content.starts_with(b"<") {
        return None;
    }
    let html = |end: Option<HtmlEnd>| HtmlStart {
        end,
        kind: Kind::Html,
    };
    for (opening, end) in HTML_UP_TO_A_TEXT {
        let Some(after) = content.strip_prefix(opening) else {
            continue;
        };
        if opening == b"<!" && !after.first().is_some_and(u8::is_ascii_alphabetic) {
            return None;
        }
        // Where a comment closes is searched by the caller, in the reading
        // it follows.
        let closed = end != COMMENT_END && find(content, 0, end).is_some();
        return Some(html((!closed).then_some(HtmlEnd::Text(end))));
    }
    let (name, closing, after) = tag_name(content)?;
    let ends_name = matches!(after.first(), None | Some(b' ' | b'\t' | b'\r' | b'>'));
    if VERBATIM_TAGS.contains(&name.as_str()) && !closing && ends_name {
        return Some(HtmlStart {
            end: (!closes_verbatim_tag(content)).then_some(HtmlEnd::ClosingTag),
            kind: if name == "pre" {
                Kind::Html
            } else {
                Kind::RawText
            },
        });
    }
    if BLOCK_TAGS.contains(&name.as_str()) {
        return (ends_name || after.starts_with(b"/>")).then_some(html(Some(HtmlEnd::BlankLine)));
    }
    let tag = html_tag(content)?;
    let alone = is_blank(&content[tag.len..]);
    (alone && !in_paragraph).then_some(html(Some(HtmlEnd::BlankLine)))
}

/// Offset that follows the `-->` closing a comment, searched from `from`.
/// The comment opened there closes on `<!-->` and `<!--->` too: its end is
/// looked for from its second hyphen.
fn comment_close(text: &[u8], from: usize) -> Option<usize> {
    let from = if text[from..].starts_with(b"<!--") {
        from + 2
    } else {
        from
    };
    find(text, from, COMMENT_END).map(|at| at + COMMENT_END.len())
}

/// Index of the line break ending the line that starts at `from`, or the
/// length of the source for a last line without one. A line ends at a line
/// feed, or at a carriage return that no line feed follows; the carriage
/// return of a CRLF stays in the line.
fn line_end(src: &[u8], from: usize) -> usize {
    (from..src.len())
        .find(|&at| src[at] == b'\n' || (src[at] == b'\r' && src.get(at + 1) != Some(&b'\n')))
        .unwrap_or(src.len())
}

/// Replaces `buffer[from..to]` by spaces, keeping line breaks.
fn blank(buffer: &mut [u8], from: usize, to: usize) {
    let to = to.min(buffer.len());
    for byte in &mut buffer[from..to] {
        if !matches!(*byte, b'\n' | b'\r') {
            *byte = b' ';
        }
    }
}

/// An open fenced code block.
struct Fence {
    marker: u8,
    len: usize,
    /// Number of block quotes the fence is opened in.
    quotes: usize,
    /// Column where the containers of the fence end on its opening line.
    base: usize,
}

impl Fence {
    /// True when `rest`, what follows the indentation of a line, is a run
    /// of the fence character at least as long as the opening one, alone.
    fn is_closing_run(&self, rest: &[u8]) -> bool {
        let len = fence_run(rest, self.marker);
        len >= self.len && is_blank(&rest[len..])
    }

    /// True when `line` closes the fence. `inside` is the cursor past the
    /// containers of the fence when the line stays in them: the closing
    /// run is then indented by three columns at most, as CommonMark asks.
    ///
    /// A line that has left the containers, which the marker reading alone
    /// asks about (see [`Structure::block_end`]), closes the fence behind
    /// as many block-quote markers as the opening line at most, and three
    /// columns at most right of where the containers of the opening line
    /// end.
    fn is_closed_by(&self, line: &[u8], inside: Option<Cursor>) -> bool {
        if let Some(cursor) = inside {
            return cursor.indent() <= 3 && self.is_closing_run(cursor.rest());
        }
        let mut cursor = Cursor::new(line);
        for _ in 0..self.quotes {
            if !cursor.quote_marker(usize::MAX) {
                break;
            }
        }
        cursor.column + cursor.indent() <= self.base + 3 && self.is_closing_run(cursor.rest())
    }
}

/// Counts the fence characters opening `rest`.
fn fence_run(rest: &[u8], marker: u8) -> usize {
    rest.iter().take_while(|&&byte| byte == marker).count()
}

/// The character and the length of the fence that `rest` opens, `rest`
/// being the content of a line once its containers are set aside.
fn fence_open(rest: &[u8]) -> Option<(u8, usize)> {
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
    Some((marker, len))
}

/// Scans the text of one paragraph, from `start` to the end of `src`,
/// blanking its code spans and its HTML comments. Neither runs past the
/// paragraph: a backtick or a `<!--` that nothing closes in it is text.
fn scan_inline(src: &[u8], start: usize, blocks: &mut [u8], inline: &mut [u8]) {
    let mut k = start;
    while k < src.len() {
        match src[k] {
            // An escaped character opens nothing.
            b'\\'
                if src
                    .get(k + 1)
                    .is_some_and(|&next| !matches!(next, b'\n' | b'\r')) =>
            {
                k += 2;
            }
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
            b'<' if src[k..].starts_with(b"<!--") => match comment_close(src, k) {
                Some(after) => {
                    blank(blocks, k, after);
                    blank(inline, k, after);
                    k = after;
                }
                None => k += 4,
            },
            _ => k += 1,
        }
    }
}

/// Start of the backtick run closing a code span opened by `run` backticks.
fn code_span_close(src: &[u8], from: usize, run: usize) -> Option<usize> {
    let mut k = from;
    while k < src.len() {
        if src[k] == b'`' {
            let len = fence_run(&src[k..], b'`');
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
    /// letter or a digit, outside indented code, raw HTML blocks and
    /// reference definitions, or a reference definition that the page uses
    /// with such a text. An image is not navigable.
    pub navigable: bool,
}

/// Every link outside fenced code blocks, HTML comments and code spans, in
/// either reading of the fences. A link is navigable only when both
/// readings show it and both call it navigable.
pub fn links(text: &str) -> Vec<Link> {
    let [container, marker] = READINGS.map(|reading| links_as(text, reading));
    let navigable_in = |side: &[(usize, Link)], at: usize, link: &Link| {
        side.iter()
            .find(|(other_at, other)| *other_at == at && other.dest == link.dest)
            .map(|(_, other)| other.navigable)
    };
    let mut found: Vec<Link> = container
        .iter()
        .map(|(at, link)| Link {
            navigable: link.navigable && navigable_in(&marker, *at, link) == Some(true),
            ..link.clone()
        })
        .collect();
    found.extend(
        marker
            .iter()
            .filter(|(at, link)| navigable_in(&container, *at, link).is_none())
            .map(|(_, link)| Link {
                navigable: false,
                ..link.clone()
            }),
    );
    found.sort_by_key(|link| link.line);
    found
}

/// The links of one reading, each with the offset where it is written.
fn links_as(text: &str, reading: Reading) -> Vec<(usize, Link)> {
    let masked = mask(text, reading);
    let page = Page {
        src: masked.inline.as_bytes(),
        raw: text.as_bytes(),
        masked: &masked,
    };
    let mut found = inline_links(&page);
    found.extend(reference_links(&page));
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
    let text = String::from_utf8_lossy(raw);
    let chars: Vec<char> = text.chars().collect();
    let starts: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
    let mut k = 0;
    while k < chars.len() {
        if chars[k] == '<'
            && let Some(end) = html_tag_end(&text, &starts, k)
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

fn inline_links(page: &Page) -> Vec<(usize, Link)> {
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
        // The link closes in the text that holds it.
        let end = page.masked.text_end(close).max(close + 2);
        let Some(dest) = inline_destination(&src[..end], close + 2) else {
            continue;
        };
        let image = open > 0 && src[open - 1] == b'!';
        let link = Link {
            line: line_of(src, close),
            dest,
            navigable: !image && page.shows(open, close),
        };
        out.push((close, link));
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

/// Parses what follows the `(` of an inline link, to its `)`: a destination
/// and a title, both optional, with white space around them (see [`gap`]),
/// which the title needs before it. `None` when the link does not close
/// this way before the end of `src`: the brackets are text.
fn inline_destination(src: &[u8], from: usize) -> Option<String> {
    let mut at = from + gap(&src[from..]);
    let (dest, len) = destination(&src[at..])?;
    at += len;
    let blanks = gap(&src[at..]);
    at += blanks;
    if blanks > 0
        && let Some(len) = title(&src[at..])
    {
        at += len;
        at += gap(&src[at..]);
    }
    (src.get(at) == Some(&b')')).then_some(dest)
}

/// The link destination that starts `text`, and the bytes it takes: `<...>`
/// on one line, or a run without white space whose backslash escapes are
/// resolved and whose parentheses are escaped or balanced.
fn destination(text: &[u8]) -> Option<(String, usize)> {
    if text.first() == Some(&b'<') {
        let end = 1 + text[1..]
            .iter()
            .position(|&byte| matches!(byte, b'>' | b'\n'))?;
        if text[end] != b'>' {
            return None;
        }
        let dest = String::from_utf8_lossy(&text[1..end]).into_owned();
        return Some((dest, end + 1));
    }
    let mut dest = Vec::new();
    let mut depth = 0usize;
    let mut k = 0;
    while k < text.len() {
        match text[k] {
            b'\\' if text.get(k + 1).is_some_and(u8::is_ascii_punctuation) => {
                dest.push(text[k + 1]);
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
        dest.push(text[k]);
        k += 1;
    }
    (depth == 0).then(|| (String::from_utf8_lossy(&dest).into_owned(), k))
}

/// Bytes of the link title that starts `text`: a text between two `"`, two
/// `'` or two parentheses, in which the closing mark is escaped. It may run
/// over several lines.
fn title(text: &[u8]) -> Option<usize> {
    let close = match text.first()? {
        b'"' => b'"',
        b'\'' => b'\'',
        b'(' => b')',
        _ => return None,
    };
    let mut k = 1;
    while k < text.len() {
        match text[k] {
            b'\\' if text.get(k + 1).is_some_and(u8::is_ascii_punctuation) => k += 1,
            byte if byte == close => return Some(k + 1),
            b'(' if close == b')' => return None,
            _ => {}
        }
        k += 1;
    }
    None
}

/// A reference definition: where its label opens, its label as labels are
/// compared, and its destination.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Definition {
    offset: usize,
    label: String,
    dest: String,
}

/// Reference definitions (`[label]: dest`), each navigable when the page
/// refers to its label with a text that shows.
fn reference_links(page: &Page) -> Vec<(usize, Link)> {
    let definitions = &page.masked.definitions;
    let offsets: Vec<usize> = definitions.iter().map(|def| def.offset).collect();
    definitions
        .iter()
        .map(|definition| {
            let link = Link {
                line: line_of(page.src, definition.offset),
                dest: definition.dest.clone(),
                navigable: label_is_used(page, &definition.label, &offsets),
            };
            (definition.offset, link)
        })
        .collect()
}

/// The reference definitions that start a paragraph, and the number of its
/// lines they take. `lines` gives where the content of each line of the
/// paragraph starts and ends in `src`. A definition stands nowhere else:
/// on a later line it is text, as a renderer shows it.
fn leading_definitions(src: &[u8], lines: &[(usize, usize)]) -> (usize, Vec<Definition>) {
    // The paragraph without its containers, a line feed after each line.
    let mut text = Vec::new();
    let mut starts = Vec::new();
    for &(content, end) in lines {
        starts.push(text.len());
        text.extend_from_slice(&src[content..end]);
        text.push(b'\n');
    }
    let mut found = Vec::new();
    let mut taken = 0;
    while taken < lines.len()
        && let Some((label, dest, len)) = definition(&text[starts[taken]..])
    {
        found.push(Definition {
            offset: lines[taken].0,
            label,
            dest,
        });
        let after = starts[taken] + len;
        taken = starts.partition_point(|&start| start < after);
    }
    (taken, found)
}

/// The reference definition that starts `text`, the lines of a paragraph
/// each ended by a line feed: its label, its destination, and the bytes it
/// takes, to the end of its last line. It is `[label]:`, a destination that
/// may stand on the next line, then nothing more on the line, or a title
/// that may start on the next line. A title that something follows on its
/// line is no title: when it starts a line, the definition ends before it.
fn definition(text: &[u8]) -> Option<(String, String, usize)> {
    if text.first() != Some(&b'[') {
        return None;
    }
    let bracket = |&at: &usize| matches!(text[at], b'[' | b']') && !is_escaped(text, at);
    let close = (1..text.len()).find(bracket)?;
    if text[close] != b']' || text.get(close + 1) != Some(&b':') {
        return None;
    }
    let label = &text[1..close];
    // A label starting with `^` is a footnote, not a link.
    if label.first() == Some(&b'^') {
        return None;
    }
    let label = normalize_label(&String::from_utf8_lossy(label));
    if label.is_empty() {
        return None;
    }
    let mut at = close + 2;
    at += gap(&text[at..]);
    // A destination that holds nothing ends no line: something follows it.
    let (dest, len) = destination(&text[at..])?;
    at += len;
    // Offset that follows the line of `at`, when nothing is left on it.
    let line_ends = |at: usize| {
        let rest = &text[at..];
        let blanks = rest
            .iter()
            .take_while(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
            .count();
        (rest.get(blanks) == Some(&b'\n')).then_some(at + blanks + 1)
    };
    let start = at + gap(&text[at..]);
    let titled = (start > at)
        .then(|| title(&text[start..]))
        .flatten()
        .and_then(|len| line_ends(start + len));
    titled
        .or_else(|| line_ends(at))
        .map(|end| (label, dest, end))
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
/// GitHub's rule, plus the `id` and `name` attributes of raw HTML tags. An
/// anchor is offered only when both readings of the fences offer it.
pub fn anchors(text: &str) -> Vec<String> {
    let [mut container, marker] = READINGS.map(|reading| anchors_as(text, reading));
    container.retain(|anchor| marker.contains(anchor));
    container
}

/// The anchors of one reading.
fn anchors_as(text: &str, reading: Reading) -> Vec<String> {
    let masked = mask(text, reading);
    let mut occurrences: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::new();
    for heading in headings(&masked) {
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
    out.extend(html_anchor_ids(&masked));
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
/// setext (a paragraph underlined with `===` or `---`), in the block quote
/// or the list item that holds it. A YAML front matter block is not prose.
fn headings(masked: &Masked) -> Vec<String> {
    let text = |line: &Line| masked.blocks[line.content..line.end].trim();
    let start = front_matter_end(&masked.blocks);
    let mut out = Vec::new();
    let mut paragraph: Vec<&str> = Vec::new();
    for line in masked.lines.iter().filter(|line| line.start >= start) {
        match line.kind {
            Kind::Text { continues } => {
                if !continues {
                    paragraph.clear();
                }
                paragraph.push(text(line));
                continue;
            }
            Kind::Heading => out.extend(atx_heading(text(line)).map(str::to_string)),
            Kind::Underline if !paragraph.is_empty() => out.push(paragraph.join(" ")),
            _ => {}
        }
        paragraph.clear();
    }
    out
}

/// Number of leading bytes taken by a `---` ... `---` front matter block.
fn front_matter_end(text: &str) -> usize {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next().filter(|line| line.trim_end() == "---") else {
        return 0;
    };
    let mut end = first.len();
    for line in lines {
        end += line.len();
        if matches!(line.trim_end(), "---" | "...") {
            return end;
        }
    }
    0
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

/// The text a reader sees for a heading: markup removed, contents kept.
/// The flag marks a character as literal: it came from a code span or an
/// escape and is never read as markup again.
fn plain_text(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let starts: Vec<usize> = raw.char_indices().map(|(at, _)| at).collect();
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
            '<' => match html_tag_end(raw, &starts, k) {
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

/// Index of the character that follows the HTML tag starting at the
/// character `open` of `text`, `starts` giving the byte where each of its
/// characters starts. What is no tag (see [`html_tag`]) is shown as text:
/// an autolink (`<https://...>`), a placeholder (`<owner/repo>`).
fn html_tag_end(text: &str, starts: &[usize], open: usize) -> Option<usize> {
    let from = starts[open];
    let tag = html_tag(&text.as_bytes()[from..])?;
    Some(starts.partition_point(|&start| start < from + tag.len))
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

/// Values of the `id` and `name` attributes of the HTML tags a browser
/// reads: the explicit anchors a page can declare. A tag stands in a span,
/// so none is read in indented code or in a block of raw text, and what
/// only resembles a tag (`a < b and id="x" > c`) declares nothing.
fn html_anchor_ids(masked: &Masked) -> Vec<String> {
    let text = masked.inline.as_bytes();
    let mut out = Vec::new();
    for span in &masked.spans {
        let mut at = span.start;
        while let Some(open) = (at..span.end).find(|&k| text[k] == b'<') {
            // In markdown an escaped `<` opens no tag; raw HTML has no escape.
            let escaped = !span.html && is_escaped(text, open);
            let Some(tag) = html_tag(&text[open..span.end]).filter(|_| !escaped) else {
                at = open + 1;
                continue;
            };
            for (name, value) in tag.attributes {
                if matches!(name, b"id" | b"name")
                    && let Some(value) = value
                {
                    out.push(String::from_utf8_lossy(value).into_owned());
                }
            }
            at = open + tag.len;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dests(text: &str) -> Vec<String> {
        links(text).into_iter().map(|link| link.dest).collect()
    }

    /// The destinations one reading of the fences shows.
    fn dests_as(text: &str, reading: Reading) -> Vec<String> {
        links_as(text, reading)
            .into_iter()
            .map(|(_, link)| link.dest)
            .collect()
    }

    fn shown(text: &str) -> Vec<(String, bool)> {
        links(text)
            .into_iter()
            .map(|link| (link.dest, link.navigable))
            .collect()
    }

    #[test]
    fn mask_keeps_length_and_line_breaks() {
        let text = "a `b` c\n```\ncode é\n```\n<!-- x\ny -->z\n";
        let masked = mask(text, Reading::Container);
        assert_eq!(masked.blocks.len(), text.len());
        assert_eq!(masked.inline.len(), text.len());
        assert_eq!(
            masked.inline.matches('\n').count(),
            text.matches('\n').count()
        );
        assert_eq!(masked.blocks.lines().next(), Some("a `b` c"));
        assert_eq!(masked.inline.lines().next(), Some("a     c"));
        assert_eq!(masked.blocks.lines().nth(2), Some("       "));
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
    fn a_fence_left_open_ends_with_its_list_item() {
        // A paragraph after a blank line, a line right below, the next item
        // of the list, the text of the item one level up.
        for text in [
            "- step\n\n  ```sh\n  [x](inside.md)\n\n[y](after.md)\n",
            "- ```\n  [x](inside.md)\n[y](after.md)\n",
            "- ```\n  [x](inside.md)\n- [y](after.md)\n",
            "10. ```\n    [x](inside.md)\n   [y](after.md)\n",
            "- a\n  - ```\n    [x](inside.md)\n  [y](after.md)\n",
        ] {
            assert_eq!(dests(text), vec!["after.md"], "{text:?}");
        }
    }

    #[test]
    fn a_rule_drawn_with_bullets_opens_no_list_item() {
        // The code stands left of the fence: in a list item it would leave
        // the item, and the closing fence would open a block of its own.
        for rule in ["- - -", "* * *", "-  -  -  -"] {
            let text = format!("{rule}\n  ```\n[x](inside.md)\n```\n[y](after.md)\n");
            assert_eq!(dests(&text), vec!["after.md"], "{text:?}");
        }
    }

    #[test]
    fn bullets_that_draw_no_rule_open_list_items() {
        // Three `+`, and two `-`: nested items, the fence in the innermost.
        // Three `-` with text between them: one item.
        for text in [
            "+ + +\n      ```\n      [x](inside.md)\n[y](after.md)\n",
            "- -\n    ```\n    [x](inside.md)\n[y](after.md)\n",
            "- a - b - c\n  ```\n  [x](inside.md)\n[y](after.md)\n",
        ] {
            assert_eq!(dests(text), vec!["after.md"], "{text:?}");
        }
    }

    #[test]
    fn an_empty_list_item_ends_at_the_blank_line_after_it() {
        let text = "-\n\n  ```\n[x](inside.md)\n```\n[y](after.md)\n";
        assert_eq!(dests(text), vec!["after.md"]);
    }

    #[test]
    fn a_list_item_that_holds_a_line_does_not_end_at_a_blank_line() {
        // The marker stands alone on its line and the content follows it.
        let text = "-\n  text\n\n  ```\n  [x](inside.md)\n[y](after.md)\n";
        assert_eq!(dests(text), vec!["after.md"]);
    }

    #[test]
    fn a_list_item_ends_where_the_number_of_quote_markers_changes() {
        // One marker less, one marker more, the first marker, no marker
        // left: the fence stands outside the item, and the code left of the
        // item stays in it.
        for text in [
            "> > - a\n>   ```\n> [x](inside.md)\n> ```\n> [y](after.md)\n",
            "> - a\n> >   ```\n> > [x](inside.md)\n> > ```\n> > [y](after.md)\n",
            "- a\n>   ```\n> [x](inside.md)\n> ```\n> [y](after.md)\n",
            "> - a\n  ```\n[x](inside.md)\n```\n[y](after.md)\n",
        ] {
            assert_eq!(dests(text), vec!["after.md"], "{text:?}");
        }
    }

    /// A page the two readings split: the closing marker stands left of the
    /// list item that holds the fence. The container reading ends the fence
    /// at `code`, where the item is left, and opens another at the marker;
    /// the marker reading closes the fence there.
    const LEFT_OF_ITS_ITEM: &str = "- step\n  ```\ncode\n```\n";

    #[test]
    fn prose_gives_what_any_reading_and_what_every_reading_shows() {
        let text = format!("{LEFT_OF_ITS_ITEM}after\n");
        let prose = prose(&text);
        assert_eq!(
            prose.any.lines().collect::<Vec<_>>(),
            vec!["- step", "     ", "code", "   ", "after"]
        );
        assert_eq!(
            prose.every.lines().collect::<Vec<_>>(),
            vec!["- step", "     ", "    ", "   ", "     "]
        );
    }

    #[test]
    fn what_every_reading_shows_leaves_raw_html_blocks_aside() {
        // A verbatim tag, a comment that never closes, and what follows a
        // comment on its last line: a renderer passes them on as HTML.
        for text in [
            "<pre>\nraw\n</pre>\n",
            "<!-- open\nraw\n",
            "<!-- a\nb --> raw\n",
        ] {
            let prose = prose(text);
            assert!(prose.any.contains("raw"), "{text:?}");
            assert!(!prose.every.contains("raw"), "{text:?}");
        }
        // The line after the block is prose again.
        let after = prose("<pre>\nraw\n</pre>\nshown\n<!-- a -->\nshown too\n");
        assert_eq!(
            after.every.lines().collect::<Vec<_>>(),
            vec!["", "", "", "shown", "", "shown too"]
                .into_iter()
                .zip(after.any.lines())
                .map(|(wanted, line)| if wanted.is_empty() {
                    " ".repeat(line.len())
                } else {
                    wanted.to_string()
                })
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_link_one_reading_alone_shows_is_found_and_is_not_navigable() {
        // The container reading alone shows it: a fence left open in a list
        // item. Then the marker reading alone.
        for text in [
            "- ```\n  code\n[y](after.md)\n".to_string(),
            format!("{LEFT_OF_ITS_ITEM}[y](after.md)\n"),
        ] {
            assert_eq!(
                shown(&text),
                vec![("after.md".to_string(), false)],
                "{text:?}"
            );
        }
        assert_eq!(
            shown("[a](before.md)\n\n- ```\n  code\n"),
            vec![("before.md".to_string(), true)]
        );
    }

    #[test]
    fn a_heading_one_reading_alone_shows_is_no_anchor() {
        for text in [
            "# Top\n\n- ```\n  code\n\n# Real\n".to_string(),
            format!("# Top\n\n{LEFT_OF_ITS_ITEM}\n# Real\n"),
        ] {
            assert_eq!(anchors(&text), vec!["top"], "{text:?}");
        }
    }

    #[test]
    fn a_fence_in_a_list_item_runs_over_what_the_item_holds() {
        // A line at the column of the content of the item, and a deeper one.
        assert_eq!(
            dests("1. ```\n   [x](inside.md)\n       [y](inside.md)\n"),
            Vec::<String>::new()
        );
        // A blank line.
        assert_eq!(
            dests("- ```\n\n  [x](inside.md)\n  ```\n[y](after.md)\n"),
            vec!["after.md"]
        );
        assert_eq!(dests("- ```\n\n  [x](inside.md)\n"), Vec::<String>::new());
        // A tab reaches the fourth column, past the content of the item.
        assert_eq!(dests("- ```\n\t[x](inside.md)\n"), Vec::<String>::new());
    }

    #[test]
    fn a_fence_left_open_ends_with_its_block_quote() {
        assert_eq!(
            dests("> ```\n> [x](inside.md)\n[y](after.md)\n"),
            vec!["after.md"]
        );
        // A blank line without the marker ends the quote: the quote that
        // follows is another one.
        assert_eq!(
            dests("> ```\n> [x](inside.md)\n\n> [y](after.md)\n"),
            vec!["after.md"]
        );
        // One marker less leaves the inner quote.
        assert_eq!(
            dests("> > ```\n> > [x](inside.md)\n> [y](after.md)\n"),
            vec!["after.md"]
        );
        // After four spaces `>` is no marker.
        assert_eq!(
            dests("> ```\n> [x](inside.md)\n    > [y](after.md)\n"),
            vec!["after.md"]
        );
    }

    #[test]
    fn a_fence_in_a_block_quote_runs_while_the_marker_is_there() {
        // A quoted blank line, and a second marker, which is code.
        assert_eq!(
            dests("> ```\n>\n> [x](inside.md)\n> > [y](inside.md)\n> ```\n[z](after.md)\n"),
            vec!["after.md"]
        );
        assert_eq!(dests("> ```\n>\n> [x](inside.md)\n"), Vec::<String>::new());
    }

    #[test]
    fn a_fence_in_a_list_item_of_a_block_quote_ends_with_either() {
        // The column of the item is counted after the marker of the quote.
        assert_eq!(
            dests("> - ```\n>   [x](inside.md)\n>   ```\n[y](after.md)\n"),
            vec!["after.md"]
        );
        assert_eq!(dests("> - ```\n>   [x](inside.md)\n"), Vec::<String>::new());
        // A second marker there is code, not a deeper quote.
        assert_eq!(
            dests("> - ```\n>   > [x](inside.md)\n>   ```\n[y](after.md)\n"),
            vec!["after.md"]
        );
        // Left open: the line that leaves the item inside the quote, and
        // the line that leaves the quote.
        assert_eq!(
            dests("> - ```\n>   [x](inside.md)\n> [y](after.md)\n"),
            vec!["after.md"]
        );
        assert_eq!(
            dests("> - ```\n>   [x](inside.md)\n[y](after.md)\n"),
            vec!["after.md"]
        );
        // The marker takes one space: the line stands one column short of
        // the item.
        assert_eq!(
            dests("> - ```\n>   [x](inside.md)\n>  [y](after.md)\n"),
            vec!["after.md"]
        );
    }

    #[test]
    fn a_fence_marker_outside_the_container_closes_nothing() {
        // At the margin it leaves the item and opens a block of its own,
        // which the next marker closes.
        let text = "- ```\n  [x](inside.md)\n```\n[y](hidden.md)\n```\n[z](after.md)\n";
        assert_eq!(dests_as(text, Reading::Container), vec!["after.md"]);
        let quoted = "> ```\n> [x](inside.md)\n```\n[y](hidden.md)\n```\n[z](after.md)\n";
        assert_eq!(dests_as(quoted, Reading::Container), vec!["after.md"]);
    }

    #[test]
    fn a_closing_fence_stands_in_the_containers_of_its_opener() {
        // Four columns in, behind a quote marker the opener does not have,
        // four columns in under the list item of the opener, behind one
        // quote marker more than the opener: code, in both readings.
        for text in [
            "```\n    ```\n[x](inside.md)\n```\n[y](after.md)\n",
            "```\n> ```\n[x](inside.md)\n```\n[y](after.md)\n",
            "- ```\n  code\n      ```\n  [x](inside.md)\n  ```\n[y](after.md)\n",
            "> ```\n> > ```\n> [x](inside.md)\n> ```\n[y](after.md)\n",
            "1.  step\n\n    ```\n        ```\n    [x](inside.md)\n    ```\n[y](after.md)\n",
        ] {
            for reading in READINGS {
                assert_eq!(dests_as(text, reading), vec!["after.md"], "{text:?}");
            }
        }
        // Three columns in, at the margin and under the list item of the
        // opener, whose content starts four columns in: the fence closes.
        for text in [
            "```\n[x](inside.md)\n   ```\n[y](after.md)\n",
            "1.  step\n\n    ```\n    [x](inside.md)\n       ```\n[y](after.md)\n",
            "> ```\n> [x](inside.md)\n>    ```\n[y](after.md)\n",
        ] {
            for reading in READINGS {
                assert_eq!(dests_as(text, reading), vec!["after.md"], "{text:?}");
            }
        }
    }

    #[test]
    fn the_marker_reading_closes_a_fence_behind_the_quote_markers_of_its_opener() {
        // The closing marker has left the list item of the fence, not its
        // block quote.
        let closed = "> - step\n>   ```\n> code\n> ```\n> [y](after.md)\n";
        assert_eq!(dests_as(closed, Reading::Marker), vec!["after.md"]);
        // One quote marker more than the opening line has: code.
        let deeper = "> - step\n>   ```\n> code\n> > ```\n> [y](inside.md)\n";
        assert_eq!(dests_as(deeper, Reading::Marker), Vec::<String>::new());
        // The closing marker has left the block quote: it is measured from
        // where the quote of the opening line ends, two columns in.
        let left = "> ```\n> code\n     ```\n[y](after.md)\n";
        assert_eq!(dests_as(left, Reading::Marker), vec!["after.md"]);
        let far = "> ```\n> code\n      ```\n[y](inside.md)\n";
        assert_eq!(dests_as(far, Reading::Marker), Vec::<String>::new());
    }

    #[test]
    fn a_page_that_shows_a_quoted_fence_in_a_fence_keeps_what_follows() {
        let text = "```markdown\n> ```\n> task check\n> ```\n```\n\n## After\n\n[back](#after)\n";
        assert_eq!(shown(text), vec![("#after".to_string(), true)]);
        assert_eq!(anchors(text), vec!["after"]);
    }

    #[test]
    fn a_comment_that_starts_a_line_ends_with_its_container() {
        // Left open in a list item, then in a block quote: the line that
        // leaves the container is prose, whatever closes a comment later.
        for text in [
            "- item\n  <!-- note\n[x](seen.md)\n-->\n",
            "> <!-- note\n[x](seen.md)\n-->\n",
        ] {
            assert_eq!(dests(text), vec!["seen.md"], "{text:?}");
        }
        // Closed in its container, over blank lines too.
        for text in [
            "- item\n  <!-- note\n  [x](hidden.md)\n\n  -->\n[y](after.md)\n",
            "> <!-- note\n> [x](hidden.md)\n> -->\n[y](after.md)\n",
            "<!-- note\n\n[x](hidden.md)\n\n-->\n[y](after.md)\n",
        ] {
            assert_eq!(dests(text), vec!["after.md"], "{text:?}");
        }
    }

    #[test]
    fn a_comment_written_in_a_paragraph_ends_in_it() {
        // The paragraph ends at the blank line, and at the list item.
        for text in [
            "text <!-- open\n\n[x](seen.md)\n\n--> end\n",
            "text <!-- open\n- [x](seen.md) --> end\n",
        ] {
            assert_eq!(dests(text), vec!["seen.md"], "{text:?}");
        }
        // Over the lines of one paragraph it hides what it holds.
        assert_eq!(
            dests("text <!-- open\n[x](hidden.md)\n2. --> [y](after.md)\n"),
            vec!["after.md"]
        );
        // In an indented code block `<!--` opens nothing.
        assert_eq!(
            dests("To comment:\n\n    <!-- like this\n\n[x](seen.md)\n\nclose with -->\n"),
            vec!["seen.md"]
        );
    }

    #[test]
    fn the_shortest_comments_are_closed() {
        for text in [
            "<!-->\n[x](seen.md)\n\nA --> B\n",
            "<!--->\n[x](seen.md)\n\nA --> B\n",
            "a <!--> [x](seen.md) --> b\n",
            "a <!---> [x](seen.md) --> b\n",
        ] {
            assert_eq!(shown(text), vec![("seen.md".to_string(), true)], "{text:?}");
        }
        // Four hyphens open a comment that the next `-->` closes.
        assert_eq!(
            dests("a <!---- [x](hidden.md) --> b\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_marker_that_does_not_interrupt_a_paragraph_opens_no_list_item() {
        // Under a line of a paragraph an ordered marker other than 1 and an
        // empty marker are text, and `-` alone underlines a heading: the
        // fence four columns in, or on the line of the marker, is text too.
        for text in [
            "See the steps in\n2. and then run\n    ```\n    [x](seen.md)\n",
            "Intro\n2. ```sh\n   [x](seen.md)\n",
            "Intro\n*\n    ```\n[x](seen.md)\n",
            "Intro\n1.\n    ```\n[x](seen.md)\n",
            "Title\n-\n    ```\n  [x](seen.md)\n",
        ] {
            for reading in READINGS {
                assert_eq!(dests_as(text, reading), vec!["seen.md"], "{text:?}");
            }
        }
        assert_eq!(anchors("Title\n-\n"), vec!["title"]);
    }

    #[test]
    fn a_marker_that_interrupts_a_paragraph_opens_a_list_item() {
        // A bullet, the number 1 however it is written, and any number
        // after a lazy line, which leaves the list open.
        for text in [
            "Intro\n- ```\n  [x](inside.md)\n  ```\n[y](after.md)\n",
            "Intro\n1. ```\n   [x](inside.md)\n   ```\n[y](after.md)\n",
            "Intro\n01) ~~~\n    [x](inside.md)\n    ~~~\n[y](after.md)\n",
            "10. a long line\nwrapped lazily.\n11. ```\n    [x](inside.md)\n    ```\n[y](after.md)\n",
            "- a\n\n  2. ```\n     [x](inside.md)\n     ```\n[y](after.md)\n",
        ] {
            for reading in READINGS {
                assert_eq!(dests_as(text, reading), vec!["after.md"], "{text:?}");
            }
        }
    }

    #[test]
    fn a_block_quote_is_read_after_a_list_marker() {
        // On the line of the marker, under a nested item more than three
        // columns in, and closed by the quote that follows at the margin.
        for text in [
            "- > ```\n  > [x](inside.md)\n  > ```\n  > [y](after.md)\n",
            "1. a\n\n   - b\n\n     > ```\n     > [x](inside.md)\n     > ```\n[y](after.md)\n",
            "- item\n\n  > ```\n  > [x](inside.md)\n> [y](after.md)\n",
        ] {
            assert_eq!(
                dests_as(text, Reading::Container),
                vec!["after.md"],
                "{text:?}"
            );
        }
        assert_eq!(
            shown("- > ```\n  > code\n  > ```\n  > [y](after.md)\n"),
            vec![("after.md".to_string(), true)]
        );
    }

    #[test]
    fn a_raw_html_block_ends_with_its_container() {
        // The item, then the quote, that holds the block is left by the
        // list item that follows: its fence is a fence.
        for text in [
            "- <summary>Title</summary>\n- Next:\n\n  ```\n  [x](inside.md)\n[y](after.md)\n",
            "> <div>\n- Item:\n\n  ```\n  [x](inside.md)\n[y](after.md)\n",
        ] {
            assert_eq!(dests(text), vec!["after.md"], "{text:?}");
        }
        // In its container the block goes on: the fence is raw text.
        assert_eq!(
            dests("- <div>\n  ```\n  [x](raw.md)\n[y](after.md)\n"),
            vec!["raw.md", "after.md"]
        );
    }

    #[test]
    fn a_lazy_line_keeps_its_list_item_open() {
        // The fence stands in the item, four columns from the margin, and
        // closes at two.
        let text = "- item\nlazy line\n    ```\n    [x](inside.md)\n  ```\n  [y](after.md)\n";
        for reading in READINGS {
            assert_eq!(dests_as(text, reading), vec!["after.md"]);
        }
    }

    #[test]
    fn a_tab_after_a_quote_marker_is_measured_where_it_stands() {
        // One column of the tab belongs to the marker: two are left, and
        // the fence is a fence.
        assert_eq!(
            dests(">\t```\n> [x](inside.md)\n> ```\n> [y](after.md)\n"),
            vec!["after.md"]
        );
        // The tab reaches the column of the quote and stops one short of
        // the list item: the line leaves the item, and its fence.
        assert_eq!(dests("> - ```\n >\t[x](seen.md)\n"), vec!["seen.md"]);
    }

    #[test]
    fn a_blank_line_holds_spaces_and_tabs_only() {
        // A form feed is text: the line leaves the list item of the fence.
        assert_eq!(
            dests("- ```\n  code\n\x0c\n  [x](seen.md)\n"),
            vec!["seen.md"]
        );
        // Spaces, tabs and the carriage return of a CRLF are blank.
        assert_eq!(
            dests("- ```\r\n  code\r\n \t\r\n  [x](inside.md)\r\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_carriage_return_alone_ends_a_line() {
        // Two of them make a blank line, which ends the paragraph of the
        // backtick.
        assert_eq!(dests("`\r\r[x](seen.md)\r\r`\r"), vec!["seen.md"]);
        assert_eq!(
            dests("```\r[x](inside.md)\r```\r[y](after.md)\r"),
            vec!["after.md"]
        );
    }

    #[test]
    fn a_code_span_ends_in_its_paragraph() {
        // The list item ends the paragraph; a backtick in an indented code
        // block opens nothing.
        for text in [
            "Use the `--flag option:\n- [x](seen.md) is loaded` here\n",
            "Example:\n\n    echo `date\n[x](seen.md) and` more\n",
            "Use the `--flag option:\n# Title\n[x](seen.md) is loaded` here\n",
            "    echo `[x](seen.md)` more\n",
        ] {
            assert_eq!(dests(text), vec!["seen.md"], "{text:?}");
        }
        // A marker that does not interrupt the paragraph does not end the
        // span either, and a lazy line carries it on.
        for text in [
            "Use `[a](hidden.md)\n2. b` and [x](seen.md)\n",
            "> Use `[a](hidden.md)\nb` and [x](seen.md)\n",
        ] {
            assert_eq!(dests(text), vec!["seen.md"], "{text:?}");
        }
    }

    #[test]
    fn a_raw_html_block_ends_as_its_opening_says() {
        let navigable = |text: &str| {
            links(text)
                .into_iter()
                .map(|link| link.navigable)
                .collect::<Vec<_>>()
        };
        // A processing instruction, a declaration and CDATA run to their
        // closing text, over blank lines; a closing tag alone on its line
        // opens a block that a blank line ends.
        for text in [
            "<?php\n\n[x](a.md)\n?>\n",
            "<!DOCTYPE html\n\n[x](a.md)\n>\n",
            "<![CDATA[\n\n[x](a.md)\n]]>\n",
            "</pre>\n[x](a.md)\n",
            // A verbatim block runs to a closing tag spelled exactly.
            "<pre>\n</prex>\n[x](a.md)\n",
            "<textarea>\n</pre >\n[x](a.md)\n",
        ] {
            assert_eq!(navigable(text), vec![false], "{text:?}");
        }
        for text in [
            // The closing tag of any verbatim tag ends a verbatim block,
            // whichever of them opened it.
            "<pre>\n</script>\n[x](a.md)\n",
            "<style>\n</textarea>\n[x](a.md)\n",
            "<?php ?>\n[x](a.md)\n",
            "<?php\n?>\n[x](a.md)\n",
            "<!DOCTYPE html>\n[x](a.md)\n",
            "<![CDATA[ ]]>\n[x](a.md)\n",
            "<!1\n[x](a.md)\n",
            "</pre>\n\n[x](a.md)\n",
        ] {
            assert_eq!(navigable(text), vec![true], "{text:?}");
        }
    }

    #[test]
    fn a_heading_in_a_list_item_or_a_block_quote_is_an_anchor() {
        assert_eq!(anchors("- ## The gate\n\n  Run it.\n"), vec!["the-gate"]);
        assert_eq!(anchors("> Title\n> ===\n"), vec!["title"]);
        assert_eq!(anchors("1. Step\n   one\n   ---\n"), vec!["step-one"]);
        // Four columns in the item it is code; an underline that has left
        // the quote underlines nothing.
        assert_eq!(anchors("- a\n\n      ## code\n"), Vec::<String>::new());
        assert_eq!(anchors("> Title\n===\n"), Vec::<String>::new());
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
        let masked = mask("a <!-- b\n", Reading::Container);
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
        let masked = mask(text, Reading::Container);
        let placed: Vec<(&str, usize, bool)> = masked
            .lines
            .iter()
            .map(|line| {
                let end = text[line.content..]
                    .find('\n')
                    .map_or(text.len(), |at| line.content + at);
                (&text[line.content..end], line.indent, line.is_literal())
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
            // Five columns after a list marker: the content starts one
            // column in, and is code.
            "-     [x](a.md)\n",
        ] {
            let found = links(text);
            assert_eq!(found.len(), 1, "{text:?}");
            assert_eq!(found[0].dest, "a.md", "{text:?}");
            assert!(!found[0].navigable, "{text:?}");
        }
        for text in [
            "   [x](a.md)\n",
            "-    [x](a.md)\n",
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

    #[test]
    fn a_tag_is_read_as_commonmark_spells_it() {
        // Each tag with the bytes it takes: what follows is no part of it.
        for (text, len) in [
            ("<br>", 4),
            ("<br/>", 5),
            ("<br />x", 6),
            ("</span >", 8),
            ("<a href=\"x\">text", 12),
            ("<x a = 'b' c=d />", 17),
            ("<x-y a:b=\"c\" _d :e f.g-h>", 25),
            ("<img alt=\"a -> b\">", 18),
            ("<a\nb>", 5),
            ("<A1>", 4),
        ] {
            let read = html_tag(text.as_bytes()).map(|tag| tag.len);
            assert_eq!(read, Some(len), "{text:?}");
        }
        for text in [
            "<owner/repo>",
            "<path/to/file>",
            "<step 1>",
            "<a b=>",
            "<a =b>",
            "<a b==c>",
            "<a b=`c`>",
            "<a b=c<d>",
            "<x a=b'c>",
            "<x y='z>",
            "<x y=\"z>",
            "<x y='1'z=\"2\">",
            "<x / >",
            "<x//>",
            "<x -a>",
            "<a b,c>",
            "</a b>",
            "</x/>",
            "<1a>",
            "<a.b>",
            "<a_b>",
            "< a>",
            "<a",
            "<a b",
        ] {
            assert_eq!(html_tag(text.as_bytes()), None, "{text:?}");
        }
        let tag = html_tag(b"<a id=top name='n' hidden class = \"c d\">").expect("a tag");
        let read: Vec<(&[u8], Option<&[u8]>)> = tag.attributes;
        let written: Vec<(&[u8], Option<&[u8]>)> = vec![
            (b"id", Some(b"top")),
            (b"name", Some(b"n")),
            (b"hidden", None),
            (b"class", Some(b"c d")),
        ];
        assert_eq!(read, written);
    }

    #[test]
    fn a_line_that_only_resembles_a_tag_opens_no_raw_html_block() {
        // A placeholder between angle brackets is text: the heading under
        // it is a heading, the fence under it a fence that a blank line
        // does not end.
        for line in [
            "<owner/repo>",
            "<path/to/file>",
            "<step 1>",
            "<x a=>",
            "<x y='z>",
            "</a b>",
        ] {
            let heading = format!("{line}\n## Usage\n");
            assert_eq!(anchors(&heading), vec!["usage"], "{heading:?}");
            let fence = format!("{line}\n```\n\n[x](inside.md)\n```\n[y](after.md)\n");
            assert_eq!(dests(&fence), vec!["after.md"], "{fence:?}");
        }
        // A whole tag alone on its line opens a block that a blank line
        // ends, a `>` in an attribute value included.
        for line in [
            "<br>",
            "<br />",
            "<a href=\"x\">",
            "<img alt=\"a -> b\">",
            "</span >",
            "<my-el foo>",
        ] {
            let heading = format!("{line}\n## Usage\n");
            assert_eq!(anchors(&heading), Vec::<String>::new(), "{heading:?}");
            let link = format!("{line}\n[x](a.md)\n\n[y](b.md)\n");
            let navigable: Vec<bool> = links(&link).iter().map(|link| link.navigable).collect();
            assert_eq!(navigable, vec![false, true], "{link:?}");
        }
        // With text after it, or under a line of a paragraph, it opens none.
        for text in ["<br> x\n## Usage\n", "text\n<br>\n## Usage\n"] {
            assert_eq!(anchors(text), vec!["usage"], "{text:?}");
        }
    }

    #[test]
    fn a_comment_inside_a_raw_html_block_is_blanked() {
        for text in [
            "<div>\n<!-- [x](gone.md) -->\n</div>\n",
            "<div>\n<!--\n[x](gone.md)\n-->\n</div>\n",
            "<!-- a --> <!-- [x](gone.md) -->\n",
            "<!--\na\n--> <!-- [x](gone.md) -->\n",
            "<img src=\"logo.png\">\n<!-- [x](gone.md) -->\n",
            "> <div>\n> <!--\n> [x](gone.md) -->\n",
        ] {
            assert_eq!(dests(text), Vec::<String>::new(), "{text:?}");
            assert!(!prose(text).any.contains("gone"), "{text:?}");
        }
        // What stands between two comments is shown.
        assert_eq!(
            dests("<div>\n<!-- a --> [x](seen.md) <!-- b -->\n</div>\n"),
            vec!["seen.md"]
        );
        // An anchor declared in such a comment is none.
        assert_eq!(
            anchors("<div>\n<!-- <a id=\"old\"></a> -->\n<a id=\"kept\"></a>\n</div>\n"),
            vec!["kept"]
        );
        // A comment ends in its block. One the block leaves open hides
        // nothing: not what follows it in the block, not what a later
        // block or a later paragraph holds before a `-->`.
        for text in [
            "<div>\n<!-- open [x](seen.md)\n\n[y](after.md) -->\n",
            "- <div>\n  <!-- open [x](seen.md)\n<div> --> [y](after.md)\n",
        ] {
            assert_eq!(dests(text), vec!["seen.md", "after.md"], "{text:?}");
        }
    }

    #[test]
    fn a_block_of_raw_text_holds_no_comment_and_no_tag() {
        for tag in ["script", "style", "textarea"] {
            let text = format!(
                "<{tag}>\n<!-- [x](seen.md) -->\n<a id=\"inside\">\n</{tag}>\n<a id=\"after\">\n"
            );
            assert_eq!(
                shown(&text),
                vec![("seen.md".to_string(), false)],
                "{text:?}"
            );
            assert_eq!(anchors(&text), vec!["after"], "{text:?}");
            // No line of it is prose a rule may require.
            assert!(!prose(&text).every.contains("inside"), "{text:?}");
            let one_line = format!("<{tag}><!-- [x](seen.md) --></{tag}>\n");
            assert_eq!(dests(&one_line), vec!["seen.md"], "{one_line:?}");
        }
        // `pre` holds HTML: its comments are comments, its tags are tags.
        let text = "<pre>\n<!-- [x](gone.md) -->\n<a id=\"inside\">\n</pre>\n<a id=\"after\">\n";
        assert_eq!(dests(text), Vec::<String>::new());
        assert_eq!(anchors(text), vec!["inside", "after"]);
    }

    #[test]
    fn a_definition_is_read_where_a_paragraph_starts() {
        // On a later line of a paragraph it is text: its label names
        // nothing, and the brackets that use it are no link.
        let inside = "Read the [Glossary][g] when unclear.\n[g]: glossary.md\n";
        assert_eq!(dests(inside), Vec::<String>::new());
        let apart = links("Read the [Glossary][g] when unclear.\n\n[g]: glossary.md\n");
        assert_eq!(apart.len(), 1);
        assert!(apart[0].navigable);
        // One follows another, text follows the last, and what follows the
        // text is text.
        assert_eq!(
            dests("[a]: a.md\n[b]: b.md\ntext [a] [b]\n[c]: c.md\n"),
            vec!["a.md", "b.md"]
        );
        // A link written in a definition is no link a reader can follow.
        let in_a_title = links("[a]: x.md \"see [t](y.md)\"\n\nUse [a].\n");
        let followed: Vec<&str> = in_a_title
            .iter()
            .filter(|link| link.navigable)
            .map(|link| link.dest.as_str())
            .collect();
        assert_eq!(followed, vec!["x.md"]);
    }

    #[test]
    fn a_definition_ends_with_its_destination_or_with_its_title() {
        for text in [
            "[a]: x.md \"t\"\n",
            "[a]: x.md 't'\n",
            "[a]: x.md (t)\n",
            "[a]: x.md\n\"t\"\n",
            "[a]: x.md \"t\nu\"\n",
            "[a]:\nx.md\n'title'  \n",
            "[a]: <x.md>\n",
            // A title that something follows on its own line, or that
            // nothing closes, is the text after the definition.
            "[a]: x.md\n\"t\" more\n",
            "[a]: x.md\n\"t\nmore\n",
        ] {
            assert_eq!(dests(text), vec!["x.md"], "{text:?}");
        }
        assert_eq!(
            prose("[a]: x.md\n\"t\" more\n").every,
            "         \n\"t\" more\n"
        );
        // Something after the destination or after the title on its line,
        // a title glued to the destination, a label that is none.
        for text in [
            "[a]: x.md more\n",
            "[a]: x.md \"t\" more\n",
            "[a]: x.md \"t\n",
            "[a]: <x.md>\"t\"\n",
            "[a] : x.md\n",
            "[a]:\n",
            "[]: x.md\n",
            "[a\\]: x.md\n",
        ] {
            assert_eq!(dests(text), Vec::<String>::new(), "{text:?}");
        }
    }

    #[test]
    fn definitions_are_no_text_of_a_heading() {
        assert_eq!(anchors("[up]: ../README.md\nGuide\n=====\n"), vec!["guide"]);
        assert_eq!(
            anchors("[up]: up.md\nGuide\n---\n[b]: b.md\n"),
            vec!["guide"]
        );
        // A paragraph made of definitions holds nothing to underline: `===`
        // starts a paragraph, in which a definition is text, and `---` is a
        // rule, after which a definition is one.
        assert_eq!(anchors("[up]: up.md\n===\n"), Vec::<String>::new());
        assert_eq!(dests("[up]: up.md\n===\n[b]: b.md\n"), vec!["up.md"]);
        assert_eq!(
            dests("[up]: up.md\n---\n[b]: b.md\n"),
            vec!["up.md", "b.md"]
        );
    }

    #[test]
    fn a_definition_is_no_prose_a_rule_may_require() {
        let views = prose("[agents]:\n@AGENTS.md\n\ntext\n");
        assert_eq!(views.every, "         \n          \n\ntext\n");
        assert_eq!(views.any, "[agents]:\n@AGENTS.md\n\ntext\n");
        // No code span opens in a definition: the line after it is read
        // alone.
        let after = prose("[a]: /u \"`\"\n@other `x`\n").any;
        assert_eq!(after, "[a]: /u \"`\"\n@other    \n");
        // The text after a definition is a span of its own: no code span
        // runs into it from the paragraph before.
        let apart = "a `b\n\n[d]: /u\nc` @e\n";
        assert_eq!(prose(apart).any, apart);
    }

    #[test]
    fn an_inline_link_closes_in_the_text_that_holds_it() {
        // A title that nothing closes, text after the title, a parenthesis
        // left open in the destination, a title glued to the destination; a
        // closing parenthesis that stands after the heading, or after the
        // paragraph.
        for text in [
            "See [page](page.md \"draft\n",
            "See [page](page.md \"draft\" more)\n",
            "See [page](page.md (draft\n",
            "See [page](page.md 'draft)\n",
            "See [page](pa(ge.md \"t\")\n",
            "See [page](<page.md>\"t\")\n",
            "# See [page](page.md\n)\n",
            "    See [page](page.md\n)\n",
            "See [page](page.md\n\n)\n",
            "See [page](page.md \"draft\n\n\")\n",
        ] {
            assert_eq!(dests(text), Vec::<String>::new(), "{text:?}");
        }
        for text in [
            "See [page](page.md \"draft\")\n",
            "See [page](page.md\n\"draft\"\n)\n",
            "See [page](page.md 'a\nb' )\n",
            "See [page](page.md (draft))\n",
            "See [page]( page.md )\n",
            "- See [page](page.md\n  \"draft\")\n",
        ] {
            assert_eq!(dests(text), vec!["page.md"], "{text:?}");
        }
    }

    #[test]
    fn an_explicit_anchor_is_declared_by_a_tag_a_browser_reads() {
        // Shown as code, written as a comparison, escaped, or held by a
        // block of raw text: no tag, so no anchor.
        for text in [
            "    <a id=\"top\"></a>\n",
            "If a < b and id=\"top\" then c > d.\n",
            "\\<a id=\"top\">\n",
            "<script>\nlet a = '<a id=\"top\">';\n</script>\n",
        ] {
            assert_eq!(anchors(text), Vec::<String>::new(), "{text:?}");
        }
        // A tag in a paragraph, with words that read as attributes, with a
        // value written without quotation marks, over two lines, in a
        // heading, in a raw HTML block.
        for text in [
            "See <a id=\"top\"></a> here.\n",
            "See <b and id=\"top\" then c > d.\n",
            "<a id=top></a>\n",
            "Go <a\n  id='top'></a> up.\n",
            "<div>\n<a name=\"top\"></a>\n</div>\n",
            "<div>\n<a\n  name=\"top\"></a>\n</div>\n",
            // Raw HTML has no backslash escape.
            "<div>\n\\<a id=\"top\"></a>\n</div>\n",
        ] {
            assert_eq!(anchors(text), vec!["top"], "{text:?}");
        }
        assert_eq!(anchors("# T <a id=\"top\"></a>\n"), vec!["t", "top"]);
    }

    #[test]
    fn what_only_resembles_a_tag_is_text_of_a_heading_and_of_a_link() {
        assert_eq!(anchors("# Clone <owner/repo>\n"), vec!["clone-ownerrepo"]);
        assert_eq!(anchors("# Use <step 1> now\n"), vec!["use-step-1-now"]);
        assert!(shows_text(b"<owner/repo>"));
        assert!(links("[<owner/repo>](a.md)\n")[0].navigable);
        // A tag shows nothing by itself.
        assert_eq!(anchors("# Clone <owner repo>\n"), vec!["clone"]);
        assert_eq!(anchors("# Use <b>step 1</b> now\n"), vec!["use-step-1-now"]);
        assert!(!shows_text(b"<owner repo>"));
        assert!(!links("[<owner repo>](a.md)\n")[0].navigable);
    }
}
