# The public-repository rule

What is written here is public once pushed, and stays so: the history keeps
what a later commit removes. Equipage configures tools from an organisation's
profile, so the values that must stay private are those this work handles
daily. The rule is short: **nothing internal is ever written here, and no
personal data of a user or a colleague**. When unsure whether something is
internal, leave it out.

## What never appears

- **A real hostname, address or URL** other than a well-known public one
  (a public forge, a public documentation site, a standards body). Above all
  nothing of an organisation's model gateway, which is only ever called "the
  organisation's model gateway".
- **An identity realm or tenant**, or any identifier of an organisation's
  sign-in system.
- **A team name or a team account.**
- **A model list or a routing table of an organisation**: which models it
  serves, under which names, to whom.
- **The name or the location of a private repository**, the profiles
  repository first of all.
- **A person met in this work**, user or colleague: a name, an e-mail
  address, a chat identifier, a personal handle. A role is written instead:
  the owner, a maintainer. The author of a published source cited as a
  reference, and the public handle inside the address of a public source, are
  not internal: they are written as published.
- **A path of a machine**: anything under a home directory, a mount point, a
  user name inside a path.
- **A session identifier** of a harness, or the path of its transcripts.
- **A secret**: a key, a token, a credential, signer material, the content of
  a real profile. Never read into a log or a test output either.
- **A link to an internal document**, whatever it points at.

## Where these values live

An organisation's values live in its **signed profile**, kept in a private
profiles repository. That repository is never named or located here: a
session that needs it gets its path from the owner, and uses it without
writing it down. The private deny-list of the second guard below is kept
outside the tracked tree for the same reason.

What this repository holds instead is **synthetic**: organisations, hosts and
models invented for fixtures, and signing keys generated for the tests. A
fixture that "looks real" is a defect even when every value is invented:
neither a reader nor a guard can tell.

## Names to use in fixtures and examples

| Need | Use |
|---|---|
| A domain | `example.org`, `example.com`, `example.net`, or any name under them or under `.example`, `.test` or `.invalid` |
| A host of an organisation | `gateway.example.org`, `matrix.org-a.example` |
| An e-mail address | a mailbox at one of the domains above |
| An IPv4 address | `192.0.2.0/24`, `198.51.100.0/24`, `203.0.113.0/24` |
| An IPv6 address | `2001:db8::/32` |
| An organisation | `org-a`, `org-b`, "Example Organisation" |
| A model | an invented identifier: `example-small`, `example-reasoning` |
| A person | a role, never a name |
| A path | relative to the repository, or under the temporary directory of the test |

These names are reserved for documentation: nobody owns them, and the first
guard accepts them all. A name that only *looks* like an example, a
translation of "example" under a country domain, say, is a registrable
domain: do not use it.

## The three guards

None replaces reading what you are about to publish. Each catches a shape;
an internal value with no shape passes all three. The two `xtask` guards
exit 0 when clean, 1 on a violation, 2 when they could not judge; an empty
file listing is a 2. Their git commands ignore a repository named by the
environment (`GIT_DIR` and its kin), and a report names the repository by
its top-level directory alone.

**1. `xtask public`**, run by the gate (`task public:check`). It reads every
tracked file, skipping none: as text, a NUL byte counting as a line break,
and as UTF-16 too when it looks like it. It refuses:

- **P1** a URL whose host is not on the allow-list
  [xtask/public-hosts.txt](../../../xtask/public-hosts.txt): a scheme of two
  characters or more, a colon and two slashes or backslashes in any mix, one
  being enough after `http`, `https`, `ws`, `wss` and `ftp`; or two slashes
  alone after `(`, `=`, `"`, `'` or a `<` that `>` closes, and, only before
  an unquoted dotted name or address literal, any port numeric, after `:`,
  `,`, a backtick, `<`, white space or a line start. The host follows the
  last `@` of the authority, which ends at a slash, a backslash, `?`, `#` or
  white space; empty, it names none (`file:///x`). Quotes opening it,
  escaped or not: what they hold is read, as written, and the word left
  without them; two hosts are ambiguous, as is one its closing punctuation
  changes. An address literal outside the table's ranges must be listed.
- **P2** a path under a home directory: a user's directory under `home`,
  `Users`, `var/home` or `export/home` at the root of the file system;
  anything under `root` there; `Users` under one directory of `mnt`; `Users`
  after backslashes; a tilde, a user name and a slash. Repeated slashes count
  as one, and `\/` is a slash. It is reported where a path can start: after
  white space, a quote, `:` or `=`, or glued to a flag such as `-I` or
  `-Wl,`; not right after a variable, `..` or a name.
- **P3** an e-mail address the allow-list does not name, also when its `@` is
  written `%40` or `&#64;`, when its last label starts with `xn--`, or when
  its local part is quoted. A host entry allows no mailbox: an address needs
  its own `mail:` entry.

It covers the tree at every gate run, CI included; `UNTRACKED=1` adds
untracked files, for a first commit. It does not cover a host with no scheme
or after a web scheme with no slash; a single label or a quoted host after
two slashes in running text; after opening quotes, one label, an operator,
or a name they split unless made of labels and variables; a quote, `>`, `)`
or a backslash a shell reads through in a host; a URL percent-encoded in a
query; a scheme cut by quotes; a `\u` escape or a character reference (left
to the deny-list); a team, a person, a model name, or any text outside the
tree (an issue, a comment, a board field). An allow-listed host says nothing
of the path that follows it.

