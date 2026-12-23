//! The `links` guard: every relative link of every markdown file leads
//! somewhere.
//!
//! - **L1** a relative link target exists among the listed files; a directory
//!   target holds at least one listed file.
//! - **L2** a `#fragment` on a link to a markdown file, or alone for the page
//!   itself, names an anchor of the target.
//!
//! External links and `mailto:` are out of scope here: the `public` guard
//! judges their hosts.

use std::collections::HashMap;

use crate::markdown::{self, Target};
use crate::tree::{Tree, Violation};

pub const RULE_TARGET: &str = "L1";
pub const RULE_FRAGMENT: &str = "L2";

/// Checks every markdown file of the tree. A symbolic link holds no markdown
/// of its own and is only ever a target.
pub fn check(tree: &Tree) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut anchors = AnchorCache::default();
    for entry in tree.entries() {
        if !entry.is_markdown() || entry.is_symlink {
            continue;
        }
        for link in markdown::links(&entry.text()) {
            let problem = judge(tree, &mut anchors, &entry.path, &link.dest);
            if let Some((rule, detail)) = problem {
                violations.push(Violation::new(&entry.path, Some(link.line), rule, detail));
            }
        }
    }
    violations.sort();
    violations
}

/// The anchors of each markdown target, computed once per file.
#[derive(Default)]
struct AnchorCache {
    by_path: HashMap<String, Vec<String>>,
}

impl AnchorCache {
    fn offers(&mut self, tree: &Tree, path: &str, fragment: &str) -> bool {
        let anchors = self.by_path.entry(path.to_string()).or_insert_with(|| {
            tree.get(path)
                .map(|entry| markdown::anchors(&entry.text()))
                .unwrap_or_default()
        });
        anchors.iter().any(|anchor| anchor == fragment)
    }
}

/// The rule one link breaks, if any.
fn judge(
    tree: &Tree,
    anchors: &mut AnchorCache,
    from: &str,
    dest: &str,
) -> Option<(&'static str, String)> {
    match markdown::resolve(from, dest) {
        Target::External => None,
        Target::Empty => Some((RULE_TARGET, "empty link target".to_string())),
        Target::Escapes => Some((
            RULE_TARGET,
            format!("target `{dest}` leaves the repository"),
        )),
        Target::SamePage { fragment } => judge_fragment(tree, anchors, from, fragment, dest),
        Target::Path {
            path,
            directory,
            fragment,
        } => {
            let file = if directory { None } else { tree.get(&path) };
            match file {
                Some(target) if target.is_markdown() && !target.is_symlink => {
                    judge_fragment(tree, anchors, &path, fragment, dest)
                }
                Some(_) => None,
                None if tree.contains_dir(&path) => None,
                None => Some((
                    RULE_TARGET,
                    format!("target `{dest}` is not among the listed files"),
                )),
            }
        }
    }
}

