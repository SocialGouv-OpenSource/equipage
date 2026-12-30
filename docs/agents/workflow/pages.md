# Publishing the illustrated guide

The [guide](https://socialgouv-opensource.github.io/equipage/) is a French
static site. GitHub Pages builds the selected branch's `/docs` directory.
[The configuration](../../_config.yml) excludes the decision records and the
agent tree. The guide links to the originals on GitHub. Review any new path
directly under `docs/` for publication before adding it.

Keep diagrams inline, with a text equivalent and a reading order that also
works on a phone. Check claims against the decision records and the crates
that exist. Distinguish the pilot's goals from an integration that shipped.
The [public rule](public-repository.md) applies to diagram labels, metadata
and link targets too.

## Before and after a change

- Open [the entry point](../../index.html) with the two sibling assets
  `guide.css` and `guide.js` under the project prefix `/equipage/`. Keep
  references relative. The link guard covers Markdown. Check the HTML
  separately, including fragments in hidden chapters and search results.
- Check keyboard navigation, the phone menu, the two themes, the diagram
  viewer and the text with JavaScript disabled. Check that the diagram
  keeps its labels and connections at phone and desktop widths.
- Read the source and build status with
  `devbox run -- gh api 'repos/{owner}/{repo}/pages' --jq '{source,status,html_url}'`.
  After a [landing](review-and-merge.md#landing), the source should be
  `main`, path `/docs`. If the first publication used the task branch,
  switch the source as soon as the signed commit lands. The forge may
  delete the merged branch automatically. Before removing it by hand,
  confirm a successful deployment from `main`.
- Verify the Pages deployment's commit and conclusion, then load the public
  page and its assets. Check that the excluded directories are absent from
  the site. A passing repository gate alone does not establish a deployment.
