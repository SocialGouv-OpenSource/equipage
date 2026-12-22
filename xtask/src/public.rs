//! The `public` guard: nothing internal reaches a public repository.
//!
//! - **P1** every URL host is on the allow-list.
//! - **P2** no path under a user's home directory.
//! - **P3** every e-mail address is on the allow-list.
//!
//! No file is skipped: every reading of every file is scanned (see
//! [`Entry::readings`]), line by line.
//!
//! The allow-list is the file `xtask/public-hosts.txt` of the judged tree
//! itself: one entry per line, `#` starts a comment.
//!
//! - `host.example` allows exactly that host;
//! - `*.suffix.example` allows every sub-domain of the suffix, not the
//!   suffix itself;
//! - `mail:local@host.example` allows exactly that address;
//! - `mail:@host.example` (or `mail:@*.suffix.example`) allows every address
//!   of that domain.
//!
//! A host entry allows no e-mail address: a public host has private
//! mailboxes. Comparison is exact and case-insensitive, never a substring
//! test. A wildcard never covers a whole top-level domain, the reserved
//! documentation names apart. A URL whose host cannot be read as a plain
//! host name is compared as written, so it is refused unless listed.
//!
//! What P1 does not see: a host written without any scheme (`host:port`,
//! a bare name in prose), and a single label after two slashes in running
//! text, where two slashes also start a comment. Both are left to the
//! deny-list of `publish-check`.

use std::borrow::Cow;
use std::net::{Ipv4Addr, Ipv6Addr};

use crate::tree::{Entry, Tree, Violation};

pub const ALLOW_LIST_PATH: &str = "xtask/public-hosts.txt";

pub const RULE_HOST: &str = "P1";
pub const RULE_HOME: &str = "P2";
pub const RULE_MAIL: &str = "P3";

/// Schemes whose clients skip any number of slashes and backslashes after
/// the colon, one included, before reading the host.
const WEB_SCHEMES: [&str; 5] = ["http", "https", "ws", "wss", "ftp"];

/// Top-level names reserved for documentation and tests: the only single
/// labels a wildcard may cover.
const RESERVED_LABELS: [&str; 4] = ["example", "test", "invalid", "localhost"];

#[derive(Debug, Clone, PartialEq, Eq)]
enum HostPattern {
    Exact(String),
    /// Holds the suffix with its leading dot.
    SubdomainsOf(String),
}

impl HostPattern {
    fn parse(entry: &str) -> Result<Self, String> {
        let lower = entry.to_lowercase();
        let (wildcard, name) = match lower.strip_prefix("*.") {
            Some(suffix) => (true, suffix),
            None => (false, lower.as_str()),
        };
        let plain = !name.is_empty()
            && !name.starts_with('.')
            && !name.ends_with('.')
            && !name
                .chars()
                .any(|c| c.is_whitespace() || matches!(c, '*' | '/' | '@' | '\\'));
        if !plain {
            return Err(format!("`{entry}` is neither a host nor `*.suffix`"));
        }
        if !wildcard {
            return Ok(Self::Exact(name.to_string()));
        }
        if !name.contains('.') && !RESERVED_LABELS.contains(&name) {
            return Err(format!(
                "`{entry}` covers a whole top-level domain: a wildcard over one label is accepted only for {}",
                RESERVED_LABELS.join(", ")
            ));
        }
        Ok(Self::SubdomainsOf(format!(".{name}")))
    }

    /// `host` is already in lower case.
    fn matches(&self, host: &str) -> bool {
        match self {
            Self::Exact(name) => host == name,
            Self::SubdomainsOf(suffix) => host.len() > suffix.len() && host.ends_with(suffix),
        }
    }
}

/// True for an address literal of the ranges reserved for documentation:
/// 192.0.2.0/24, 198.51.100.0/24, 203.0.113.0/24 and 2001:db8::/32. They
/// name no machine, so the rule allows them without an entry.
fn is_documentation_address(host: &str) -> bool {
    if let Some(inner) = host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return inner
            .parse::<Ipv6Addr>()
            .is_ok_and(|address| address.segments()[..2] == [0x2001, 0x0db8]);
    }
    host.parse::<Ipv4Addr>().is_ok_and(|address| {
        matches!(
            address.octets(),
            [192, 0, 2, _] | [198, 51, 100, _] | [203, 0, 113, _]
        )
    })
}

/// The parsed allow-list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AllowList {
    hosts: Vec<HostPattern>,
    mail_addresses: Vec<String>,
    mail_domains: Vec<HostPattern>,
}

impl AllowList {
    /// Parses the allow-list; a malformed entry is an error naming its line,
    /// because an entry read wrongly would allow or refuse the wrong thing.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut list = Self::default();
        for (index, raw) in text.lines().enumerate() {
            let entry = raw.split('#').next().unwrap_or(raw).trim();
            if entry.is_empty() {
                continue;
            }
            list.add(entry)
                .map_err(|error| format!("line {}: {error}", index + 1))?;
        }
        Ok(list)
    }

    fn add(&mut self, entry: &str) -> Result<(), String> {
        let Some(mail) = entry.strip_prefix("mail:") else {
            self.hosts.push(HostPattern::parse(entry)?);
            return Ok(());
        };
        let (local, domain) = mail
            .split_once('@')
            .ok_or_else(|| format!("`{entry}` has no `@`"))?;
        let pattern = HostPattern::parse(domain)?;
        if local.is_empty() {
            self.mail_domains.push(pattern);
        } else if local.chars().any(char::is_whitespace)
            || matches!(pattern, HostPattern::SubdomainsOf(_))
        {
            return Err(format!(
                "`{entry}` is neither `mail:local@host` nor `mail:@host`"
            ));
        } else {
            self.mail_addresses.push(mail.to_lowercase());
        }
        Ok(())
    }

    pub fn allows_host(&self, host: &str) -> bool {
        let host = host.to_lowercase();
        is_documentation_address(&host) || self.hosts.iter().any(|pattern| pattern.matches(&host))
    }

    pub fn allows_mail(&self, address: &str) -> bool {
        let address = address.to_lowercase();
        let Some((_, domain)) = address.rsplit_once('@') else {
            return false;
        };
        self.mail_addresses.contains(&address)
            || self
                .mail_domains
                .iter()
                .any(|pattern| pattern.matches(domain))
    }
}

/// The allow-list the tree carries. A tree without a usable one is an
/// error: the guard never passes without its allow-list.
pub fn allow_list(tree: &Tree) -> Result<AllowList, String> {
    let entry = tree.get(ALLOW_LIST_PATH).ok_or_else(|| {
        format!(
            "{ALLOW_LIST_PATH} is not among the listed files: the public guard needs its allow-list"
        )
    })?;
    if entry.is_symlink {
        return Err(format!(
            "{ALLOW_LIST_PATH} is a symbolic link: the allow-list is a regular file"
        ));
    }
    AllowList::parse(&entry.text()).map_err(|error| format!("{ALLOW_LIST_PATH}: {error}"))
}

/// Judges every file of the tree against the allow-list it carries.
pub fn check(tree: &Tree) -> Result<Vec<Violation>, String> {
    Ok(check_with(tree, &allow_list(tree)?))
}

/// As [`check`], with an allow-list already parsed. The allow-list file is
/// exempt from P1 and P3, since it names what it allows, and from nothing
/// else.
pub fn check_with(tree: &Tree, allow: &AllowList) -> Vec<Violation> {
    let mut violations = Vec::new();
    for entry in tree.entries() {
        let found = scan(entry, allow);
        if entry.path == ALLOW_LIST_PATH {
            violations.extend(
                found
                    .into_iter()
                    .filter(|violation| violation.rule == RULE_HOME),
            );
        } else {
            violations.extend(found);
        }
    }
    violations.sort();
    violations
}

/// Applies the three rules to every reading of one text, line by line.
pub fn scan(entry: &Entry, allow: &AllowList) -> Vec<Violation> {
    let mut violations = Vec::new();
    for reading in entry.readings() {
        scan_reading(&entry.path, &reading, allow, &mut violations);
    }
    violations.sort();
    violations.dedup();
    violations
}

fn scan_reading(path: &str, text: &str, allow: &AllowList, violations: &mut Vec<Violation>) {
    for (index, line) in text.lines().enumerate() {
        let number = Some(index + 1);
        for url in url_hosts(line) {
            let detail = match url {
                UrlHost::Host(host) if allow.allows_host(&host) => continue,
                UrlHost::Host(host) => format!("URL host `{host}` is not in {ALLOW_LIST_PATH}"),
                UrlHost::Ambiguous {
                    quotation_ends,
                    after_last_at,
                } => format!(
                    "URL host is ambiguous: `{quotation_ends}` when the quotation mark ends the URL, `{after_last_at}` after the last `@`"
                ),
            };
            violations.push(Violation::new(path, number, RULE_HOST, detail));
        }
        for home in home_paths(line) {
            violations.push(Violation::new(
                path,
                number,
                RULE_HOME,
                format!("path under a home directory `{home}`"),
            ));
        }
        for address in mail_addresses(line) {
            if !allow.allows_mail(&address) {
                violations.push(Violation::new(
                    path,
                    number,
                    RULE_MAIL,
                    format!("e-mail address `{address}` is not in {ALLOW_LIST_PATH}"),
                ));
            }
        }
    }
}

