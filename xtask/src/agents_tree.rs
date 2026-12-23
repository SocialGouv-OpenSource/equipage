//! The `agents-tree` guard: the rules an agent loads stay small and every
//! page stays reachable from the index of its directory.
//!
//! - **A1** byte budgets, and nothing but markdown under `docs/agents`.
//! - **A2** `CLAUDE.md` imports `AGENTS.md` with a bare `@AGENTS.md` line.
//! - **A3** every page is linked from the `README.md` of its own directory,
//!   every sub-directory index from `docs/agents/README.md`.
//! - **A4** no symbolic link in the tree.
//! - **A5** the three roots exist.
//! - **A6** `AGENTS.md` and `CLAUDE.md` hold no `@path` import besides that
//!   one line: an import loads a whole file past the byte budgets.

use std::collections::{BTreeSet, HashMap};

use crate::markdown::{self, Target};
use crate::tree::{Entry, Tree, Violation};

pub const AGENTS: &str = "AGENTS.md";
pub const CLAUDE: &str = "CLAUDE.md";
pub const PAGES_DIR: &str = "docs/agents";
pub const INDEX: &str = "docs/agents/README.md";
pub const IMPORT_LINE: &str = "@AGENTS.md";

pub const BUDGET_AGENTS: usize = 6400;
pub const BUDGET_CLAUDE: usize = 1536;
pub const BUDGET_INDEX: usize = 2560;
pub const BUDGET_PAGE: usize = 12288;

pub const RULE_BUDGET: &str = "A1";
pub const RULE_IMPORT: &str = "A2";
pub const RULE_INDEXED: &str = "A3";
pub const RULE_SYMLINK: &str = "A4";
pub const RULE_REQUIRED: &str = "A5";
pub const RULE_EXTRA_IMPORT: &str = "A6";

pub fn check(tree: &Tree) -> Vec<Violation> {
    let mut violations = Vec::new();
    check_required(tree, &mut violations);
    check_symlinks(tree, &mut violations);
    check_budgets(tree, &mut violations);
    check_import(tree, &mut violations);
    check_extra_imports(tree, &mut violations);
    check_indexed(tree, &mut violations);
    violations.sort();
    violations
}