**2. `xtask publish-check`**, run by hand (`task publish:check`). It judges
every commit a push would publish: those reachable from `HEAD` and from no
remote-tracking ref of the push remote (`pushRemote`, else
`remote.pushDefault`, else the upstream's remote, else `origin`). An
upstream's name bounds nothing, a local branch least of all; a remote with no
ref here bounds nothing either, so a first push is judged whole. The scope
line names the count and the remote.

- For each commit it reads every file as git stores it, the message, and the
  author and committer identities. Files and messages get the three rules and
  the deny-list; identities the deny-list only: an identity is public by
  nature, and the list catches an account that must not sign. A violation in
  a commit other than `HEAD` carries the abbreviated commit id before its
  path.
- With `TEXT=<file>` it also judges a text about to be posted (an issue, a
  comment, a description): the three rules, with the allow-list of `HEAD`,
  and the deny-list. With no commit to publish it judges the text alone; with
  neither, or before the first commit, it is exit 2.
- The deny-list is a local file git never tracks, `.private/denylist.txt` by
  default. That directory exists in the primary checkout only: from a
  worktree, pass `DENYLIST=<primary checkout>/.private/denylist.txt`.
- An entry matches as a substring, whatever the case, in a normalised view of
  the whole text: runs of white space (line breaks and non-breaking spaces
  too) folded to one space, soft hyphens removed, hyphen variants and
  underscores folded to `-`. A second view also drops, after a line break,
  the markers that start the line (`>`, `/`, `#`, `*`, `!`, `-`, `;`, spaces)
  and joins a word broken after its hyphen; an entry wrapped behind another
  marker or cut inside a word is not matched. A report gives the line where
  the match starts and the number of the entry, never its content. An entry
  holding a control or format character is exit 2, by line number. The list
  is never copied, quoted or summarised anywhere.
- It never passes without a list: a missing or empty one is exit 2. Then
  write "publish check not run", never a green line.
- The list being private, it does not run in CI: it is owed locally before
  every push and before any text is sent to the forge.
- Beyond the three rules, it knows only what is on the list.

**3. Secret scanning with push protection**, on the forge. It holds once
enabled on the repository and read back, not before:
`gh api repos/<owner>/<repository> --jq .security_and_analysis` shows
`secret_scanning` and `secret_scanning_push_protection` as `enabled`. It
then blocks a push that carries a credential it recognises, and scans the
text of issues and pull requests.

- It covers credentials only, tokens and keys of known formats: no
  hostname, name or model list.
- Its block can be bypassed by anyone who may push, with a reason: a session
  never bypasses it, it stops and reports.

## Adding a host to the allow-list

A new public host is a reviewed change, not a convenience: one entry in the
allow-list, the reason it is public and needed in the comment above it, in
the pull request that first uses it.

The header of that file gives the forms of an entry (one host, the
sub-domains of a suffix, one address, the addresses of a domain) and what a
wildcard covers. A wildcard over a whole top-level domain is exit 2, the
reserved documentation names apart. Comparison is exact, never a substring
test.

The reviewer checks that the host is public for everyone and that its name
reveals nothing by itself. A host is never added to turn a red gate green:
first ask whether the URL belongs in the tree.

## What the rule covers

All that reaches the forge, not only files:

- commits: content, messages, trailers, author and committer fields;
- **branch and tag names**;
- issues and pull requests: titles, descriptions, comments, review comments,
  and the **edit history** of each, which readers can open;
- the board: its readme, field names, the **options** of every field, the
  text fields of every item; no draft item is kept on it;
- screenshots, recordings and pasted logs, which show window titles, paths,
  hostnames and names that no text guard reads;
- **CI logs**: a test that prints an environment value or a path publishes
  it.

A model is named by the identifier its provider serves publicly; an alias
found only in an organisation's configuration falls under the rule.

Text sent to the forge is first written to a file, checked with the second
guard, then sent from that file. Text typed into a command line is checked
by nothing, nor is a branch or tag name.

## The moment something leaked

1. **Say it at once**, to the owner, naming the place (file and line, or
   issue and comment) and the category. Do not repeat the value, nor open a
   public ticket describing it.
2. **Check for secrets first.** A pushed credential is compromised whatever
   happens next: it is revoked and replaced by whoever holds it. Removing it
   from the history does not un-leak it.
3. **Propose the repair, do not improvise it.**
   - Not pushed yet: rewrite your own branch so no commit carries the value.
     A second commit that removes it is not a repair.
   - Pushed on your own task branch: say so, then rewrite and push with
     lease once the owner agrees.
   - On `main` or on a branch someone else uses: **no force-push without the
     owner's arbitration**. Rewriting shared history breaks every clone, and
     the forge may keep the old commits reachable.
   - In an issue, a comment or a description: editing is not enough, since
     the previous version stays in the edit history. The revision is deleted
     from that history, or the comment is.
4. **Close the class.** Add the value to the private deny-list through the
   owner, and ask why no guard caught it: the answer becomes a guard, a line
   of this page, or both.