/// The host a URL names, in lower case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrlHost {
    /// Every reader of the URL opens this host.
    Host(String),
    /// A quotation mark or a closing bracket sits before an `@` in the
    /// authority: a reader that ends the URL there opens the first host, a
    /// reader that takes what follows the last `@` opens the second.
    Ambiguous {
        quotation_ends: String,
        after_last_at: String,
    },
}

/// The host of every URL of the line, as the client that opens the URL
/// reads it. Three spellings are URLs:
///
/// - a scheme of two characters or more, a colon, and two or more slashes or
///   backslashes in any mix (`\/` counts as one slash, as JSON writes it);
/// - a web scheme, a colon, and one slash or backslash or more: its clients
///   skip them all;
/// - `//host` after `(`, `=` or a quotation mark, whatever the host; after
///   white space or at the start of the line, where two slashes also start
///   a comment, only when an address follows (see [`reads_as_an_address`]).
///
/// An empty authority (`file:///x`, a scheme alone) names no host.
pub fn url_hosts(line: &str) -> Vec<UrlHost> {
    let mut found: Vec<(usize, UrlHost)> = Vec::new();
    for (colon, _) in line.match_indices(':') {
        if let Some(start) = authority_after_scheme(line, colon)
            && let Some(host) = read_host(&line[start..])
        {
            found.push((colon, host));
        }
    }
    for (slashes, _) in line.match_indices("//") {
        let rest = &line[slashes + 2..];
        let judged = match line[..slashes].chars().next_back() {
            Some('(' | '=' | '"' | '\'') => true,
            Some(c) if !c.is_whitespace() => false,
            _ => reads_as_an_address(authority(rest)),
        };
        if judged && let Some(host) = read_host(rest) {
            found.push((slashes, host));
        }
    }
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, host)| host).collect()
}

/// Where the authority starts when the colon at `colon` ends a scheme that
/// is followed by enough slashes.
fn authority_after_scheme(line: &str, colon: usize) -> Option<usize> {
    let run = line[..colon]
        .bytes()
        .rev()
        .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'.' | b'-'))
        .count();
    // A scheme starts with a letter; a single letter is a drive, not a scheme.
    let scheme = line[colon - run..colon].trim_start_matches(|c: char| !c.is_ascii_alphabetic());
    if scheme.len() < 2 {
        return None;
    }
    let after = colon + 1;
    let mut ends = Vec::new();
    let mut at = after;
    loop {
        let ahead = &line[at..];
        at += match slash(ahead) {
            Some(length) => length,
            None if ahead.starts_with('\\') => 1,
            None => break,
        };
        ends.push(at);
    }
    let web = WEB_SCHEMES
        .iter()
        .any(|known| scheme.eq_ignore_ascii_case(known));
    let skipped = if web { ends.last() } else { ends.get(1) };
    skipped.copied()
}

/// What ends a quotation or a markdown link around a URL.
fn closes_a_quotation(c: char) -> bool {
    matches!(c, '"' | '\'' | '`' | '>' | ')')
}

fn before_a_quotation_end(text: &str) -> &str {
    text.find(closes_a_quotation).map_or(text, |at| &text[..at])
}

fn after_last_at(text: &str) -> &str {
    text.rsplit_once('@').map_or(text, |(_, host)| host)
}

/// The authority that starts `rest`: it ends at a slash, a backslash, `?`,
/// `#`, white space or the end of the line.
fn authority(rest: &str) -> &str {
    let end = rest
        .find(|c: char| c.is_whitespace() || matches!(c, '/' | '?' | '#' | '\\'))
        .unwrap_or(rest.len());
    &rest[..end]
}

/// Reads the host of the authority that starts `rest`.
fn read_host(rest: &str) -> Option<UrlHost> {
    let authority = authority(rest);
    let cut_first = host_of(after_last_at(before_a_quotation_end(authority)));
    let at_first = host_of(before_a_quotation_end(after_last_at(authority)));
    if cut_first != at_first {
        Some(UrlHost::Ambiguous {
            quotation_ends: cut_first,
            after_last_at: at_first,
        })
    } else if cut_first.is_empty() {
        None
    } else {
        Some(UrlHost::Host(cut_first))
    }
}

/// The punctuation of a sentence or of markup that follows a host without
/// being part of it.
const AFTER_A_HOST: [char; 9] = ['.', ',', ';', '!', '*', '_', ']', '}', '|'];

/// The host of `host[:port]`, in lower case, without the punctuation of the
/// sentence around it. An IPv6 literal keeps its brackets.
fn host_of(host_port: &str) -> String {
    let host = if host_port.starts_with('[') {
        match host_port.find(']') {
            Some(close) => &host_port[..=close],
            None => host_port,
        }
    } else {
        host_port
            .split(':')
            .next()
            .unwrap_or(host_port)
            .trim_end_matches(AFTER_A_HOST)
    };
    host.to_lowercase()
}

/// True when `authority` reads as something a client opens and not as the
/// first word of a comment: a dotted host name, a dotted IPv4 literal or a
/// bracketed IPv6 literal, alone or followed by a colon and a port made of
/// digits. A single label, user information or any other text does not.
fn reads_as_an_address(authority: &str) -> bool {
    let text = before_a_quotation_end(authority);
    let (named, after) = match text.strip_prefix('[') {
        Some(inner) => match inner.split_once(']') {
            Some((literal, after)) => (literal.parse::<Ipv6Addr>().is_ok(), after),
            None => return false,
        },
        None => {
            let (host, after) = text.split_at(text.find(':').unwrap_or(text.len()));
            (is_dotted_name(host.trim_end_matches(AFTER_A_HOST)), after)
        }
    };
    let port = after.trim_end_matches(AFTER_A_HOST);
    named
        && (port.is_empty()
            || port.strip_prefix(':').is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
            }))
}

/// True for two labels or more, each made of letters, digits, hyphens and
/// underscores. A last label made of digits ends an address literal or a
/// version number (`1.2`): only the literal is a name.
fn is_dotted_name(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    let plain = |label: &&str| {
        !label.is_empty()
            && label
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
    };
    let numeric = |label: &&str| label.bytes().all(|byte| byte.is_ascii_digit());
    labels.len() >= 2
        && labels.iter().all(plain)
        && (!labels.last().is_some_and(numeric) || host.parse::<Ipv4Addr>().is_ok())
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '.' | '_' | '-')
}

/// True when the last character of `before` follows a backslash: in source
/// code and in JSON it is then the letter of an escape sequence (`\n`), not
/// the end of a path.
fn ends_with_escape(before: &str) -> bool {
    before.chars().rev().nth(1) == Some('\\')
}

/// Length of the slash that starts `rest`: one for `/`, two for `\/`, the
/// slash as JSON writes it.
fn slash(rest: &str) -> Option<usize> {
    match rest.as_bytes() {
        [b'/', ..] => Some(1),
        [b'\\', b'/', ..] => Some(2),
        _ => None,
    }
}

/// One path component at the start of `rest`: the separators before it,
/// slashes and backslashes in any number, then the name. Gives the name,
/// what follows it, and whether a backslash was among the separators; the
/// backslash of an escaped slash is not one.
fn component(rest: &str) -> Option<(&str, &str, bool)> {
    let mut separators = 0;
    let mut backslash = false;
    loop {
        let ahead = &rest[separators..];
        if let Some(length) = slash(ahead) {
            separators += length;
        } else if ahead.starts_with('\\') {
            separators += 1;
            backslash = true;
        } else {
            break;
        }
    }
    if separators == 0 {
        return None;
    }
    let after = &rest[separators..];
    let name: usize = after
        .chars()
        .take_while(|&c| is_name_char(c))
        .map(char::len_utf8)
        .sum();
    Some((&after[..name], &after[name..], backslash))
}

/// The component naming a user at the start of `rest`. A placeholder
/// (`<name>`, `$USER`, `*`) or a run of dots names nobody.
fn user(rest: &str) -> Option<&str> {
    let (name, _, _) = component(rest)?;
    name.chars().any(|c| c != '.').then_some(name)
}