fn judge_fragment(
    tree: &Tree,
    anchors: &mut AnchorCache,
    target: &str,
    fragment: Option<String>,
    dest: &str,
) -> Option<(&'static str, String)> {
    let fragment = fragment?;
    // An empty fragment names the top of the page.
    if fragment.is_empty() || anchors.offers(tree, target, &fragment) {
        return None;
    }
    Some((
        RULE_FRAGMENT,
        format!("fragment of `{dest}` matches no heading of {target}"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::Entry;

    fn tree(files: &[(&str, &str)]) -> Tree {
        Tree::new(
            files
                .iter()
                .map(|(path, content)| Entry::file(*path, *content))
                .collect(),
        )
        .expect("distinct paths")
    }

    /// (path, line, rule) of each violation.
    fn found(tree: &Tree) -> Vec<(String, Option<usize>, &'static str)> {
        check(tree)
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

    #[test]
    fn l1_l2_a_clean_tree_passes() {
        let clean = tree(&[
            (
                "README.md",
                "# Project\n\nSee [the guide](docs/guide.md), [its setup](docs/guide.md#setup),\n\
                 [the docs](docs/), [top](#project), [the licence](/LICENSE) and\n\
                 [the site](https://example.org/x#y).\n",
            ),
            (
                "docs/guide.md",
                "# Guide\n\n## Setup\n\nBack to [home](../README.md#project).\n",
            ),
            ("LICENSE", "MIT\n"),
        ]);
        assert_eq!(found(&clean), NONE);
    }

    #[test]
    fn l1_a_link_to_a_file_that_is_not_listed_is_reported() {
        let broken = tree(&[("README.md", "intro\n\nSee [the guide](docs/guide.md).\n")]);
        assert_eq!(found(&broken), one("README.md", 3, "L1"));
    }

    #[test]
    fn l1_a_link_to_a_directory_without_a_listed_file_is_reported() {
        let broken = tree(&[
            ("README.md", "See [the docs](docs/).\n"),
            ("docs-old/a.md", "x\n"),
        ]);
        assert_eq!(found(&broken), one("README.md", 1, "L1"));
    }

    #[test]
    fn l1_a_trailing_slash_is_satisfied_by_a_directory_only() {
        let broken = tree(&[("README.md", "See [x](LICENSE/).\n"), ("LICENSE", "MIT\n")]);
        assert_eq!(found(&broken), one("README.md", 1, "L1"));
    }

    #[test]
    fn l1_a_target_is_resolved_from_the_directory_of_its_file() {
        let broken = tree(&[
            ("docs/a.md", "See [x](guide.md).\n"),
            ("guide.md", "# Guide\n"),
        ]);
        assert_eq!(found(&broken), one("docs/a.md", 1, "L1"));
    }

    #[test]
    fn l1_a_leading_slash_is_read_from_the_top_level() {
        let clean = tree(&[("docs/a.md", "See [x](/LICENSE).\n"), ("LICENSE", "MIT\n")]);
        assert_eq!(found(&clean), NONE);
        let broken = tree(&[("docs/a.md", "See [x](/a.md).\n")]);
        assert_eq!(found(&broken), one("docs/a.md", 1, "L1"));
    }

    #[test]
    fn l1_a_link_leaving_the_repository_is_reported() {
        let broken = tree(&[("docs/a.md", "See [x](../../outside.md).\n")]);
        assert_eq!(found(&broken), one("docs/a.md", 1, "L1"));
    }

    #[test]
    fn l1_an_empty_target_is_reported() {
        let broken = tree(&[("README.md", "See [x]().\n")]);
        assert_eq!(found(&broken), one("README.md", 1, "L1"));
    }

    #[test]
    fn l1_a_broken_reference_definition_is_reported_at_its_line() {
        let broken = tree(&[("README.md", "See [the guide][g].\n\n[g]: docs/guide.md\n")]);
        assert_eq!(found(&broken), one("README.md", 3, "L1"));
    }

    #[test]
    fn l1_a_broken_link_inside_code_or_a_comment_is_ignored() {
        let clean = tree(&[(
            "README.md",
            "```md\n[x](gone.md)\n```\n\nUse `[y](gone.md)` and <!-- [z](gone.md) -->.\n",
        )]);
        assert_eq!(found(&clean), NONE);
    }

    #[test]
    fn l1_a_broken_link_after_a_fence_left_open_in_a_list_item_is_reported() {
        // The fence ends with the item, in a block quote too.
        for (text, line) in [
            ("- step\n\n  ```sh\n  run\n\nSee [x](gone.md).\n", 6),
            ("- step\n\n  ```sh\n  run\n- then [x](gone.md)\n", 5),
            ("> ```\n> quoted\n\nSee [x](gone.md).\n", 4),
        ] {
            let broken = tree(&[("README.md", text)]);
            assert_eq!(found(&broken), one("README.md", line, "L1"), "{text:?}");
        }
    }

    #[test]
    fn l1_a_broken_link_after_a_closed_fence_under_a_marker_that_opens_no_item_is_reported() {
        // The marker is text of the paragraph above it: an ordered marker
        // other than 1, the underline of a heading. The code stands left of
        // the fence.
        for text in [
            "It was released as version\n2. Then:\n   ```\ncode\n```\n\nSee [x](gone.md).\n",
            "Title\n-\n  ```\ncode\n```\n\nSee [x](gone.md).\n",
        ] {
            let broken = tree(&[("README.md", text)]);
            assert_eq!(found(&broken), one("README.md", 7, "L1"), "{text:?}");
        }
    }

    #[test]
    fn l1_a_broken_link_inside_a_closed_fence_no_list_item_holds_is_ignored() {
        // The code stands left of the fence, under a rule drawn with bullets.
        let text = "- - -\n  ```md\n[x](gone.md)\n```\n\nSee [the guide](guide.md).\n";
        let clean = tree(&[("README.md", text), ("guide.md", "# Guide\n")]);
        assert_eq!(found(&clean), NONE);
    }

    #[test]
    fn l2_a_heading_one_reading_alone_shows_is_not_a_target() {
        // After a fence left open in a list item, then after a fence whose
        // closing marker stands left of its item.
        for (text, line) in [
            ("- ```\n  code\n\n# Usage\n\nSee [a](#usage).\n", 6),
            (
                "- step\n  ```\ncode\n```\n\n# Usage\n\nSee [a](#usage).\n",
                8,
            ),
        ] {
            let broken = tree(&[("README.md", text)]);
            assert_eq!(found(&broken), one("README.md", line, "L2"), "{text:?}");
        }
    }

    #[test]
    fn l1_a_broken_link_one_reading_alone_shows_is_reported() {
        // After a fence left open in a list item, which the container
        // reading ends with the item; after a fence whose closing marker
        // stands left of its item, which the marker reading closes there.
        for (text, line) in [
            ("- step\n\n  ```sh\n  run\n\nSee [x](gone.md).\n", 6),
            ("- step\n  ```\ncode\n```\n\nSee [x](gone.md).\n", 6),
        ] {
            let broken = tree(&[("README.md", text)]);
            assert_eq!(found(&broken), one("README.md", line, "L1"), "{text:?}");
        }
    }

    #[test]
    fn l1_a_broken_link_under_a_marker_that_opens_no_list_item_is_reported() {
        // The fence stands four columns in, or on the line of the marker.
        for (text, line) in [
            ("# Page\n\nTitle\n-\n    ```\n  [x](gone.md)\n", 6),
            ("# Page\n\nIntro\n2. ```sh\n   [x](gone.md)\n", 5),
        ] {
            let broken = tree(&[("README.md", text)]);
            assert_eq!(found(&broken), one("README.md", line, "L1"), "{text:?}");
        }
    }

    #[test]
    fn l1_a_broken_link_after_an_example_that_shows_a_fence_is_reported() {
        // The inner closing marker stands four columns in: it closes
        // nothing, and the link follows the example.
        let text = "# Page\n\n```markdown\n1.  Run the gate:\n\n    ```sh\n    task check\n    ```\n```\n\n[x](gone.md)\n";
        let broken = tree(&[("README.md", text)]);
        assert_eq!(found(&broken), one("README.md", 11, "L1"));
        // Inside the example it is code.
        let inside = "# Page\n\n```md\n    ```\n[x](gone.md)\n```\n";
        assert_eq!(found(&tree(&[("README.md", inside)])), NONE);
    }

    #[test]
    fn l2_a_heading_after_an_example_that_shows_a_fence_is_a_target() {
        // A quoted fence, a fence in a list item, a docstring.
        for example in [
            "```markdown\n> ```\n> task check\n> ```\n```\n",
            "```md\n1. Run the gate:\n\n    ```sh\n    task check\n    ```\n```\n",
            "```python\ndef f():\n    \"\"\"Example:\n\n    ```\n    f()\n    ```\n    \"\"\"\n```\n",
        ] {
            let text = format!("# Page\n\n{example}\n## After\n\n[back](#after)\n");
            let clean = tree(&[("README.md", text.as_str())]);
            assert_eq!(found(&clean), NONE, "{text:?}");
        }
    }

    #[test]
    fn l2_a_heading_written_in_a_list_item_is_a_target() {
        let text = "See [the gate](#the-gate).\n\n- ## The gate\n\n  Run `task check`.\n";
        assert_eq!(found(&tree(&[("README.md", text)])), NONE);
        // Four columns in the item it is code.
        let code = "See [the gate](#the-gate).\n\n- step\n\n      ## The gate\n";
        assert_eq!(
            found(&tree(&[("README.md", code)])),
            one("README.md", 1, "L2")
        );
    }

    #[test]
    fn l1_a_broken_link_inside_a_closed_fence_of_a_list_item_is_ignored() {
        for text in [
            "- step\n\n  ```md\n  [x](gone.md)\n\n  [y](gone.md)\n  ```\n\nSee [the guide](guide.md).\n",
            "> ```md\n> [x](gone.md)\n>\n> [y](gone.md)\n> ```\n\nSee [the guide](guide.md).\n",
            "- step\n\n  ```md\n  [x](gone.md)\n",
        ] {
            let clean = tree(&[("README.md", text), ("guide.md", "# Guide\n")]);
            assert_eq!(found(&clean), NONE, "{text:?}");
        }
    }

    #[test]
    fn l1_an_external_link_and_a_mailto_are_not_checked() {
        let clean = tree(&[(
            "README.md",
            "[a](https://example.org/gone.md) [b](mailto:someone) [c](//example.org/gone.md)\n",
        )]);
        assert_eq!(found(&clean), NONE);
    }

    #[test]
    fn l1_a_path_with_a_space_is_reached_by_escape_or_angle_brackets() {
        let clean = tree(&[
            (
                "README.md",
                "[a](docs/my%20page.md) [b](<docs/my page.md>)\n",
            ),
            ("docs/my page.md", "# Page\n"),
        ]);
        assert_eq!(found(&clean), NONE);
        let broken = tree(&[
            ("README.md", "[a](docs/my%20pages.md)\n"),
            ("docs/my page.md", "# Page\n"),
        ]);
        assert_eq!(found(&broken), one("README.md", 1, "L1"));
    }

    #[test]
    fn l1_an_escaped_slash_does_not_reach_a_file_in_a_directory() {
        let broken = tree(&[
            ("README.md", "[a](docs%2Fguide.md)\n\n[b](docs/guide.md)\n"),
            ("docs/guide.md", "# Guide\n"),
            ("docs/a.md", "[c](..%2FREADME.md) [d](../README.md)\n"),
        ]);
        assert_eq!(
            found(&broken),
            vec![
                ("README.md".to_string(), Some(1), "L1"),
                ("docs/a.md".to_string(), Some(1), "L1"),
            ]
        );
    }

    #[test]
    fn l1_a_link_the_renderer_reads_is_checked_wherever_it_is_written() {
        for (text, line) in [
            ("See [r].\n\n[r]:\n  gone.md\n", 3),
            ("See [r].\n\n  - [r]: gone.md\n", 3),
            ("See [r].\n\n> [r]: gone.md\n", 3),
            ("x\n[x](\ngone.md)\n", 2),
            ("text <!-- not closed\n\n[x](gone.md)\n", 3),
            ("para\n    ```\n[x](gone.md)\n", 3),
        ] {
            let broken = tree(&[("README.md", text)]);
            assert_eq!(found(&broken), one("README.md", line, "L1"), "{text:?}");
        }
    }

    #[test]
    fn l1_a_symbolic_link_named_like_markdown_is_not_read_for_links() {
        // The content of a link is the path it points at, not a page.
        let linked = Tree::new(vec![
            Entry::symlink("alias.md", "[x](gone.md)"),
            Entry::file("README.md", "See [the alias](alias.md).\n"),
        ])
        .expect("distinct paths");
        assert_eq!(found(&linked), NONE);
    }

    #[test]
    fn l2_a_fragment_on_a_symbolic_link_is_not_checked() {
        let linked = Tree::new(vec![
            Entry::symlink("alias.md", "guide.md"),
            Entry::file("guide.md", "# Guide\n"),
            Entry::file("README.md", "[a](alias.md#guide) [b](alias.md#anything)\n"),
        ])
        .expect("distinct paths");
        assert_eq!(found(&linked), NONE);
        let direct = tree(&[
            ("guide.md", "# Guide\n"),
            ("README.md", "[a](guide.md#guide) [b](guide.md#anything)\n"),
        ]);
        assert_eq!(found(&direct), one("README.md", 1, "L2"));
    }

    #[test]
    fn l1_only_markdown_files_are_read_for_links() {
        let clean = tree(&[("notes.txt", "[x](gone.md)\n")]);
        assert_eq!(found(&clean), NONE);
    }

    #[test]
    fn l1_crlf_and_a_missing_final_newline_are_read() {
        let broken = tree(&[("README.md", "intro\r\n\r\n[x](gone.md)")]);
        assert_eq!(found(&broken), one("README.md", 3, "L1"));
    }

    #[test]
    fn l2_a_fragment_matching_no_heading_of_the_target_is_reported() {
        let broken = tree(&[
            ("README.md", "See [setup](docs/guide.md#install).\n"),
            ("docs/guide.md", "# Guide\n\n## Setup\n"),
        ]);
        assert_eq!(found(&broken), one("README.md", 1, "L2"));
    }

    #[test]
    fn l2_a_bare_fragment_matching_no_heading_of_the_page_is_reported() {
        let broken = tree(&[("README.md", "# Project\n\nSee [below](#usage).\n")]);
        assert_eq!(found(&broken), one("README.md", 3, "L2"));
    }

    #[test]
    fn l2_a_fragment_is_matched_against_the_target_not_the_linking_page() {
        let broken = tree(&[
            (
                "README.md",
                "# Setup\n\nSee [setup](docs/guide.md#setup).\n",
            ),
            ("docs/guide.md", "# Guide\n"),
        ]);
        assert_eq!(found(&broken), one("README.md", 3, "L2"));
    }

    #[test]
    fn l2_a_fragment_is_matched_whole_and_in_lower_case() {
        let broken = tree(&[(
            "README.md",
            "# Setup guide\n\n[a](#setup) [b](#Setup-guide)\n",
        )]);
        assert_eq!(
            found(&broken),
            vec![
                ("README.md".to_string(), Some(3), "L2"),
                ("README.md".to_string(), Some(3), "L2"),
            ]
        );
    }

    #[test]
    fn l2_duplicate_headings_are_reached_by_their_suffix() {
        let clean = tree(&[(
            "README.md",
            "# Setup\n\n## Setup\n\n[a](#setup) [b](#setup-1)\n",
        )]);
        assert_eq!(found(&clean), NONE);
        let broken = tree(&[("README.md", "# Setup\n\n## Setup\n\n[c](#setup-2)\n")]);
        assert_eq!(found(&broken), one("README.md", 5, "L2"));
    }

    #[test]
    fn l2_a_heading_with_inline_code_and_punctuation_is_reached_by_its_text() {
        let clean = tree(&[(
            "README.md",
            "## The `links` guard: what, why?\n\n[a](#the-links-guard-what-why)\n",
        )]);
        assert_eq!(found(&clean), NONE);
    }

    #[test]
    fn l2_a_heading_inside_a_fence_is_not_a_target() {
        let broken = tree(&[("README.md", "```\n# Usage\n```\n\n[a](#usage)\n")]);
        assert_eq!(found(&broken), one("README.md", 5, "L2"));
    }

    #[test]
    fn l2_a_fragment_on_a_file_that_is_not_markdown_is_not_checked() {
        let clean = tree(&[
            ("README.md", "[a](src/main.rs#L10) [b](docs/#anything)\n"),
            ("src/main.rs", "fn main() {}\n"),
            ("docs/x.txt", "x\n"),
        ]);
        assert_eq!(found(&clean), NONE);
    }

    #[test]
    fn l2_crlf_headings_are_matched() {
        let clean = tree(&[("README.md", "# One Two\r\n\r\n[a](#one-two)\r\n")]);
        assert_eq!(found(&clean), NONE);
    }

    #[test]
    fn l2_a_heading_under_a_line_that_resembles_a_tag_is_a_target() {
        let text = "# Page\n\n[usage](#usage)\n\n<path/to/file>\n## Usage\n";
        assert_eq!(found(&tree(&[("README.md", text)])), NONE);
        // Under a whole tag it is a line of raw HTML.
        let raw = "# Page\n\n[usage](#usage)\n\n<br>\n## Usage\n";
        assert_eq!(
            found(&tree(&[("README.md", raw)])),
            one("README.md", 3, "L2")
        );
    }

    #[test]
    fn l1_a_broken_link_after_a_fence_under_a_line_that_resembles_a_tag_is_reported() {
        let text = "# Page\n\n<owner/repo>\n```sh\ngit clone\n\ncd repo\n```\n\n[x](gone.md)\n";
        assert_eq!(
            found(&tree(&[("README.md", text)])),
            one("README.md", 10, "L1")
        );
        let inside = "# Page\n\n<owner/repo>\n```sh\n\n[x](gone.md)\n```\n";
        assert_eq!(found(&tree(&[("README.md", inside)])), NONE);
    }

    #[test]
    fn l1_a_broken_link_in_a_comment_inside_a_raw_html_block_is_ignored() {
        let text = "# Page\n\n<p align=\"center\">\n<!-- [old logo](docs/gone.md) -->\n</p>\n";
        assert_eq!(found(&tree(&[("README.md", text)])), NONE);
        let after = "# Page\n\n<p align=\"center\">\n<!-- old --> [logo](docs/gone.md)\n</p>\n";
        assert_eq!(
            found(&tree(&[("README.md", after)])),
            one("README.md", 4, "L1")
        );
    }

    #[test]
    fn l2_an_anchor_declared_in_a_comment_inside_a_raw_html_block_is_no_target() {
        let hidden = "# Page\n\n[old](#old)\n\n<div>\n<!-- <a id=\"old\"></a> -->\n</div>\n";
        assert_eq!(
            found(&tree(&[("README.md", hidden)])),
            one("README.md", 3, "L2")
        );
        let shown = "# Page\n\n[old](#old)\n\n<div>\n<a id=\"old\"></a>\n</div>\n";
        assert_eq!(found(&tree(&[("README.md", shown)])), NONE);
    }

    #[test]
    fn l2_an_anchor_is_declared_by_a_tag_a_browser_reads() {
        // Shown as code, written as a comparison, escaped, held by a block
        // of raw text.
        for body in [
            "    <a id=\"top\"></a>\n",
            "If a < b and id=\"top\" then c > d.\n",
            "\\<a id=\"top\">\n",
            "<script>\nlet a = '<a id=\"top\">';\n</script>\n",
        ] {
            let text = format!("# Page\n\n[top](#top)\n\n{body}");
            assert_eq!(
                found(&tree(&[("README.md", text.as_str())])),
                one("README.md", 3, "L2"),
                "{text:?}"
            );
        }
        for body in [
            "<a id=\"top\"></a>\n",
            "See <b and id=\"top\" then c > d.\n",
            "<a id=top></a>\n",
            "Go <a\n  id='top'></a> up.\n",
        ] {
            let text = format!("# Page\n\n[top](#top)\n\n{body}");
            assert_eq!(
                found(&tree(&[("README.md", text.as_str())])),
                NONE,
                "{text:?}"
            );
        }
    }

    #[test]
    fn l2_a_heading_keeps_the_text_that_only_resembles_a_tag() {
        let kept = "# Use <step 1> now\n\n[a](#use-step-1-now)\n";
        assert_eq!(found(&tree(&[("README.md", kept)])), NONE);
        // A tag is no text of the heading.
        let dropped = "# Use <step one> now\n\n[a](#use--now)\n[b](#use-step-one-now)\n";
        assert_eq!(
            found(&tree(&[("README.md", dropped)])),
            one("README.md", 4, "L2")
        );
    }

    #[test]
    fn l2_a_heading_under_reference_definitions_is_a_target() {
        let text = "[up]: #guide\nGuide\n=====\n\nBack [up].\n";
        assert_eq!(found(&tree(&[("README.md", text)])), NONE);
        // A paragraph made of definitions is no heading.
        let none = "[up]: up.md\n=====\n\n[here](#up-upmd)\n";
        assert_eq!(
            found(&tree(&[("README.md", none), ("up.md", "# Up\n")])),
            one("README.md", 4, "L2")
        );
    }

    #[test]
    fn l1_a_link_that_does_not_close_is_no_link() {
        // A title that nothing closes, text after the title, a parenthesis
        // left open in the destination, a closing parenthesis under the
        // heading.
        for text in [
            "See [page](docs/gone.md \"draft\n",
            "See [page](docs/gone.md \"draft\" more)\n",
            "See [page](docs/go(ne.md \"t\")\n",
            "# See [page](docs/gone.md\n)\n",
        ] {
            assert_eq!(found(&tree(&[("README.md", text)])), NONE, "{text:?}");
        }
        for text in [
            "See [page](docs/gone.md \"draft\")\n",
            "See [page](docs/gone.md\n\"draft\"\n)\n",
            "See [page](docs/gone.md\n)\n",
        ] {
            assert_eq!(
                found(&tree(&[("README.md", text)])),
                one("README.md", 1, "L1"),
                "{text:?}"
            );
        }
    }

    #[test]
    fn l1_a_definition_written_inside_a_paragraph_is_text() {
        let inside = "See [the guide][g] first.\n[g]: docs/gone.md\n";
        assert_eq!(found(&tree(&[("README.md", inside)])), NONE);
        let apart = "See [the guide][g] first.\n\n[g]: docs/gone.md\n";
        assert_eq!(
            found(&tree(&[("README.md", apart)])),
            one("README.md", 3, "L1")
        );
    }
}