fn under_pages_dir(path: &str) -> bool {
    path.strip_prefix(PAGES_DIR)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// The files this guard governs: the two roots and all of `docs/agents`.
fn governed(tree: &Tree) -> impl Iterator<Item = &Entry> {
    tree.entries().iter().filter(|entry| {
        entry.path == AGENTS || entry.path == CLAUDE || under_pages_dir(&entry.path)
    })
}

fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

fn is_index(path: &str) -> bool {
    file_name(path) == "README.md"
}

/// A5: a harness loads `AGENTS.md` or `CLAUDE.md`, and reads the tree from
/// its index.
fn check_required(tree: &Tree, violations: &mut Vec<Violation>) {
    for path in [AGENTS, CLAUDE, INDEX] {
        if tree.get(path).is_none() {
            violations.push(Violation::new(
                path,
                None,
                RULE_REQUIRED,
                "required file is missing".to_string(),
            ));
        }
    }
}

/// A4: a link would make a page escape its budget and its index.
fn check_symlinks(tree: &Tree, violations: &mut Vec<Violation>) {
    for entry in governed(tree).filter(|entry| entry.is_symlink) {
        violations.push(Violation::new(
            &entry.path,
            None,
            RULE_SYMLINK,
            "symbolic link in the agent-rules tree".to_string(),
        ));
    }
}

/// The byte budget of a governed file, `None` for a file that is not a
/// markdown page.
fn budget(path: &str) -> Option<usize> {
    if path == AGENTS {
        Some(BUDGET_AGENTS)
    } else if path == CLAUDE {
        Some(BUDGET_CLAUDE)
    } else if is_index(path) {
        Some(BUDGET_INDEX)
    } else if path.ends_with(".md") {
        Some(BUDGET_PAGE)
    } else {
        None
    }
}

/// A1: what is always loaded is the tightest; an index is a table of
/// contents; a page is read on demand. The content of a symbolic link is
/// not a page: A4 reports it.
fn check_budgets(tree: &Tree, violations: &mut Vec<Violation>) {
    for entry in governed(tree).filter(|entry| !entry.is_symlink) {
        match budget(&entry.path) {
            Some(limit) if entry.bytes.len() > limit => violations.push(Violation::new(
                &entry.path,
                None,
                RULE_BUDGET,
                format!("{} bytes, over the budget of {limit}", entry.bytes.len()),
            )),
            Some(_) => {}
            None => violations.push(Violation::new(
                &entry.path,
                None,
                RULE_BUDGET,
                format!("not a markdown page: {PAGES_DIR} holds `.md` files only"),
            )),
        }
    }
}

/// A2: the import is a whole line, outside code, comments, raw HTML and
/// reference definitions, where a harness expands it. It is required, so
/// every reading of the page shows it as prose.
fn check_import(tree: &Tree, violations: &mut Vec<Violation>) {
    let Some(entry) = tree.get(CLAUDE).filter(|entry| !entry.is_symlink) else {
        return;
    };
    let prose = markdown::prose(&entry.text()).every;
    if !prose.lines().any(|line| line == IMPORT_LINE) {
        violations.push(Violation::new(
            CLAUDE,
            None,
            RULE_IMPORT,
            format!(
                "no line that is exactly `{IMPORT_LINE}` outside code blocks, comments, raw HTML and reference definitions"
            ),
        ));
    }
}

/// Every `@path` of a line of prose: an `@` that does not continue a word,
/// as it does in an e-mail address, followed by the start of a path.
fn imports(line: &str) -> Vec<&str> {
    line.match_indices('@')
        .filter(|(at, _)| {
            let glued = line[..*at]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
            let path = line[at + 1..].starts_with(|c: char| {
                c.is_alphanumeric() || matches!(c, '.' | '/' | '~' | '_' | '-')
            });
            !glued && path
        })
        .map(|(at, _)| {
            let end = line[at..]
                .find(char::is_whitespace)
                .map_or(line.len(), |offset| at + offset);
            &line[at..end]
        })
        .collect()
}

/// A6: a harness expands `@path` wherever it stands outside code, and loads
/// the whole file with the file that names it. Both roots are always
/// loaded, so the only import accepted is the one A2 requires. An import is
/// forbidden, so it is looked for in what any reading of the page shows as
/// prose.
fn check_extra_imports(tree: &Tree, violations: &mut Vec<Violation>) {
    for path in [AGENTS, CLAUDE] {
        let Some(entry) = tree.get(path).filter(|entry| !entry.is_symlink) else {
            continue;
        };
        let prose = markdown::prose(&entry.text()).any;
        let mut import_line_seen = path != CLAUDE;
        for (index, line) in prose.lines().enumerate() {
            if line == IMPORT_LINE && !import_line_seen {
                import_line_seen = true;
                continue;
            }
            for import in imports(line) {
                violations.push(Violation::new(
                    path,
                    Some(index + 1),
                    RULE_EXTRA_IMPORT,
                    format!(
                        "import `{import}` loads a whole file past the byte budgets: the one `{IMPORT_LINE}` line of {CLAUDE} is the only import"
                    ),
                ));
            }
        }
    }
}

/// The index a page must be linked from: the `README.md` of its directory,
/// or the root index for the `README.md` of a sub-directory. `None` for the
/// root index itself.
fn index_of(path: &str) -> Option<String> {
    if path == INDEX {
        None
    } else if is_index(path) {
        Some(INDEX.to_string())
    } else {
        let dir = path.rsplit_once('/').map_or("", |(dir, _)| dir);
        Some(format!("{dir}/README.md"))
    }
}

/// The files an index gives a reader a way to: relative links a reader
/// sees and can follow (see [`markdown::Link::navigable`]).
fn linked_from(index: &Entry) -> BTreeSet<String> {
    markdown::links(&index.text())
        .into_iter()
        .filter(|link| link.navigable && !link.dest.trim_start().starts_with('/'))
        .filter_map(|link| match markdown::resolve(&index.path, &link.dest) {
            Target::Path {
                path,
                directory: false,
                ..
            } => Some(path),
            _ => None,
        })
        .collect()
}

/// A3: a page nobody links from its own index is a page no agent finds.
fn check_indexed(tree: &Tree, violations: &mut Vec<Violation>) {
    let mut links: HashMap<String, BTreeSet<String>> = HashMap::new();
    let pages = tree
        .entries()
        .iter()
        .filter(|entry| under_pages_dir(&entry.path) && entry.path.ends_with(".md"));
    for page in pages {
        let Some(index_path) = index_of(&page.path) else {
            continue;
        };
        let Some(index) = tree.get(&index_path) else {
            violations.push(Violation::new(
                &page.path,
                None,
                RULE_INDEXED,
                format!("its index {index_path} does not exist"),
            ));
            continue;
        };
        // The content of a symbolic link is not an index: A4 reports it.
        if index.is_symlink {
            continue;
        }
        let linked = links
            .entry(index_path.clone())
            .or_insert_with(|| linked_from(index));
        if !linked.contains(&page.path) {
            violations.push(Violation::new(
                &page.path,
                None,
                RULE_INDEXED,
                format!("not linked from {index_path}"),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT_INDEX: &str = "# Agent rules\n\n- [Workflow](workflow/README.md): read before a change.\n- [Glossary](glossary.md): read when a word is unclear.\n";
    const WORKFLOW_INDEX: &str =
        "# Workflow\n\n- [Review](review.md): read before asking for a review.\n";

    /// A miniature tree that satisfies every rule.
    fn clean() -> Vec<Entry> {
        vec![
            Entry::file(AGENTS, "# Agents\n\nRead docs/agents.\n"),
            Entry::file(CLAUDE, "@AGENTS.md\n"),
            Entry::file(INDEX, ROOT_INDEX),
            Entry::file("docs/agents/glossary.md", "# Glossary\n"),
            Entry::file("docs/agents/workflow/README.md", WORKFLOW_INDEX),
            Entry::file("docs/agents/workflow/review.md", "# Review\n"),
            Entry::file("docs/other/unrelated.txt", "not governed\n"),
        ]
    }

    /// The clean tree with one entry replaced, added (`Some`) or removed
    /// (`None`).
    fn with(path: &str, replacement: Option<Entry>) -> Tree {
        let mut entries: Vec<Entry> = clean()
            .into_iter()
            .filter(|entry| entry.path != path)
            .collect();
        entries.extend(replacement);
        Tree::new(entries).expect("distinct paths")
    }

    fn with_file(path: &str, content: impl Into<Vec<u8>>) -> Tree {
        with(path, Some(Entry::file(path, content)))
    }

    fn found(tree: &Tree) -> Vec<(String, &'static str)> {
        check(tree)
            .into_iter()
            .map(|violation| (violation.path, violation.rule))
            .collect()
    }

    fn one(path: &str, rule: &'static str) -> Vec<(String, &'static str)> {
        vec![(path.to_string(), rule)]
    }

    /// Markdown of exactly `len` bytes.
    fn sized(prefix: &str, len: usize) -> String {
        let mut text = prefix.to_string();
        text.push_str(&"x".repeat(len - prefix.len()));
        text
    }

    #[test]
    fn a_clean_miniature_tree_passes_every_rule() {
        let tree = Tree::new(clean()).expect("distinct paths");
        assert_eq!(found(&tree), Vec::new());
    }

    #[test]
    fn a1_agents_md_at_its_budget_passes_and_one_byte_over_is_reported() {
        assert_eq!(found(&with_file(AGENTS, sized("# A\n", 6400))), Vec::new());
        assert_eq!(
            found(&with_file(AGENTS, sized("# A\n", 6401))),
            one(AGENTS, "A1")
        );
    }

    #[test]
    fn a1_claude_md_at_its_budget_passes_and_one_byte_over_is_reported() {
        assert_eq!(
            found(&with_file(CLAUDE, sized("@AGENTS.md\n", 1536))),
            Vec::new()
        );
        assert_eq!(
            found(&with_file(CLAUDE, sized("@AGENTS.md\n", 1537))),
            one(CLAUDE, "A1")
        );
    }

    #[test]
    fn a1_an_index_at_its_budget_passes_and_one_byte_over_is_reported() {
        let path = "docs/agents/workflow/README.md";
        assert_eq!(
            found(&with_file(path, sized(WORKFLOW_INDEX, 2560))),
            Vec::new()
        );
        assert_eq!(
            found(&with_file(path, sized(WORKFLOW_INDEX, 2561))),
            one(path, "A1")
        );
    }

    #[test]
    fn a1_the_root_index_has_the_budget_of_an_index() {
        assert_eq!(
            found(&with_file(INDEX, sized(ROOT_INDEX, 2560))),
            Vec::new()
        );
        assert_eq!(
            found(&with_file(INDEX, sized(ROOT_INDEX, 2561))),
            one(INDEX, "A1")
        );
    }

    #[test]
    fn a1_a_page_at_its_budget_passes_and_one_byte_over_is_reported() {
        let path = "docs/agents/workflow/review.md";
        assert_eq!(found(&with_file(path, sized("# R\n", 12288))), Vec::new());
        assert_eq!(
            found(&with_file(path, sized("# R\n", 12289))),
            one(path, "A1")
        );
    }

    #[test]
    fn a1_a_file_that_is_not_markdown_under_docs_agents_is_reported() {
        let path = "docs/agents/workflow/diagram.png";
        assert_eq!(found(&with_file(path, "png")), one(path, "A1"));
        let upper = "docs/agents/NOTES.MD";
        assert_eq!(found(&with_file(upper, "x")), one(upper, "A1"));
    }

    #[test]
    fn a1_budgets_do_not_reach_outside_the_tree() {
        let tree = with_file("docs/agents-archive/big.md", sized("# Big\n", 20000));
        assert_eq!(found(&tree), Vec::new());
    }

    #[test]
    fn a2_the_import_is_accepted_with_crlf_and_without_final_newline() {
        assert_eq!(
            found(&with_file(CLAUDE, "# Claude\r\n\r\n@AGENTS.md\r\n")),
            Vec::new()
        );
        assert_eq!(
            found(&with_file(CLAUDE, "# Claude\n\n@AGENTS.md")),
            Vec::new()
        );
    }

    #[test]
    fn a2_a_claude_md_without_the_import_is_reported() {
        assert_eq!(
            found(&with_file(CLAUDE, "# Claude\n\nRead AGENTS.md.\n")),
            one(CLAUDE, "A2")
        );
    }

    #[test]
    fn a2_an_import_that_is_not_the_whole_line_is_reported() {
        for content in [
            "See @AGENTS.md\n",
            "@AGENTS.md for the rules\n",
            " @AGENTS.md\n",
            "@AGENTS.md \n",
            "- @AGENTS.md\n",
            "@agents.md\n",
            "@AGENTS.mdx\n",
        ] {
            // The import that is not the line A2 asks for is also one A6
            // refuses.
            assert_eq!(
                found(&with_file(CLAUDE, content)),
                vec![(CLAUDE.to_string(), "A2"), (CLAUDE.to_string(), "A6")],
                "{content:?}"
            );
        }
    }

    #[test]
    fn a2_an_import_inside_a_fenced_code_block_is_reported() {
        // A blank line or a tilde fence is what a code span cannot stand in for.
        for content in [
            "# Claude\n\n```\n@AGENTS.md\n```\n",
            "# Claude\n\n```text\n\n@AGENTS.md\n\n```\n",
            "# Claude\n\n~~~\n@AGENTS.md\n~~~\n",
        ] {
            assert_eq!(
                found(&with_file(CLAUDE, content)),
                one(CLAUDE, "A2"),
                "{content:?}"
            );
        }
    }

    #[test]
    fn a2_an_import_inside_an_html_comment_is_reported() {
        let content = "# Claude\n\n<!--\n@AGENTS.md\n-->\n";
        assert_eq!(found(&with_file(CLAUDE, content)), one(CLAUDE, "A2"));
    }

    #[test]
    fn a2_an_import_inside_a_code_span_is_reported() {
        let content = "# Claude\n\nwrite `\n@AGENTS.md\n` to import\n";
        assert_eq!(found(&with_file(CLAUDE, content)), one(CLAUDE, "A2"));
    }

    #[test]
    fn a3_a_page_missing_from_the_index_of_its_directory_is_reported() {
        let tree = with_file(
            "docs/agents/workflow/README.md",
            "# Workflow\n\nNothing yet.\n",
        );
        assert_eq!(found(&tree), one("docs/agents/workflow/review.md", "A3"));
    }

    #[test]
    fn a3_a_link_from_another_index_does_not_count() {
        let mut entries = clean();
        entries
            .retain(|entry| entry.path != INDEX && entry.path != "docs/agents/workflow/README.md");
        entries.push(Entry::file(
            INDEX,
            format!("{ROOT_INDEX}- [Review](workflow/review.md): linked from the wrong index.\n"),
        ));
        entries.push(Entry::file(
            "docs/agents/workflow/README.md",
            "# Workflow\n",
        ));
        let tree = Tree::new(entries).expect("distinct paths");
        assert_eq!(found(&tree), one("docs/agents/workflow/review.md", "A3"));
    }

    #[test]
    fn a3_a_sub_directory_index_missing_from_the_root_index_is_reported() {
        let tree = with_file(
            INDEX,
            "# Agent rules\n\n- [Glossary](glossary.md): words.\n",
        );
        assert_eq!(found(&tree), one("docs/agents/workflow/README.md", "A3"));
    }

    #[test]
    fn a3_a_root_page_missing_from_the_root_index_is_reported() {
        let tree = with_file(
            INDEX,
            "# Agent rules\n\n- [Workflow](workflow/README.md): steps.\n",
        );
        assert_eq!(found(&tree), one("docs/agents/glossary.md", "A3"));
    }

    #[test]
    fn a3_a_page_whose_directory_has_no_index_is_reported() {
        let tree = with_file("docs/agents/trust/keys.md", "# Keys\n");
        assert_eq!(found(&tree), one("docs/agents/trust/keys.md", "A3"));
    }

    #[test]
    fn a3_a_link_inside_code_or_a_comment_does_not_count() {
        for index in [
            "# Workflow\n\n```md\n[Review](review.md)\n```\n",
            "# Workflow\n\nWrite `[Review](review.md)`.\n",
            "# Workflow\n\n<!-- [Review](review.md) -->\n",
        ] {
            let tree = with_file("docs/agents/workflow/README.md", index);
            assert_eq!(
                found(&tree),
                one("docs/agents/workflow/review.md", "A3"),
                "{index:?}"
            );
        }
    }

    #[test]
    fn a3_a_link_nobody_can_follow_does_not_count() {
        for index in [
            "# Workflow\n\n[](review.md)\n",
            "# Workflow\n\n![Review](review.md)\n",
            "# Workflow\n\n[review]: review.md\n",
            "# Workflow\n\n[Review](review.md/)\n",
        ] {
            let tree = with_file("docs/agents/workflow/README.md", index);
            assert_eq!(
                found(&tree),
                one("docs/agents/workflow/review.md", "A3"),
                "{index:?}"
            );
        }
    }

    #[test]
    fn a3_a_link_to_a_page_of_the_same_name_elsewhere_does_not_count() {
        let tree = with_file(
            "docs/agents/workflow/README.md",
            "# Workflow\n\n- [Review](../review.md)\n- [Review](/docs/agents/workflow/review.md)\n",
        );
        assert_eq!(found(&tree), one("docs/agents/workflow/review.md", "A3"));
    }

    #[test]
    fn a3_a_link_with_a_fragment_or_a_reference_definition_counts() {
        let tree = with_file(
            "docs/agents/workflow/README.md",
            "# Workflow\n\nRead [the review page][review].\n\n[review]: ./review.md#steps\n",
        );
        assert_eq!(found(&tree), Vec::new());
    }

    #[test]
    fn a3_a_link_in_an_indented_code_block_does_not_count() {
        for index in [
            "# Workflow\n\n    [Review](review.md)\n",
            "# Workflow\n\n\t[Review](review.md)\n",
            "# Workflow\n\n- item\n\n      [Review](review.md)\n",
            "# Workflow\n    [Review](review.md)\n",
        ] {
            let tree = with_file("docs/agents/workflow/README.md", index);
            assert_eq!(
                found(&tree),
                one("docs/agents/workflow/review.md", "A3"),
                "{index:?}"
            );
        }
        // Indented under a list item or continuing a paragraph, it is prose.
        for index in [
            "# Workflow\n\n- item\n\n    [Review](review.md)\n",
            "# Workflow\n\nRead\n    [Review](review.md)\n",
            "# Workflow\n\n1. [Review](review.md)\n",
            "# Workflow\n\n   [Review](review.md)\n",
        ] {
            let tree = with_file("docs/agents/workflow/README.md", index);
            assert_eq!(found(&tree), Vec::new(), "{index:?}");
        }
    }

    #[test]
    fn a3_a_link_in_a_raw_html_block_does_not_count() {
        for index in [
            "# Workflow\n\n<pre>\n[Review](review.md)\n</pre>\n",
            "# Workflow\n\n<PRE>\n\n[Review](review.md)\n\n</PRE>\n",
            "# Workflow\n\n<div>\n[Review](review.md)\n</div>\n",
            "# Workflow\n\n<div>[Review](review.md)</div>\n",
            "# Workflow\n\n<span class=\"x\">\n[Review](review.md)\n</span>\n",
            "# Workflow\n\n<!-- never closed\n\n[Review](review.md)\n",
        ] {
            let tree = with_file("docs/agents/workflow/README.md", index);
            assert_eq!(
                found(&tree),
                one("docs/agents/workflow/review.md", "A3"),
                "{index:?}"
            );
        }
        // After the blank line that ends the block, markdown is markdown.
        for index in [
            "# Workflow\n\n<details>\n<summary>More</summary>\n\n[Review](review.md)\n\n</details>\n",
            "# Workflow\n\n<pre>code</pre>\n[Review](review.md)\n",
            "# Workflow\n\n<PRE>\ncode\n</Pre>\n[Review](review.md)\n",
            "# Workflow\n\n<script>\nlet a;\n\n</script>\n[Review](review.md)\n",
            "# Workflow\n\nSee <span>the</span> [Review](review.md)\n",
            "# Workflow\n\nSee\n<span>\n[Review](review.md)\n",
        ] {
            let tree = with_file("docs/agents/workflow/README.md", index);
            assert_eq!(found(&tree), Vec::new(), "{index:?}");
        }
    }

    #[test]
    fn a3_a_link_whose_text_shows_nothing_does_not_count() {
        for index in [
            "# Workflow\n\n[<span></span>](review.md)\n",
            "# Workflow\n\n[&nbsp;](review.md) [&#160;](review.md) [&#xA0;](review.md)\n",
            "# Workflow\n\n[...](review.md) [-](review.md) [<br/>](review.md)\n",
            "# Workflow\n\n[<b>&nbsp;</b>][review]\n\n[review]: review.md\n",
            "# Workflow\n\n[*][]\n\n[*]: review.md\n",
        ] {
            let tree = with_file("docs/agents/workflow/README.md", index);
            assert_eq!(
                found(&tree),
                one("docs/agents/workflow/review.md", "A3"),
                "{index:?}"
            );
        }
        for index in [
            "# Workflow\n\n[`review`](review.md)\n",
            "# Workflow\n\n[<b>R</b>](review.md)\n",
            "# Workflow\n\n[![Review](review.png)](review.md)\n",
            "# Workflow\n\n[&nbsp;2](review.md)\n",
        ] {
            let tree = with_file("docs/agents/workflow/README.md", index);
            let unrelated: Vec<_> = found(&tree)
                .into_iter()
                .filter(|(_, rule)| *rule == "A3")
                .collect();
            assert_eq!(unrelated, Vec::new(), "{index:?}");
        }
    }

    /// The clean tree with an index two levels under the root index.
    fn with_deep_index(root_index: &str, workflow_index: &str) -> Tree {
        let mut entries: Vec<Entry> = clean()
            .into_iter()
            .filter(|entry| entry.path != INDEX && entry.path != "docs/agents/workflow/README.md")
            .collect();
        entries.push(Entry::file(INDEX, root_index));
        entries.push(Entry::file(
            "docs/agents/workflow/README.md",
            workflow_index,
        ));
        entries.push(Entry::file(
            "docs/agents/workflow/deep/README.md",
            "# Deep\n\n- [Page](page.md): read last.\n",
        ));
        entries.push(Entry::file("docs/agents/workflow/deep/page.md", "# Page\n"));
        Tree::new(entries).expect("distinct paths")
    }

    #[test]
    fn a3_an_index_two_levels_deep_is_linked_from_the_root_index() {
        let linked_from_the_root = with_deep_index(
            &format!("{ROOT_INDEX}- [Deep](workflow/deep/README.md): the deep rules.\n"),
            WORKFLOW_INDEX,
        );
        assert_eq!(found(&linked_from_the_root), Vec::new());
        let linked_from_its_parent_only = with_deep_index(
            ROOT_INDEX,
            &format!("{WORKFLOW_INDEX}- [Deep](deep/README.md): the deep rules.\n"),
        );
        assert_eq!(
            found(&linked_from_its_parent_only),
            one("docs/agents/workflow/deep/README.md", "A3")
        );
    }

    #[test]
    fn a3_a_page_two_levels_deep_is_linked_from_the_index_of_its_directory() {
        let root = format!(
            "{ROOT_INDEX}- [Deep](workflow/deep/README.md): the deep rules.\n- [Page](workflow/deep/page.md): a short cut.\n"
        );
        let mut entries: Vec<Entry> = with_deep_index(&root, WORKFLOW_INDEX)
            .entries()
            .iter()
            .filter(|entry| entry.path != "docs/agents/workflow/deep/README.md")
            .cloned()
            .collect();
        entries.push(Entry::file(
            "docs/agents/workflow/deep/README.md",
            "# Deep\n\nNothing yet.\n",
        ));
        let tree = Tree::new(entries).expect("distinct paths");
        assert_eq!(found(&tree), one("docs/agents/workflow/deep/page.md", "A3"));
    }

    fn found_with_lines(tree: &Tree) -> Vec<(String, Option<usize>, &'static str)> {
        check(tree)
            .into_iter()
            .map(|violation| (violation.path, violation.line, violation.rule))
            .collect()
    }

    #[test]
    fn a6_an_import_besides_the_one_line_of_claude_md_is_reported_at_its_line() {
        let claude =
            "@AGENTS.md\n@docs/agents/workflow/review.md\n\nSee @docs/agents/README.md too.\n";
        assert_eq!(
            found_with_lines(&with_file(CLAUDE, claude)),
            vec![
                (CLAUDE.to_string(), Some(2), "A6"),
                (CLAUDE.to_string(), Some(4), "A6"),
            ]
        );
        let twice = "@AGENTS.md\n\n@AGENTS.md\n";
        assert_eq!(
            found_with_lines(&with_file(CLAUDE, twice)),
            vec![(CLAUDE.to_string(), Some(3), "A6")]
        );
        let detail = &check(&with_file(CLAUDE, twice))[0].detail;
        assert_eq!(
            detail,
            "import `@AGENTS.md` loads a whole file past the byte budgets: the one `@AGENTS.md` line of CLAUDE.md is the only import"
        );
    }

    #[test]
    fn a6_any_import_in_agents_md_is_reported() {
        for (content, line) in [
            ("# Agents\n\n@docs/agents/workflow/review.md\n", 3),
            ("# Agents\n@AGENTS.md\n", 2),
            ("See (@./notes.md) first.\n", 1),
            ("x\ny\n- @~/private.md\n", 3),
            ("> @/etc/motd\n", 1),
            ("Ask @reviewer for a look.\n", 1),
        ] {
            assert_eq!(
                found_with_lines(&with_file(AGENTS, content)),
                vec![(AGENTS.to_string(), Some(line), "A6")],
                "{content:?}"
            );
        }
        let two = "@a.md and @b.md\n";
        assert_eq!(found(&with_file(AGENTS, two)).len(), 2);
    }

    #[test]
    fn a6_an_at_sign_that_imports_nothing_is_accepted() {
        for content in [
            "# Agents\n\n```\n@docs/agents/README.md\n```\n",
            "# Agents\n\nWrite `@docs/agents/README.md` in backticks.\n",
            "# Agents\n\n<!-- @docs/agents/README.md -->\n",
            "# Agents\n\nMail noreply@example.org, pin tool@1.2.3.\n",
            "# Agents\n\nAn @ alone, a trailing @\n",
            "# Agents\n\n~~~\n\n@AGENTS.md\n\n~~~\n",
        ] {
            assert_eq!(
                found(&with_file(AGENTS, content)),
                Vec::new(),
                "{content:?}"
            );
        }
        let elsewhere = with_file("docs/agents/glossary.md", "# Glossary\n\n@AGENTS.md\n");
        assert_eq!(found(&elsewhere), Vec::new());
    }

    #[test]
    fn a6_an_import_after_a_fence_left_open_in_a_list_item_is_reported() {
        // The fence ends with the item: the paragraph and the import after
        // it are prose again.
        let content =
            "# Agents\n\n- step\n\n  ```sh\n  run\n\nAfter the list.\n\n@docs/agents/README.md\n";
        for path in [AGENTS, CLAUDE] {
            let text = if path == CLAUDE {
                format!("@AGENTS.md\n{content}")
            } else {
                content.to_string()
            };
            let line = text.lines().count();
            assert_eq!(
                found_with_lines(&with_file(path, text)),
                vec![(path.to_string(), Some(line), "A6")],
                "{path}"
            );
        }
    }

    #[test]
    fn a6_an_import_after_a_fence_left_open_in_a_block_quote_is_reported() {
        let content =
            "# Agents\n\n> ```\n> quoted code\n\nAfter the quote.\n\n@docs/agents/README.md\n";
        assert_eq!(
            found_with_lines(&with_file(AGENTS, content)),
            vec![(AGENTS.to_string(), Some(8), "A6")]
        );
        // The line right below the quote is outside it too.
        let below = "# Agents\n\n> ```\n> quoted code\n@docs/agents/README.md\n";
        assert_eq!(
            found_with_lines(&with_file(AGENTS, below)),
            vec![(AGENTS.to_string(), Some(5), "A6")]
        );
    }

    /// A closed fence under a marker that opens no list item, being text of
    /// the paragraph above it: an ordered marker other than 1, then the
    /// underline of a heading. The code stands left of the fence.
    const FENCES_UNDER_A_MARKER: [&str; 2] = [
        "It was released as version\n2. Then:\n   ```\ncode\n```\n\n",
        "Title\n-\n  ```\ncode\n```\n\n",
    ];

    /// A closed fence the two readings split: its closing marker stands
    /// left of the list item that holds it.
    const FENCE_CLOSED_LEFT_OF_ITS_ITEM: &str = "- step\n  ```\ncode\n```\n\n";

    #[test]
    fn a6_an_import_under_a_marker_that_opens_no_list_item_is_reported() {
        // The fence stands four columns in, or on the line of the marker:
        // under a list item it would be a fence, and the import code.
        for (content, line) in [
            (
                "# Agents\n\nSee the steps in\n2. and then run\n    ```\n    @docs/agents/README.md\n",
                6,
            ),
            (
                "# Agents\n\nIntro\n2. ```sh\n   @docs/agents/README.md\n",
                5,
            ),
            (
                "# Agents\n\nTitle\n-\n    ```\n  @docs/agents/README.md\n",
                6,
            ),
        ] {
            assert_eq!(
                found_with_lines(&with_file(AGENTS, content)),
                vec![(AGENTS.to_string(), Some(line), "A6")],
                "{content:?}"
            );
        }
        // Under a marker that opens a list item the import is code.
        let item = "# Agents\n\nIntro\n1. ```sh\n   @docs/agents/README.md\n   ```\n";
        assert_eq!(found(&with_file(AGENTS, item)), Vec::new());
    }

    #[test]
    fn a6_an_import_after_an_example_that_shows_a_fence_is_reported() {
        // The inner closing marker stands four columns in, behind a quote
        // marker, four columns in again: it closes nothing, and the import
        // follows the example.
        for (content, line) in [
            (
                "# Agents\n\n```markdown\n1.  Run the gate:\n\n    ```sh\n    task check\n    ```\n```\n\n@docs/agents/README.md\n",
                11,
            ),
            ("# Agents\n\n```\n> ```\n```\n@docs/agents/README.md\n", 6),
            (
                "# Agents\n\n```\n    ```\ntext\n```\n@docs/agents/README.md\n",
                7,
            ),
        ] {
            assert_eq!(
                found_with_lines(&with_file(AGENTS, content)),
                vec![(AGENTS.to_string(), Some(line), "A6")],
                "{content:?}"
            );
        }
        // Inside the example it is code.
        for content in [
            "# Agents\n\n```\n> ```\n@docs/agents/README.md\n> ```\n```\n",
            "# Agents\n\n- ```\n  code\n      ```\n  @docs/agents/README.md\n  ```\n",
        ] {
            assert_eq!(
                found(&with_file(AGENTS, content)),
                Vec::new(),
                "{content:?}"
            );
        }
    }

    #[test]
    fn a6_an_import_after_a_container_ends_a_comment_or_a_quote_is_reported() {
        // A comment left open in a list item, a fence closed in a block
        // quote that a list marker opens, a fence left open in such a quote.
        for (content, line) in [
            (
                "# Agents\n\n- item\n  <!-- note\n@docs/agents/README.md\n-->\n",
                5,
            ),
            (
                "# Agents\n\n- > ```\n  > code\n  > ```\n  > @docs/agents/README.md\n",
                6,
            ),
            (
                "# Agents\n\n- item\n\n  > ```\n  > code\n> @docs/agents/README.md\n",
                7,
            ),
        ] {
            assert_eq!(
                found_with_lines(&with_file(AGENTS, content)),
                vec![(AGENTS.to_string(), Some(line), "A6")],
                "{content:?}"
            );
        }
    }

    #[test]
    fn a2_an_import_line_in_a_raw_html_block_is_reported() {
        for content in [
            "# Claude\n\n<pre>\n@AGENTS.md\n</pre>\n",
            "# Claude\n\n<div>\n@AGENTS.md\n</div>\n",
            "# Claude\n\n<!-- never closed\n@AGENTS.md\n",
            "# Claude\n\n```\n> ```\n@AGENTS.md\n> ```\n```\n",
        ] {
            assert_eq!(
                found(&with_file(CLAUDE, content)),
                one(CLAUDE, "A2"),
                "{content:?}"
            );
        }
        // After the block, and after an example that shows a quoted fence.
        for content in [
            "# Claude\n\n<pre>\ncode\n</pre>\n@AGENTS.md\n",
            "# Claude\n\n<!-- a note -->\n@AGENTS.md\n",
            "# Claude\n\n```md\n> [!NOTE]\n> ```sh\n> task check\n> ```\n```\n\n@AGENTS.md\n",
        ] {
            assert_eq!(
                found(&with_file(CLAUDE, content)),
                Vec::new(),
                "{content:?}"
            );
        }
    }

    #[test]
    fn a3_a_link_after_an_example_that_shows_a_quoted_fence_counts() {
        let example = "```markdown\n> ```\n> task check\n> ```\n```\n\n";
        let index = format!("# Workflow\n\n{example}- [Review](review.md)\n");
        let tree = with_file("docs/agents/workflow/README.md", index.as_str());
        assert_eq!(found(&tree), Vec::new());
        // Inside the example it is code.
        let inside = "# Workflow\n\n```\n> ```\n- [Review](review.md)\n> ```\n```\n";
        assert_eq!(
            found(&with_file("docs/agents/workflow/README.md", inside)),
            one("docs/agents/workflow/review.md", "A3")
        );
    }

    #[test]
    fn a6_an_import_after_a_closed_fence_under_a_marker_that_opens_no_item_is_reported() {
        for fence in FENCES_UNDER_A_MARKER {
            let content = format!("# Agents\n\n{fence}@docs/agents/README.md\n");
            assert_eq!(
                found_with_lines(&with_file(AGENTS, content.as_str())),
                vec![(AGENTS.to_string(), Some(9), "A6")],
                "{content:?}"
            );
        }
    }

    #[test]
    fn a6_an_at_sign_inside_a_closed_fence_no_list_item_holds_is_accepted() {
        // The code stands left of the fence, which no list item holds: after
        // one quote marker less, after one more, after an empty item ended
        // by a blank line, under a rule drawn with bullets.
        for content in [
            "# Agents\n\n> > - a\n>   ```\n> @docs/agents/README.md\n> ```\n",
            "# Agents\n\n> - a\n> >   ```\n> > @docs/agents/README.md\n> > ```\n",
            "# Agents\n\n-\n\n  ```\n@docs/agents/README.md\n```\n",
            "# Agents\n\n- - -\n  ```\n@docs/agents/README.md\n```\n",
            "# Agents\n\n* * *\n  ```\n@docs/agents/README.md\n```\n",
        ] {
            assert_eq!(
                found(&with_file(AGENTS, content)),
                Vec::new(),
                "{content:?}"
            );
        }
    }

    #[test]
    fn a6_an_import_one_reading_alone_shows_is_reported() {
        // After a fence left open in a list item, which the container
        // reading ends with the item; after a fence whose closing marker
        // stands left of its item, which the marker reading closes there.
        for (fence, line) in [
            ("- step\n\n  ```sh\n  run\n\n", 8),
            (FENCE_CLOSED_LEFT_OF_ITS_ITEM, 8),
        ] {
            let content = format!("# Agents\n\n{fence}@docs/agents/README.md\n");
            assert_eq!(
                found_with_lines(&with_file(AGENTS, content.as_str())),
                vec![(AGENTS.to_string(), Some(line), "A6")],
                "{content:?}"
            );
        }
    }

    #[test]
    fn a2_an_import_line_one_reading_alone_shows_is_reported() {
        // After a fence left open in a list item, then after a fence whose
        // closing marker stands left of its item.
        let open = "- step\n\n  ```sh\n  run\n\n";
        for fence in [open, FENCE_CLOSED_LEFT_OF_ITS_ITEM] {
            let content = format!("# Claude\n\n{fence}@AGENTS.md\n");
            assert_eq!(
                found(&with_file(CLAUDE, content.as_str())),
                one(CLAUDE, "A2"),
                "{content:?}"
            );
        }
    }

    #[test]
    fn a3_a_link_one_reading_alone_shows_does_not_count() {
        let open = "- step\n\n  ```sh\n  run\n\n";
        for fence in [open, FENCE_CLOSED_LEFT_OF_ITS_ITEM] {
            let index = format!("# Workflow\n\n{fence}[Review](review.md)\n");
            let tree = with_file("docs/agents/workflow/README.md", index.as_str());
            assert_eq!(
                found(&tree),
                one("docs/agents/workflow/review.md", "A3"),
                "{index:?}"
            );
        }
    }

    #[test]
    fn a6_an_at_sign_inside_a_fence_left_open_in_its_container_is_accepted() {
        for content in [
            "# Agents\n\n- step\n\n  ```sh\n  @docs/agents/README.md\n\n  @AGENTS.md\n",
            "# Agents\n\n> ```\n> @docs/agents/README.md\n>\n> @AGENTS.md\n",
        ] {
            assert_eq!(
                found(&with_file(AGENTS, content)),
                Vec::new(),
                "{content:?}"
            );
        }
    }

    #[test]
    fn a4_a_symbolic_link_at_agents_md_is_reported() {
        let tree = with(
            AGENTS,
            Some(Entry::symlink(AGENTS, "docs/agents/README.md")),
        );
        assert_eq!(found(&tree), one(AGENTS, "A4"));
    }

    #[test]
    fn a4_a_symbolic_link_at_claude_md_is_reported() {
        let tree = with(CLAUDE, Some(Entry::symlink(CLAUDE, "AGENTS.md")));
        assert_eq!(found(&tree), one(CLAUDE, "A4"));
    }

    #[test]
    fn a4_a_symbolic_link_among_the_pages_is_reported() {
        let path = "docs/agents/workflow/review.md";
        let tree = with(path, Some(Entry::symlink(path, "../glossary.md")));
        assert_eq!(found(&tree), one(path, "A4"));
        let index = "docs/agents/workflow/README.md";
        let tree = with(index, Some(Entry::symlink(index, "../README.md")));
        assert_eq!(found(&tree), one(index, "A4"));
    }

    #[test]
    fn a4_a_symbolic_link_outside_the_tree_is_not_its_concern() {
        let tree = with(
            "docs/other/link.md",
            Some(Entry::symlink("docs/other/link.md", "x")),
        );
        assert_eq!(found(&tree), Vec::new());
    }

    #[test]
    fn a5_a_missing_agents_md_is_reported() {
        assert_eq!(found(&with(AGENTS, None)), one(AGENTS, "A5"));
    }

    #[test]
    fn a5_a_missing_claude_md_is_reported() {
        assert_eq!(found(&with(CLAUDE, None)), one(CLAUDE, "A5"));
    }

    #[test]
    fn a5_a_missing_root_index_is_reported() {
        let mut entries = clean();
        entries.retain(|entry| entry.path == AGENTS || entry.path == CLAUDE);
        let tree = Tree::new(entries).expect("distinct paths");
        assert_eq!(found(&tree), one(INDEX, "A5"));
    }

    #[test]
    fn a6_an_import_after_a_fence_under_a_line_that_resembles_a_tag_is_reported() {
        // The placeholder is text: the fence under it is a fence, its blank
        // line included, and ends at its closing marker.
        let content =
            "# Agents\n\n<owner/repo>\n```sh\ngit clone\n\ncd repo\n```\n\n@docs/agents/big.md\n";
        assert_eq!(
            found_with_lines(&with_file(AGENTS, content)),
            vec![(AGENTS.to_string(), Some(10), "A6")]
        );
        // Inside that fence it is code.
        let inside = "# Agents\n\n<owner/repo>\n```sh\n\n@docs/agents/big.md\n```\n";
        assert_eq!(found(&with_file(AGENTS, inside)), Vec::new());
    }

    #[test]
    fn a2_an_import_line_under_a_line_that_resembles_a_tag_is_accepted() {
        let placeholder = "# Project\n\n<owner/repo>\n@AGENTS.md\n";
        assert_eq!(found(&with_file(CLAUDE, placeholder)), Vec::new());
        // Under a whole tag it is a line of raw HTML.
        let tag = "# Project\n\n<br>\n@AGENTS.md\n";
        assert_eq!(found(&with_file(CLAUDE, tag)), one(CLAUDE, "A2"));
    }

    #[test]
    fn a2_the_message_names_what_the_import_line_stands_outside_of() {
        let report = check(&with_file(CLAUDE, "# Project\n\n<br>\n@AGENTS.md\n"));
        assert_eq!(report.len(), 1);
        assert_eq!(
            report[0].detail,
            "no line that is exactly `@AGENTS.md` outside code blocks, comments, raw HTML and reference definitions"
        );
    }

    #[test]
    fn a2_an_import_line_that_a_definition_takes_is_reported() {
        // The destination of a reference definition renders nothing.
        let destination = "# Claude\n\n[agents]:\n@AGENTS.md\n";
        assert_eq!(found(&with_file(CLAUDE, destination)), one(CLAUDE, "A2"));
        // The second line of a paragraph is a line of prose.
        let paragraph = "# Claude\n\nShared rules:\n@AGENTS.md\n";
        assert_eq!(found(&with_file(CLAUDE, paragraph)), Vec::new());
    }

    #[test]
    fn a2_an_import_line_in_a_block_of_raw_text_is_reported() {
        let script = "# Claude\n\n<script>\n@AGENTS.md\n</script>\n";
        assert_eq!(found(&with_file(CLAUDE, script)), one(CLAUDE, "A2"));
        let after = "# Claude\n\n<script>\nlet a;\n</script>\n@AGENTS.md\n";
        assert_eq!(found(&with_file(CLAUDE, after)), Vec::new());
    }

    #[test]
    fn a3_a_link_under_a_tag_whose_attribute_holds_an_angle_bracket_does_not_count() {
        let index = "# Workflow\n\n<img src=\"flow.png\" alt=\"a -> b\">\n[Review](review.md)\n";
        assert_eq!(
            found(&with_file("docs/agents/workflow/README.md", index)),
            one("docs/agents/workflow/review.md", "A3")
        );
        let apart = "# Workflow\n\n<img src=\"flow.png\" alt=\"a -> b\">\n\n[Review](review.md)\n";
        assert_eq!(
            found(&with_file("docs/agents/workflow/README.md", apart)),
            Vec::new()
        );
    }

    #[test]
    fn a3_a_definition_written_inside_a_paragraph_does_not_count() {
        let inside = "# Workflow\n\nRead the [Review][r] before asking.\n[r]: review.md\n";
        assert_eq!(
            found(&with_file("docs/agents/workflow/README.md", inside)),
            one("docs/agents/workflow/review.md", "A3")
        );
        let apart = "# Workflow\n\nRead the [Review][r] before asking.\n\n[r]: review.md\n";
        assert_eq!(
            found(&with_file("docs/agents/workflow/README.md", apart)),
            Vec::new()
        );
    }

    #[test]
    fn a3_a_link_that_does_not_close_does_not_count() {
        let open = "# Workflow\n\nRead the [Review](review.md \"draft\n";
        assert_eq!(
            found(&with_file("docs/agents/workflow/README.md", open)),
            one("docs/agents/workflow/review.md", "A3")
        );
        let closed = "# Workflow\n\nRead the [Review](review.md \"draft\")\n";
        assert_eq!(
            found(&with_file("docs/agents/workflow/README.md", closed)),
            Vec::new()
        );
    }

    #[test]
    fn a6_an_import_in_a_comment_inside_a_raw_html_block_is_accepted() {
        for content in [
            "# Agents\n\n<div>\n<!-- see @docs/agents/README.md -->\n</div>\n",
            "# Agents\n\n<!-- lint off --> <!-- see @docs/agents/README.md -->\n",
            "# Agents\n\n<details>\n<!--\nsee @docs/agents/README.md\n-->\n</details>\n",
        ] {
            assert_eq!(
                found(&with_file(AGENTS, content)),
                Vec::new(),
                "{content:?}"
            );
        }
        // After the comment, in the same block, and in a block of raw text,
        // which holds no comment, it is reported.
        for content in [
            "# Agents\n\n<div>\n<!-- a --> @docs/agents/README.md\n</div>\n",
            "# Agents\n\n<script>\n<!-- @docs/agents/README.md -->\n</script>\n",
        ] {
            assert_eq!(
                found_with_lines(&with_file(AGENTS, content)),
                vec![(AGENTS.to_string(), Some(4), "A6")],
                "{content:?}"
            );
        }
    }

    #[test]
    fn a6_an_import_after_a_definition_whose_title_holds_a_backtick_is_reported() {
        // No code span opens in a definition and runs over the next line.
        let content = "# Agents\n\n[a]: /u \"`\"\n@other/file.md `x`\n";
        assert_eq!(
            found_with_lines(&with_file(AGENTS, content)),
            vec![(AGENTS.to_string(), Some(4), "A6")]
        );
        let in_a_span = "# Agents\n\n[a]: /u \"t\"\n`@other/file.md`\n";
        assert_eq!(found(&with_file(AGENTS, in_a_span)), Vec::new());
    }
}