/// The home directory that the path starting `rest` lies under, when `rest`
/// starts with one of the known spellings.
fn home_at(rest: &str) -> Option<String> {
    let (first, after_first, backslash) = component(rest)?;
    if backslash {
        return first
            .eq_ignore_ascii_case("users")
            .then(|| user(after_first))
            .flatten()
            .map(|name| format!("\\{first}\\{name}"));
    }
    match first {
        "home" | "Users" => user(after_first).map(|name| format!("/{first}/{name}")),
        // The directory alone names nobody: only what lies under it is
        // somebody's file.
        "root" => component(after_first)
            .filter(|(name, _, _)| !name.is_empty())
            .map(|_| "/root".to_string()),
        "var" | "export" => {
            let (second, after_second, _) = component(after_first)?;
            (second == "home")
                .then(|| user(after_second))
                .flatten()
                .map(|name| format!("/{first}/home/{name}"))
        }
        "mnt" => {
            let (drive, after_drive, _) = component(after_first)?;
            let (third, after_third, _) = component(after_drive)?;
            (!drive.is_empty() && third == "Users")
                .then(|| user(after_third))
                .flatten()
                .map(|name| format!("/mnt/{drive}/Users/{name}"))
        }
        _ => None,
    }
}

/// `~name` when `rest` starts with the home shorthand of a named user and a
/// path follows. `~/` names nobody, and `~word` alone is how prose writes
/// "about".
fn tilde_home_at(rest: &str) -> Option<String> {
    let after = rest.strip_prefix('~')?;
    let name: String = after.chars().take_while(|&c| is_name_char(c)).collect();
    let named = name.starts_with(|c: char| c.is_alphabetic() || c == '_');
    (named && slash(&after[name.len()..]).is_some()).then(|| format!("~{name}"))
}

/// True when a path can start at `at`: nothing before it, or something that
/// is neither a path component nor the end of a variable or of the home
/// shorthand. A flag glued to its value (`-I`, `-L`, `-o`) also starts one.
fn starts_a_path(line: &str, at: usize) -> bool {
    let before = &line[..at];
    let continues = |c: char| is_name_char(c) || matches!(c, '~' | '}' | ')');
    let Some(previous) = before.chars().next_back() else {
        return true;
    };
    if !continues(previous) || ends_with_escape(before) {
        return true;
    }
    let run: usize = before
        .chars()
        .rev()
        .take_while(|&c| c.is_alphanumeric() || matches!(c, '-' | '_'))
        .map(char::len_utf8)
        .sum();
    let (head, flag) = before.split_at(before.len() - run);
    flag.starts_with('-')
        && head
            .chars()
            .next_back()
            .is_none_or(|c| !continues(c) && !matches!(c, '/' | '\\'))
}

/// Every home directory a path of the line lies under, in these spellings:
/// a user's directory under `home` or `Users` at the root of the file
/// system, under `var/home`, `export/home` or `mnt/<x>/Users`; anything
/// under the home of root; `Users` after backslashes, with or without a
/// drive letter; and the `~` shorthand followed by a user name and a slash.
/// Repeated separators count as one, and a slash escaped as JSON writes it
/// (`\/`) is a slash.
///
/// The path is reported where a path can start (see [`starts_a_path`]), so
/// not after a variable, `~/`, `..`, a host name or another directory.
pub fn home_paths(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut found = Vec::new();
    for at in 0..bytes.len() {
        let home = match bytes[at] {
            b'/' | b'\\' if at == 0 || !matches!(bytes[at - 1], b'/' | b'\\') => {
                home_at(&line[at..])
            }
            b'~' => tilde_home_at(&line[at..]),
            _ => None,
        };
        if let Some(home) = home
            && starts_a_path(line, at)
        {
            found.push(home);
        }
    }
    found
}

/// Replaces the spellings that stand for `@` in a URL or in HTML: `%40`,
/// `&commat;` and the numeric references of code point 64.
fn decode_at_signs(line: &str) -> Cow<'_, str> {
    if !line.contains(['%', '&']) {
        return Cow::Borrowed(line);
    }
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(['%', '&']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match encoded_at_sign(rest) {
            Some(length) => {
                out.push('@');
                rest = &rest[length..];
            }
            None => {
                out.push_str(&rest[..1]);
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// Length of the encoded `@` that starts `text`, if one does.
fn encoded_at_sign(text: &str) -> Option<usize> {
    if text.starts_with("%40") {
        return Some(3);
    }
    let end = text.find(';')?;
    let name = text[..end].strip_prefix('&')?;
    let code = if name == "commat" {
        64
    } else if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        name.strip_prefix('#')?.parse().ok()?
    };
    (code == 64).then_some(end + 1)
}

/// The local part that ends `before`, written without quotation marks.
fn plain_local(before: &str) -> &str {
    let length: usize = before
        .chars()
        .rev()
        .take_while(|&c| is_name_char(c) || matches!(c, '+' | '%'))
        .map(char::len_utf8)
        .sum();
    let (head, local) = before.split_at(before.len() - length);
    // After a backslash, `n`, `r` and `t` are the escape sequences that put
    // a value on a line of its own in source code and in JSON: the letter
    // is not part of the name. Any other letter is.
    let escaped = head.ends_with('\\') && local.starts_with(['n', 'r', 't']);
    local[usize::from(escaped)..].trim_start_matches('.')
}

/// The local part written between the quotation marks that end `before`:
/// what an address allows there, white space excepted, with a letter or a
/// digit in it.
fn quoted_local(before: &str) -> Option<&str> {
    let inner = before.strip_suffix('"')?;
    let content = &inner[inner.rfind('"')? + 1..];
    let allowed = |c: char| is_name_char(c) || "+%!#$&*/=?^{|}~'".contains(c);
    (content.chars().all(allowed) && content.chars().any(char::is_alphanumeric)).then_some(content)
}

/// Every e-mail address of the line, in lower case: a local part, `@` in
/// any of its spellings, and a dotted domain whose last label is alphabetic
/// with two letters or more, or starts with `xn--`. A version pin
/// (`tool@1.2.3`) is not an address.
pub fn mail_addresses(line: &str) -> Vec<String> {
    let line = decode_at_signs(line);
    let mut found = Vec::new();
    for (at, _) in line.match_indices('@') {
        let before = &line[..at];
        let local = quoted_local(before).unwrap_or_else(|| plain_local(before));
        let domain: String = line[at + 1..]
            .chars()
            .take_while(|&c| c.is_alphanumeric() || matches!(c, '.' | '-'))
            .collect();
        let domain = domain.trim_end_matches(['.', '-']);
        let labels: Vec<&str> = domain.split('.').collect();
        let top_level = labels.last().copied().unwrap_or("");
        let dotted = labels.len() >= 2 && labels.iter().all(|label| !label.is_empty());
        let alphabetic =
            top_level.chars().count() >= 2 && top_level.chars().all(char::is_alphabetic);
        let punycode = top_level.len() > 4
            && top_level
                .get(..4)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("xn--"));
        if !local.is_empty() && dotted && (alphabetic || punycode) {
            found.push(format!("{local}@{domain}").to_lowercase());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALLOW: &str = "\
# hosts
github.com          # the forge
docs.rs
*.example
[100::7]
198.18.0.7
mail:noreply@anthropic.com
mail:@users.noreply.github.com
mail:@*.example
";

    /// Builds a URL at run time, so that this source holds no URL of a host
    /// the real allow-list refuses.
    fn url(scheme: &str, authority: &str) -> String {
        [scheme, "://", authority, "/path"].concat()
    }

    fn https(authority: &str) -> String {
        url("https", authority)
    }

    fn mail(local: &str, domain: &str) -> String {
        [local, "@", domain].concat()
    }

    fn home(root: &str, name: &str) -> String {
        ["/", root, "/", name].concat()
    }

    fn tree(files: &[(&str, &str)]) -> Tree {
        let mut entries: Vec<Entry> = files
            .iter()
            .map(|(path, content)| Entry::file(*path, *content))
            .collect();
        entries.push(Entry::file(ALLOW_LIST_PATH, ALLOW));
        Tree::new(entries).expect("distinct paths")
    }

    /// The pieces of a fixture, joined at run time: this source then holds
    /// nothing the guard refuses when it reads its own tests.
    fn cat(pieces: &[&str]) -> String {
        pieces.concat()
    }

    /// The hosts of a line, an ambiguous one as `first|second`.
    fn hosts(line: &str) -> Vec<String> {
        url_hosts(line)
            .into_iter()
            .map(|url| match url {
                UrlHost::Host(host) => host,
                UrlHost::Ambiguous {
                    quotation_ends,
                    after_last_at,
                } => format!("{quotation_ends}|{after_last_at}"),
            })
            .collect()
    }

    fn found(tree: &Tree) -> Vec<(String, Option<usize>, &'static str)> {
        check(tree)
            .expect("the tree carries its allow-list")
            .into_iter()
            .map(|violation| (violation.path, violation.line, violation.rule))
            .collect()
    }

    fn one(
        path: &str,
        line: usize,
        rule: &'static str,
    ) -> Vec<(String, Option<usize>, &'static str)> {
        vec![(path.to_string(), Some(line), rule)]
    }

    const NONE: Vec<(String, Option<usize>, &str)> = Vec::new();

    /// The rule one line of text breaks in a file named `a.txt`.
    fn line_breaks(text: &str) -> Vec<(String, Option<usize>, &'static str)> {
        found(&tree(&[("a.txt", text)]))
    }

    #[test]
    fn p1_p2_p3_a_clean_tree_passes() {
        let text = format!(
            "See {} and {}.\nWrite to {} or {}.\nPaths: /home/ and /Users/<name>/ are placeholders, $HOME/home/x is relative.\nPin go-task@3.53.1 and actions/checkout@v4.\n",
            https("github.com"),
            https("docs.rs"),
            mail("noreply", "anthropic.com"),
            mail("someone", "users.noreply.github.com"),
        );
        assert_eq!(line_breaks(&text), NONE);
    }

    #[test]
    fn p1_a_url_whose_host_is_not_listed_is_reported_with_its_line() {
        let text = format!("first line\nsee {}\n", https("intranet.corp.test"));
        assert_eq!(line_breaks(&text), one("a.txt", 2, "P1"));
    }

    #[test]
    fn p1_a_host_that_only_ends_with_an_allowed_host_is_refused() {
        assert_eq!(
            line_breaks(&https("evil-github.com")),
            one("a.txt", 1, "P1")
        );
        assert_eq!(line_breaks(&https("notgithub.com")), one("a.txt", 1, "P1"));
        assert_eq!(line_breaks(&https("api.github.com")), one("a.txt", 1, "P1"));
    }

    #[test]
    fn p1_a_host_that_only_starts_with_an_allowed_host_is_refused() {
        assert_eq!(
            line_breaks(&https("github.com.evil.test")),
            one("a.txt", 1, "P1")
        );
        assert_eq!(
            line_breaks(&https("github.community")),
            one("a.txt", 1, "P1")
        );
    }

    #[test]
    fn p1_a_wildcard_allows_sub_domains_and_not_the_suffix_itself() {
        assert_eq!(line_breaks(&https("gateway.example")), NONE);
        assert_eq!(line_breaks(&https("a.b.example")), NONE);
        assert_eq!(line_breaks(&https("example")), one("a.txt", 1, "P1"));
        assert_eq!(line_breaks(&https("badexample")), one("a.txt", 1, "P1"));
    }

    #[test]
    fn p1_hosts_and_schemes_are_compared_without_regard_to_case() {
        assert_eq!(line_breaks(&url("HTTPS", "GitHub.COM")), NONE);
        assert_eq!(
            line_breaks(&url("HTTPS", "Intranet.Corp.Test")),
            one("a.txt", 1, "P1")
        );
        assert_eq!(
            hosts(&url("Https", "Intranet.Corp.Test")),
            vec!["intranet.corp.test"]
        );
    }

    #[test]
    fn p1_a_url_followed_by_punctuation_or_a_closing_bracket_keeps_its_host() {
        for (before, after) in [
            ("see ", "."),
            ("see ", ","),
            ("(", ")"),
            ("[link](", ")"),
            ("<", ">"),
            ("\"", "\""),
            ("'", "'"),
            ("`", "`"),
            ("**", "**"),
            ("see ", ":"),
            ("see ", "\\n"),
            ("see ", ";"),
            ("wait for ", "!"),
            ("_", "_"),
            ("[", "]"),
            ("{", "}"),
            ("| ", "|"),
        ] {
            let bare = ["https", "://", "github.com"].concat();
            assert_eq!(
                hosts(&format!("{before}{bare}{after}")),
                vec!["github.com"],
                "{before:?} {after:?}"
            );
            let refused = ["https", "://", "intranet.corp.test"].concat();
            assert_eq!(
                hosts(&format!("{before}{refused}{after}")),
                vec!["intranet.corp.test"],
                "{before:?} {after:?}"
            );
        }
    }

    #[test]
    fn p1_the_host_is_read_before_the_port_the_path_the_query_and_the_fragment() {
        for tail in [":8443/x", "/x", "?q=1", "#part", ":8443", ""] {
            let text = ["https", "://", "intranet.corp.test", tail].concat();
            assert_eq!(hosts(&text), vec!["intranet.corp.test"], "{tail:?}");
        }
    }

    #[test]
    fn p1_a_url_with_user_information_is_judged_on_its_real_host() {
        // User information before a dotted host also reads as an e-mail
        // address, which P3 judges; only P1 is looked at here.
        let p1 = |authority: &str| -> Vec<(String, Option<usize>, &'static str)> {
            line_breaks(&https(authority))
                .into_iter()
                .filter(|(_, _, rule)| *rule == "P1")
                .collect()
        };
        assert_eq!(
            p1(&mail("github.com", "intranet.corp.test")),
            one("a.txt", 1, "P1")
        );
        assert_eq!(
            p1(&mail("github.com:secret", "intranet.corp.test")),
            one("a.txt", 1, "P1")
        );
        assert_eq!(p1(&mail("intranet.corp.test", "github.com")), NONE);
        assert_eq!(
            hosts(&https(&["a", "@", "b", "@", "intranet.corp.test"].concat())),
            vec!["intranet.corp.test"]
        );
        assert_eq!(
            hosts(&https(&mail("user", "github.com"))),
            vec!["github.com"]
        );
    }

    #[test]
    fn p1_a_slash_or_a_backslash_ends_the_host_before_an_at_sign() {
        assert_eq!(
            hosts(&["https", "://", "intranet.corp.test/@github.com"].concat()),
            vec!["intranet.corp.test"]
        );
        assert_eq!(
            hosts(&["https", "://", "intranet.corp.test\\@github.com"].concat()),
            vec!["intranet.corp.test"]
        );
    }

    #[test]
    fn p1_an_ip_literal_is_refused_unless_listed() {
        assert_eq!(line_breaks(&https("198.18.0.8")), one("a.txt", 1, "P1"));
        assert_eq!(line_breaks(&https("198.18.0.7:8080")), NONE);
        assert_eq!(line_breaks(&https("[100::8]:8080")), one("a.txt", 1, "P1"));
        assert_eq!(line_breaks(&https("[100::7]:8080")), NONE);
        assert_eq!(hosts(&https("[100::8]")), vec!["[100::8]"]);
    }

    #[test]
    fn p1_an_address_of_a_documentation_range_is_allowed_by_the_rule_itself() {
        let nothing_listed = AllowList::default();
        for host in [
            "192.0.2.0",
            "192.0.2.10",
            "198.51.100.7",
            "203.0.113.255",
            "[2001:db8::1]",
            "[2001:DB8:ffff:1::2]",
        ] {
            assert!(nothing_listed.allows_host(host), "{host}");
            assert_eq!(line_breaks(&https(&format!("{host}:8443"))), NONE, "{host}");
        }
        // Reserved neighbours of the documentation ranges, and spellings
        // that are not a plain address literal.
        for host in [
            "192.0.0.2",
            "198.18.100.7",
            "240.0.113.1",
            "[2001:2::1]",
            "[100::1]",
            "192.0.2.256",
            "192.0.2.010",
            "192.0.2",
            "2001:db8::1",
            "[2001:db8::1",
            "x192.0.2.1",
        ] {
            assert!(!nothing_listed.allows_host(host), "{host}");
        }
        assert_eq!(line_breaks(&https("192.0.0.2")), one("a.txt", 1, "P1"));
        assert_eq!(line_breaks(&https("[2001:2::1]")), one("a.txt", 1, "P1"));
    }

    #[test]
    fn p1_a_host_that_is_not_a_plain_name_is_refused_as_written() {
        assert_eq!(
            line_breaks(&https("{host}.corp.test")),
            one("a.txt", 1, "P1")
        );
        assert_eq!(line_breaks(&https("%67ithub.com")), one("a.txt", 1, "P1"));
        assert_eq!(line_breaks(&https("<gateway>")), one("a.txt", 1, "P1"));
    }

    #[test]
    fn p1_a_scheme_with_nothing_after_it_names_no_host() {
        assert_eq!(line_breaks("split on \"https://\" then read\n"), NONE);
        assert_eq!(line_breaks("the http:// and https:// schemes\n"), NONE);
    }

    #[test]
    fn p1_every_url_of_a_line_is_judged() {
        let text = format!(
            "{} then {}",
            https("github.com"),
            https("intranet.corp.test")
        );
        assert_eq!(line_breaks(&text), one("a.txt", 1, "P1"));
        let glued = format!("x{}", https("intranet.corp.test"));
        assert_eq!(line_breaks(&glued), one("a.txt", 1, "P1"));
    }

    #[test]
    fn p1_every_scheme_is_judged() {
        for scheme in [
            "http",
            "ws",
            "wss",
            "ssh",
            "git",
            "ftp",
            "sftp",
            "git+https",
            "git+ssh",
            "redis",
            "postgres",
            "ldaps",
            "smb",
            "file",
            "s3",
            "grpc",
            "docker",
            "oci",
            "tcp",
            "nfs",
            "rsync",
            "amqps",
            "mongodb+srv",
            "http+unix",
            "jdbc:postgresql",
            "x-custom.v2",
            "equipage",
        ] {
            assert_eq!(
                line_breaks(&url(scheme, "intranet.corp.test:6379")),
                one("a.txt", 1, "P1"),
                "{scheme}"
            );
            assert_eq!(line_breaks(&url(scheme, "github.com")), NONE, "{scheme}");
        }
    }

    #[test]
    fn p1_only_an_empty_authority_names_no_host() {
        for text in [
            "file:///x",
            "open sqlite:///data.db",
            "unix:///var/run/x.sock",
            "redis:///0",
            "the redis:// scheme",
            "file://./x",
            "https://...",
        ] {
            assert_eq!(hosts(text), Vec::<String>::new(), "{text:?}");
        }
        assert_eq!(
            hosts(&cat(&["file", "://", "nas.corp.test/share"])),
            vec!["nas.corp.test"]
        );
    }

    #[test]
    fn p1_a_drive_letter_is_not_a_scheme() {
        for text in ["C://temp/x", "C:\\\\temp\\\\x", "c:/temp", "a://b"] {
            assert_eq!(hosts(text), Vec::<String>::new(), "{text:?}");
        }
        assert_eq!(
            hosts(&cat(&["ab", "://", "b.corp.test"])),
            vec!["b.corp.test"]
        );
    }

    #[test]
    fn p1_two_slashes_or_backslashes_in_any_mix_start_an_authority() {
        // An escaped slash, as JSON writes it, is one slash.
        for separators in ["//", "\\\\", "/\\", "\\/\\/", "\\/\\", "\\\\/"] {
            for scheme in ["redis", "https", "HTTP"] {
                let text = cat(&[scheme, ":", separators, "intranet.corp.test", "/x"]);
                assert_eq!(hosts(&text), vec!["intranet.corp.test"], "{text:?}");
            }
        }
    }

    #[test]
    fn p1_a_web_scheme_is_read_after_any_number_of_slashes() {
        for separators in ["/", "\\", "///", "////", "/\\/", "\\/"] {
            for scheme in ["http", "https", "ws", "wss", "ftp", "HTTPS"] {
                let text = cat(&[scheme, ":", separators, "intranet.corp.test", "/x"]);
                assert_eq!(hosts(&text), vec!["intranet.corp.test"], "{text:?}");
            }
        }
        // Elsewhere one slash is a path, and a third slash closes an empty
        // authority.
        for separators in ["/", "\\", "\\/", "///", "//\\"] {
            for scheme in ["redis", "file", "git+https", "xhttps"] {
                let text = cat(&[scheme, ":", separators, "intranet.corp.test", "/x"]);
                assert_eq!(hosts(&text), Vec::<String>::new(), "{text:?}");
            }
        }
        assert_eq!(
            hosts("PATH=/usr/local/bin:/usr/bin and -v data:/var/lib"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn p1_a_scheme_relative_url_is_judged_after_an_opening() {
        for before in ["", "(", "[x](", "href=", "src=\"", "'", " see ", "\t"] {
            let text = cat(&[before, "//", "intranet.corp.test", "/path)"]);
            assert_eq!(hosts(&text), vec!["intranet.corp.test"], "{text:?}");
            assert_eq!(line_breaks(&text), one("a.txt", 1, "P1"), "{text:?}");
        }
        for before in ["a", "s/", ":", "`", "x.", "-", "]", "/"] {
            let text = cat(&[before, "//", "intranet.corp.test", "/path"]);
            assert_eq!(hosts(&text), Vec::<String>::new(), "{text:?}");
        }
        for text in [
            "// a comment",
            "    /// documentation",
            "//! module",
            "a = b // c",
            "//",
        ] {
            assert_eq!(hosts(text), Vec::<String>::new(), "{text:?}");
        }
        assert_eq!(line_breaks(&cat(&["(", "//", "github.com", "/x)"])), NONE);
    }

    #[test]
    fn p1_two_slashes_in_running_text_are_judged_only_before_an_address() {
        // Each case is what stands before the two slashes and what follows
        // them. Comments written without a space, and a build label.
        for (before, after) in [
            ("    ", "let host = lookup();"),
            ("let n = a ", "floor"),
            ("", "TODO: remove"),
            ("", "go:build linux"),
            ("", "nolint"),
            ("", "eslint-disable-next-line"),
            ("", "@ts-ignore"),
            ("bazel build ", "pkg/sub:target"),
            ("key: value ", "inline"),
            ("", "localhost"),
            ("", "util.rs:fn main"),
            ("", "notes.txt: see below"),
            ("", "1.2 adds the flag"),
            ("x ", "3.14"),
            ("", "[index] of the table"),
            ("", "[::1"),
            ("", ".hidden"),
            ("", "a..b"),
        ] {
            let text = cat(&[before, "/", "/", after]);
            assert_eq!(hosts(&text), Vec::<String>::new(), "{text:?}");
            assert_eq!(line_breaks(&text), NONE, "{text:?}");
        }
        // An address: a dotted name or an address literal, with or without
        // a port made of digits.
        for (before, authority, host) in [
            ("", "intranet.corp.example", "intranet.corp.example"),
            ("see ", "intranet.corp.test", "intranet.corp.test"),
            ("\t", "Intranet.Corp.Test:8443", "intranet.corp.test"),
            ("see ", "intranet.corp.test.", "intranet.corp.test"),
            ("(see ", "intranet.corp.test)", "intranet.corp.test"),
            ("", "intranet.corp.test:8443,", "intranet.corp.test"),
            ("", "build_cache.corp-2.test", "build_cache.corp-2.test"),
            ("mount ", "192.0.2.7", "192.0.2.7"),
            ("", "198.51.100.7:445", "198.51.100.7"),
            ("", "[2001:db8::1]", "[2001:db8::1]"),
            ("open ", "[2001:db8::1]:8080", "[2001:db8::1]"),
        ] {
            let text = cat(&[before, "/", "/", authority, "/x"]);
            assert_eq!(hosts(&text), vec![host], "{text:?}");
            let bare = cat(&[before, "/", "/", authority]);
            assert_eq!(hosts(&bare), vec![host], "{bare:?}");
        }
        let start = cat(&["/", "/", "intranet.corp.test", "/x"]);
        assert_eq!(line_breaks(&start), one("a.txt", 1, "P1"));
        let link = cat(&["[x](", "/", "/", "intranet.corp.test", "/path)"]);
        assert_eq!(line_breaks(&link), one("a.txt", 1, "P1"));
        // After an opening, whatever follows is what a client opens.
        for (before, after, host) in [
            ("src=\"", "cdn/x.js\"", "cdn"),
            ("[x](", "wiki/page)", "wiki"),
            ("url='", "localhost:8080/x'", "localhost"),
            ("href=", "nolint", "nolint"),
        ] {
            let text = cat(&[before, "/", "/", after]);
            assert_eq!(hosts(&text), vec![host], "{text:?}");
        }
    }

    #[test]
    fn p1_an_at_sign_after_a_quotation_mark_makes_the_host_ambiguous() {
        for closer in ["'", "\"", ">", ")", "`", "\">", "')"] {
            let text = https(&cat(&["github.com", closer, "@", "intranet.corp.test"]));
            assert_eq!(
                hosts(&text),
                vec!["github.com|intranet.corp.test"],
                "{text:?}"
            );
            let p1: Vec<_> = line_breaks(&text)
                .into_iter()
                .filter(|(_, _, rule)| *rule == "P1")
                .collect();
            assert_eq!(p1, one("a.txt", 1, "P1"), "{text:?}");
            // Both hosts allowed, the URL still reads two ways.
            let allowed = https(&cat(&["github.com", closer, "@", "docs.rs"]));
            assert_eq!(hosts(&allowed), vec!["github.com|docs.rs"], "{allowed:?}");
        }
        let report = check(&tree(&[(
            "a.txt",
            https(&cat(&["github.com", "'", "@", "intranet.corp.test"])).as_str(),
        )]))
        .expect("allow-list");
        assert_eq!(
            report[0].detail,
            "URL host is ambiguous: `github.com` when the quotation mark ends the URL, `intranet.corp.test` after the last `@`"
        );
        // The same host both ways is one host.
        let same = https(&cat(&["github.com", "\"", "@", "github.com"]));
        assert_eq!(hosts(&same), vec!["github.com"]);
    }

    #[test]
    fn p1_p3_the_allow_list_file_is_exempt_from_hosts_and_mail_only() {
        let listing = format!(
            "{ALLOW}# see {}\nmail:{}\n",
            https("intranet.corp.test"),
            mail("someone", "corp.test")
        );
        let exempt =
            Tree::new(vec![Entry::file(ALLOW_LIST_PATH, listing.clone())]).expect("one path");
        assert_eq!(found(&exempt), NONE);
        let elsewhere = Tree::new(vec![
            Entry::file(ALLOW_LIST_PATH, ALLOW),
            Entry::file("docs/public-hosts.txt", listing),
        ])
        .expect("distinct paths");
        assert_eq!(found(&elsewhere).len(), 2);
        let with_home = format!("{ALLOW}# {}\n", home("home", "alice"));
        let not_exempt =
            Tree::new(vec![Entry::file(ALLOW_LIST_PATH, with_home)]).expect("one path");
        assert_eq!(found(&not_exempt), one(ALLOW_LIST_PATH, 10, "P2"));
    }

    #[test]
    fn p2_a_path_under_a_linux_home_is_reported() {
        let text = format!("x\ncd {}/project\n", home("home", "alice"));
        assert_eq!(line_breaks(&text), one("a.txt", 2, "P2"));
    }

    #[test]
    fn p2_a_path_under_a_macos_home_is_reported() {
        let text = format!("open {}/Library\n", home("Users", "alice"));
        assert_eq!(line_breaks(&text), one("a.txt", 1, "P2"));
    }

    #[test]
    fn p2_a_home_directory_without_anything_under_it_is_reported() {
        for (before, after) in [
            ("HOME=", ""),
            ("\"", "\""),
            ("(", ")"),
            ("file://", "/"),
            ("", ":/usr/bin"),
        ] {
            let text = format!("{before}{}{after}", home("home", "al-ice.b_2"));
            assert_eq!(
                home_paths(&text),
                vec![home("home", "al-ice.b_2")],
                "{before:?} {after:?}"
            );
        }
    }

    #[test]
    fn p2_a_placeholder_or_a_relative_path_names_nobody() {
        for text in [
            "/home/",
            "/home/<name>/",
            "/home/$USER/x",
            "/home/{user}/x",
            "/home/*/x",
            "/home/../etc",
            "/Users/ are roots",
            "$HOME/home/alice/x",
            "~/home/alice/x",
            "${ROOT}/home/alice/x",
            "site.example/home/alice/",
            "/mnt/home/alice/",
            "/homes/alice/",
            "/users/alice/",
        ] {
            assert_eq!(home_paths(text), Vec::<String>::new(), "{text:?}");
        }
    }

    #[test]
    fn p2_every_home_path_of_a_line_is_reported() {
        let text = format!("{} {}", home("home", "alice"), home("Users", "bob"));
        assert_eq!(
            home_paths(&text),
            vec![home("home", "alice"), home("Users", "bob")]
        );
    }

    #[test]
    fn p2_a_home_path_is_reported_in_each_of_its_spellings() {
        let alice = home("home", "alice");
        // Each case: the pieces of the line, then the pieces of the report.
        for (pieces, expected) in [
            (
                vec!["cd ", "/var", "/home/", "alice", "/project"],
                vec!["/var", "/home/", "alice"],
            ),
            (
                vec!["/export", "/home/", "alice"],
                vec!["/export", "/home/", "alice"],
            ),
            (
                vec!["/mnt/c", "/Users/", "alice", "/Documents"],
                vec!["/mnt/c", "/Users/", "alice"],
            ),
            (
                vec!["/mnt/data-2", "/Users/", "alice"],
                vec!["/mnt/data-2", "/Users/", "alice"],
            ),
            (
                vec!["C:", "/Users/", "alice", "/Documents"],
                vec!["/Users/", "alice"],
            ),
            (
                vec!["C:", "\\Users\\", "alice", "\\Documents"],
                vec!["\\Users\\", "alice"],
            ),
            (
                vec!["\"C:", "\\\\Users\\\\", "alice", "\\\\Documents\""],
                vec!["\\Users\\", "alice"],
            ),
            (vec!["c:", "\\users\\", "alice"], vec!["\\users\\", "alice"]),
            (
                vec!["cd ", "\\Users\\", "alice"],
                vec!["\\Users\\", "alice"],
            ),
            (
                vec!["cd ", "/home//", "alice", "/project"],
                vec!["/home/", "alice"],
            ),
            (
                vec!["x=", "///", "home", "//", "alice"],
                vec!["/home/", "alice"],
            ),
            (vec!["cat ", "/roo", "t/.ssh/config"], vec!["/roo", "t"]),
            (vec!["cat ", "/roo", "t//x"], vec!["/roo", "t"]),
            (vec!["cd ", "~", "alice", "/project"], vec!["~", "alice"]),
            (vec!["(", "~", "_svc-1", "/x)"], vec!["~", "_svc-1"]),
            (
                vec!["PATH=/usr/bin:", "/home/", "alice", "/bin"],
                vec!["/home/", "alice"],
            ),
            // A slash as JSON writes it, `\/`, is a slash.
            (vec!["\\/home\\/", "alice"], vec!["/home/", "alice"]),
            (
                vec!["\"dir\": \"", "\\/home\\/", "alice", "\\/project\""],
                vec!["/home/", "alice"],
            ),
            (
                vec!["\\/Users\\/", "alice", "\\/Library"],
                vec!["/Users/", "alice"],
            ),
            (vec!["C:", "\\/Users\\/", "alice"], vec!["/Users/", "alice"]),
            (
                vec!["\\/var", "\\/home\\/", "alice"],
                vec!["/var", "/home/", "alice"],
            ),
            (
                vec!["\\/export", "\\/home\\/", "alice"],
                vec!["/export", "/home/", "alice"],
            ),
            (
                vec!["\\/mnt\\/c", "\\/Users\\/", "alice"],
                vec!["/mnt/c", "/Users/", "alice"],
            ),
            (vec!["cat ", "\\/roo", "t\\/.ssh"], vec!["/roo", "t"]),
            (vec!["cd ", "~", "alice", "\\/project"], vec!["~", "alice"]),
        ] {
            let text = cat(&pieces);
            assert_eq!(home_paths(&text), vec![cat(&expected)], "{text:?}");
            assert_eq!(line_breaks(&text), one("a.txt", 1, "P2"), "{text:?}");
        }
        let flags = cat(&["cc -I", &alice, "/include -L", &alice, "/lib"]);
        assert_eq!(home_paths(&flags), vec![alice.clone(), alice.clone()]);
        let linker = cat(&[
            "-Wl,-rpath,",
            &alice,
            "/lib -o",
            &alice,
            "/out --sysroot",
            &alice,
        ]);
        assert_eq!(home_paths(&linker), vec![alice.clone(); 3]);
    }

    #[test]
    fn p2_a_path_that_only_resembles_a_home_path_is_not_reported() {
        let alice = home("home", "alice");
        for pieces in [
            vec!["x-I", &alice],
            vec!["lib-o", &alice],
            vec!["/srv-I", &alice],
            vec!["/data", &alice],
            vec!["..", &alice],
            vec!["$HOME", &alice],
            vec!["~", &alice],
            vec!["host.example", &alice],
            vec!["/mnt", "/Users/", "alice"],
            vec!["/mnt/c", "/users/", "alice"],
            vec!["/mnt/c/d", "/Users/", "alice"],
            vec!["/var/lib", "/home/", "alice"],
            vec!["/Var", "/home/", "alice"],
            vec!["C:", "\\Data", "\\Users\\", "alice"],
            vec!["C:", "\\home\\", "alice"],
            vec!["/roo", "t"],
            vec!["WORKDIR ", "/roo", "t "],
            vec!["/roo", "t/"],
            vec!["/roo", "tfs/etc"],
            vec!["/roo", "t.old/x"],
            vec!["/usr", "/roo", "t/x"],
            vec!["cd ", "~", "/project"],
            vec!["cd ", "~", "alice"],
            vec!["about ", "~", "mid-2027 and ", "~", "half"],
            vec!["HEAD", "~", "alice", "/x"],
            vec!["~", "~", "alice", "/x"],
            vec!["~", "1alice", "/x"],
        ] {
            let text = cat(&pieces);
            assert_eq!(home_paths(&text), Vec::<String>::new(), "{text:?}");
        }
    }

    #[test]
    fn p3_an_address_whose_domain_is_not_listed_is_reported() {
        let text = format!("x\ny\nask {}.\n", mail("alice", "corp.test"));
        assert_eq!(line_breaks(&text), one("a.txt", 3, "P3"));
    }

    #[test]
    fn p3_an_exact_address_does_not_allow_its_whole_domain() {
        assert_eq!(line_breaks(&mail("noreply", "anthropic.com")), NONE);
        assert_eq!(line_breaks(&mail("NoReply", "Anthropic.COM")), NONE);
        assert_eq!(
            line_breaks(&mail("alice", "anthropic.com")),
            one("a.txt", 1, "P3")
        );
        assert_eq!(
            line_breaks(&mail("xnoreply", "anthropic.com")),
            one("a.txt", 1, "P3")
        );
        assert_eq!(
            line_breaks(&mail("noreply", "anthropic.com.evil.test")),
            one("a.txt", 1, "P3")
        );
    }

    #[test]
    fn p3_a_domain_entry_allows_that_domain_exactly() {
        assert_eq!(
            line_breaks(&mail("12345+alice", "users.noreply.github.com")),
            NONE
        );
        assert_eq!(
            line_breaks(&mail("alice", "noreply.github.com")),
            one("a.txt", 1, "P3")
        );
        assert_eq!(
            line_breaks(&mail("alice", "evil-users.noreply.github.com")),
            one("a.txt", 1, "P3")
        );
        assert_eq!(line_breaks(&mail("alice", "team.example")), NONE);
    }

    #[test]
    fn p3_a_host_entry_allows_no_mailbox() {
        assert_eq!(
            line_breaks(&mail("alice", "github.com")),
            one("a.txt", 1, "P3")
        );
        assert_eq!(
            line_breaks(&mail("alice", "docs.rs")),
            one("a.txt", 1, "P3")
        );
    }

    #[test]
    fn p3_an_address_is_read_out_of_its_surroundings() {
        for (before, after) in [
            ("<", ">"),
            ("(", ")"),
            ("mailto:", ""),
            ("by ", "."),
            ("by ", ","),
            ("\"", "\""),
        ] {
            let text = format!("{before}{}{after}", mail("alice.b+tag", "mail.corp.test"));
            assert_eq!(
                mail_addresses(&text),
                vec![mail("alice.b+tag", "mail.corp.test")],
                "{before:?} {after:?}"
            );
        }
    }

    #[test]
    fn p3_an_encoded_at_sign_is_read_as_an_at_sign() {
        for encoded in ["%40", "&#64;", "&#064;", "&#x40;", "&#X0040;", "&commat;"] {
            let text = cat(&["mailto:alice", encoded, "corp.test"]);
            assert_eq!(
                mail_addresses(&text),
                vec![mail("alice", "corp.test")],
                "{text:?}"
            );
            assert_eq!(line_breaks(&text), one("a.txt", 1, "P3"), "{text:?}");
        }
        for text in [
            "100%40 done",
            "a &amp; b.example",
            "x&#65;corp.test",
            "50% & more;",
        ] {
            assert_eq!(mail_addresses(text), Vec::<String>::new(), "{text:?}");
        }
    }

    #[test]
    fn p3_a_punycode_top_level_domain_is_a_domain() {
        for top_level in ["xn--p1ai", "XN--P1AI", "xn--80asehdb"] {
            let text = mail("alice", &cat(&["corp.", top_level]));
            assert_eq!(mail_addresses(&text), vec![text.to_lowercase()], "{text:?}");
            assert_eq!(line_breaks(&text), one("a.txt", 1, "P3"), "{text:?}");
        }
        for text in ["tool@1.2.x1--ab", "tool@1.2.3-xn--p1ai"] {
            assert_eq!(mail_addresses(text), Vec::<String>::new(), "{text:?}");
        }
    }

    #[test]
    fn p3_a_quoted_local_part_is_read() {
        let quoted = cat(&["write to \"alice\"", "@", "corp.test now"]);
        assert_eq!(mail_addresses(&quoted), vec![mail("alice", "corp.test")]);
        assert_eq!(line_breaks(&quoted), one("a.txt", 1, "P3"));
        let tagged = cat(&["\"a.b+tag\"", "@", "corp.test"]);
        assert_eq!(mail_addresses(&tagged), vec![mail("a.b+tag", "corp.test")]);
        // A quotation mark that opens the next string is not a local part.
        for text in [
            "\"@AGENTS.md\"",
            "(\"x\", \"@AGENTS.md\")",
            "\"x\" \"@AGENTS.md\"",
            "\"a b\"@AGENTS.md",
            "\"\"@AGENTS.md",
            "\"--\"@AGENTS.md",
        ] {
            assert_eq!(mail_addresses(text), Vec::<String>::new(), "{text:?}");
        }
    }

    #[test]
    fn p3_a_letter_after_a_backslash_belongs_to_the_name_unless_it_is_an_escape() {
        let one_letter = cat(&["x\\a", "@", "corp.test"]);
        assert_eq!(mail_addresses(&one_letter), vec![mail("a", "corp.test")]);
        let kept = cat(&["x\\alice", "@", "corp.test"]);
        assert_eq!(mail_addresses(&kept), vec![mail("alice", "corp.test")]);
        for escape in ["n", "r", "t"] {
            let text = cat(&["first\\", escape, "alice", "@", "corp.test"]);
            assert_eq!(
                mail_addresses(&text),
                vec![mail("alice", "corp.test")],
                "{text:?}"
            );
            let import = cat(&["# Claude\\", escape, "@AGENTS.md"]);
            assert_eq!(mail_addresses(&import), Vec::<String>::new(), "{import:?}");
        }
    }

    #[test]
    fn p2_p3_the_letter_of_an_escape_sequence_is_not_part_of_a_name() {
        // As written in source code: a backslash, a letter, then the value.
        let address = format!("first\\n{}", mail("alice", "corp.test"));
        assert_eq!(mail_addresses(&address), vec![mail("alice", "corp.test")]);
        assert_eq!(
            mail_addresses("# Claude\\n@AGENTS.md\\n"),
            Vec::<String>::new()
        );
        let path = format!("first\\n{}/x", home("home", "alice"));
        assert_eq!(home_paths(&path), vec![home("home", "alice")]);
        let tabbed = format!("cd\\t{}", home("Users", "bob"));
        assert_eq!(home_paths(&tabbed), vec![home("Users", "bob")]);
    }

    #[test]
    fn p3_an_at_sign_that_is_not_an_address_is_ignored() {
        for text in [
            "@AGENTS.md",
            "mail:@users.noreply.github.com",
            "go-task@3.53.1",
            "actions/checkout@v4",
            "pkg@1.0.0-beta",
            "user@localhost",
            "n @ 1..=5",
            "a@b.c",
        ] {
            assert_eq!(mail_addresses(text), Vec::<String>::new(), "{text:?}");
        }
    }

    fn utf16(text: &str, big_endian: bool, mark: bool) -> Vec<u8> {
        let mark = mark.then_some(0xfeff_u16);
        mark.into_iter()
            .chain(text.encode_utf16())
            .flat_map(|unit| {
                if big_endian {
                    unit.to_be_bytes()
                } else {
                    unit.to_le_bytes()
                }
            })
            .collect()
    }

    /// (line, rule) of each violation in one file of raw bytes.
    fn bytes_break(bytes: Vec<u8>) -> Vec<(Option<usize>, &'static str)> {
        let tree = Tree::new(vec![
            Entry::file(ALLOW_LIST_PATH, ALLOW),
            Entry::file("notes.bin", bytes),
        ])
        .expect("distinct paths");
        check(&tree)
            .expect("the tree carries its allow-list")
            .into_iter()
            .map(|violation| (violation.line, violation.rule))
            .collect()
    }

    fn three_rules_text() -> String {
        format!(
            "clean line\nsee {} and {}\nin {}/x\n",
            https("intranet.corp.test"),
            mail("alice", "corp.test"),
            home("home", "alice")
        )
    }

    const THREE_RULES: [(Option<usize>, &str); 3] =
        [(Some(2), "P1"), (Some(2), "P3"), (Some(3), "P2")];

    #[test]
    fn a_file_holding_a_nul_byte_is_scanned_like_any_other() {
        let mut bytes = three_rules_text().into_bytes();
        bytes.push(0);
        assert_eq!(bytes_break(bytes), THREE_RULES);
        let mut leading = vec![0x89, b'P', b'N', b'G', 0, 0];
        leading.extend(https("intranet.corp.test").into_bytes());
        leading.push(0);
        leading.extend(mail("alice", "corp.test").into_bytes());
        assert_eq!(bytes_break(leading), vec![(Some(3), "P1"), (Some(4), "P3")]);
    }

    #[test]
    fn a_utf16_file_is_decoded_before_the_three_rules() {
        for big_endian in [false, true] {
            for mark in [false, true] {
                assert_eq!(
                    bytes_break(utf16(&three_rules_text(), big_endian, mark)),
                    THREE_RULES,
                    "big endian: {big_endian}, byte-order mark: {mark}"
                );
            }
        }
        assert_eq!(bytes_break(utf16("clean\ntext\n", false, true)), Vec::new());
    }

    #[test]
    fn bytes_that_are_not_utf8_do_not_hide_the_rest_of_the_file() {
        // The first two bytes read as a byte-order mark; the file is not
        // UTF-16 for all that, and its plain reading is still judged.
        let mut bytes = vec![0xff, 0xfe, b'\n'];
        bytes.extend(https("intranet.corp.test").into_bytes());
        bytes.extend([b' ', 0xc3, b'\n']);
        bytes.extend(mail("alice", "corp.test").into_bytes());
        assert_eq!(bytes_break(bytes), vec![(Some(2), "P1"), (Some(3), "P3")]);
    }

    #[test]
    fn a_finding_repeated_on_a_line_is_reported_once() {
        let url = https("intranet.corp.test");
        let address = mail("alice", "corp.test");
        let path = home("home", "alice");
        let text = format!(
            "{url} {address} {path}/a\n{url} {address} {path}/b {url} {address} {path}/c\n"
        );
        assert_eq!(
            line_breaks(&text),
            vec![
                ("a.txt".to_string(), Some(1), "P1"),
                ("a.txt".to_string(), Some(1), "P2"),
                ("a.txt".to_string(), Some(1), "P3"),
                ("a.txt".to_string(), Some(2), "P1"),
                ("a.txt".to_string(), Some(2), "P2"),
                ("a.txt".to_string(), Some(2), "P3"),
            ]
        );
    }

    #[test]
    fn crlf_and_a_missing_final_newline_keep_hosts_and_line_numbers() {
        let text = format!(
            "one\r\n{}\r\n{}",
            https("github.com"),
            https("intranet.corp.test")
        );
        assert_eq!(line_breaks(&text), one("a.txt", 3, "P1"));
        let report = check(&tree(&[("a.txt", text.as_str())])).expect("allow-list");
        let detail = &report[0].detail;
        assert_eq!(
            detail,
            "URL host `intranet.corp.test` is not in xtask/public-hosts.txt"
        );
    }

    #[test]
    fn the_target_of_a_symbolic_link_is_scanned() {
        let tree = Tree::new(vec![
            Entry::file(ALLOW_LIST_PATH, ALLOW),
            Entry::symlink("link", home("home", "alice")),
        ])
        .expect("distinct paths");
        assert_eq!(found(&tree), vec![("link".to_string(), Some(1), "P2")]);
    }

    #[test]
    fn a_tree_without_its_allow_list_is_an_error_not_a_pass() {
        let tree = Tree::new(vec![Entry::file("a.txt", "x")]).expect("one path");
        assert_eq!(
            check(&tree),
            Err("xtask/public-hosts.txt is not among the listed files: the public guard needs its allow-list".to_string())
        );
    }

    #[test]
    fn an_allow_list_that_is_a_symbolic_link_is_an_error() {
        let linked =
            Tree::new(vec![Entry::symlink(ALLOW_LIST_PATH, "elsewhere")]).expect("one path");
        assert_eq!(
            check(&linked),
            Err(
                "xtask/public-hosts.txt is a symbolic link: the allow-list is a regular file"
                    .to_string()
            )
        );
    }

    #[test]
    fn a_malformed_allow_list_entry_is_an_error_naming_its_line() {
        for (entry, line) in [
            ("ok.example\nhttps://github.com\n", 2),
            ("*\n", 1),
            ("*.\n", 1),
            ("foo.*\n", 1),
            ("a b\n", 1),
            ("mail:nobody\n", 1),
            ("mail:a@*.example\n", 1),
            ("mail:@\n", 1),
            (".example\n", 1),
        ] {
            let error = AllowList::parse(entry).expect_err(entry);
            assert!(
                error.starts_with(&format!("line {line}: ")),
                "{entry:?}: {error}"
            );
        }
    }

    #[test]
    fn a_wildcard_over_a_whole_top_level_domain_is_refused_by_line() {
        for (entry, line) in [
            ("github.com\n*.com\n", 2),
            ("*.fr\n", 1),
            ("# c\n\n*.Internal\n", 3),
            ("mail:@*.com\n", 1),
            ("*.test\nmail:@*.org\n", 2),
            ("*.examples\n", 1),
        ] {
            let error = AllowList::parse(entry).err().unwrap_or_default();
            assert!(
                error.starts_with(&format!("line {line}: "))
                    && error.contains("covers a whole top-level domain"),
                "{entry:?}: {error:?}"
            );
        }
        let parsed = AllowList::parse(
            "*.example\n*.test\n*.invalid\n*.localhost\n*.TEST\n*.co.example\n*.github.io\nmail:@*.test\nmail:@*.invalid\ncom\n",
        );
        assert_eq!(parsed.as_ref().err(), None);
        let reserved = parsed.expect("reserved names and two-label suffixes");
        assert!(reserved.allows_host("api.corp.test"));
        assert!(reserved.allows_host("gw.invalid"));
        assert!(reserved.allows_host("app.localhost"));
        assert!(reserved.allows_host("com"));
        assert!(!reserved.allows_host("anything.com"));
        assert!(reserved.allows_mail(&mail("agent", "org-a.test")));
    }

    /// The allow-list this repository ships.
    const SHIPPED: &str = include_str!("../public-hosts.txt");

    fn shipped() -> AllowList {
        AllowList::parse(SHIPPED).expect("the shipped allow-list parses")
    }

    #[test]
    fn the_shipped_allow_list_accepts_every_reserved_fixture_name() {
        let list = shipped();
        for host in [
            "example.com",
            "example.org",
            "example.net",
            "sub.example.com",
            "gateway.example.org",
            "www.example.net",
            "a.b.example.org",
            "gateway.example",
            "matrix.org-a.example",
            "api.example.test",
            "intranet.corp.test",
            "gw.invalid",
            "a.b.invalid",
            "192.0.2.10",
            "198.51.100.20",
            "203.0.113.30",
            "[2001:db8::1]",
        ] {
            assert!(list.allows_host(host), "{host}");
            let entry = Entry::file("a.md", https(host));
            assert_eq!(scan(&entry, &list), Vec::new(), "{host}");
        }
        for domain in [
            "example.com",
            "example.org",
            "example.net",
            "mail.example.org",
            "sub.example.com",
            "team.example.net",
            "org-a.example",
            "org-a.test",
            "corp.invalid",
        ] {
            let address = mail("agent", domain);
            assert!(list.allows_mail(&address), "{address}");
            let entry = Entry::file("a.md", format!("write to {address}."));
            assert_eq!(scan(&entry, &list), Vec::new(), "{address}");
        }
    }

    #[test]
    fn the_shipped_allow_list_accepts_the_hosts_its_tree_cites() {
        let list = shipped();
        for host in [
            "github.com",
            "media.defense.gov",
            "www.nsa.gov",
            "words.filippo.io",
            "cirg.org",
            "cheatsheetseries.owasp.org",
            "blog.google",
            "groups.google.com",
            "letsencrypt.org",
            "go.dev",
            "proxy.golang.org",
            "www.openssh.org",
            "cryptography.io",
            "learn.microsoft.com",
            "blog.nginx.org",
            "docs.aws.amazon.com",
            "docs.cloud.google.com",
        ] {
            assert!(list.allows_host(host), "{host}");
        }
        assert!(list.allows_mail("sntrup761x25519-sha512@openssh.com"));
        assert!(list.allows_mail("noreply@anthropic.com"));
    }

    #[test]
    fn the_shipped_allow_list_stays_narrow() {
        let list = shipped();
        for host in [
            "test",
            "invalid",
            "example",
            "localhost",
            "app.localhost",
            "api.github.com",
            "google.com",
            "docs.google.com",
            "amazon.com",
            "evil-example.org",
            "example.org.evil.io",
            "198.18.0.1",
        ] {
            assert!(!list.allows_host(host), "{host}");
        }
        for (local, domain) in [
            ("someone", "openssh.com"),
            ("alice", "anthropic.com"),
            ("alice", "github.com"),
            ("alice", "localhost.localdomain"),
        ] {
            assert!(!list.allows_mail(&mail(local, domain)), "{local} {domain}");
        }
    }

    #[test]
    fn the_allow_list_itself_compares_without_regard_to_case() {
        let parsed = AllowList::parse(
            "GitHub.COM\n*.Example\nmail:NoReply@Anthropic.com\nmail:@Users.NoReply.GitHub.com\n",
        );
        assert_eq!(parsed.as_ref().err(), None);
        let list = parsed.expect("four entries");
        assert!(list.allows_host("github.com"));
        assert!(list.allows_host("GITHUB.com"));
        assert!(list.allows_host("Gateway.EXAMPLE"));
        assert!(list.allows_mail("noreply@anthropic.com"));
        assert!(list.allows_mail("NOREPLY@ANTHROPIC.COM"));
        assert!(list.allows_mail("Someone@users.noreply.GITHUB.com"));
        assert!(!list.allows_mail(&mail("someone", "anthropic.com")));
        assert!(!list.allows_mail("not an address"));
    }

    #[test]
    fn hosts_and_addresses_are_reported_in_lower_case() {
        assert_eq!(
            hosts(&https("Intranet.Corp.TEST")),
            vec!["intranet.corp.test"]
        );
        assert_eq!(
            mail_addresses(&mail("Alice", "Corp.TEST")),
            vec![mail("alice", "corp.test")]
        );
    }

    #[test]
    fn allow_list_comments_and_blank_lines_are_not_entries() {
        let list = AllowList::parse("# only comments\n\n   \n  # indented\n").expect("no entry");
        assert_eq!(list, AllowList::default());
        assert!(!list.allows_host(""));
        assert!(!list.allows_host("github.com"));
    }
}
