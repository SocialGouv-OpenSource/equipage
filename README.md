# Equipage

[<img src="https://img.shields.io/badge/Documentation-FR-255be6?style=for-the-badge&amp;labelColor=343b43&amp;logo=readme&amp;logoColor=white" width="201" height="30" alt="Documentation (FR)">](https://socialgouv-opensource.github.io/equipage/) [<img src="https://img.shields.io/github/actions/workflow/status/SocialGouv-OpenSource/equipage/ci.yml?branch=main&amp;event=push&amp;style=for-the-badge&amp;label=CI&amp;labelColor=343b43&amp;logo=githubactions&amp;logoColor=white" width="148" height="30" alt="CI status on main">](https://github.com/SocialGouv-OpenSource/equipage/actions/workflows/ci.yml) [<img src="https://img.shields.io/github/deployments/SocialGouv-OpenSource/equipage/github-pages?style=for-the-badge&amp;label=Pages&amp;labelColor=343b43&amp;logo=github&amp;logoColor=white" width="175" height="30" alt="GitHub Pages deployment status">](https://github.com/SocialGouv-OpenSource/equipage/actions/workflows/pages/pages-build-deployment) [<img src="https://img.shields.io/badge/dynamic/xml?url=https://img.shields.io/github/v/release/SocialGouv-OpenSource/equipage%3Flabel%3D&amp;query=concat(/*/@aria-label%5B.!=%27no%20releases%20or%20repo%20not%20found%27%5D,substring(%27none%27,1,4*(/*/@aria-label=%27no%20releases%20or%20repo%20not%20found%27)))&amp;style=for-the-badge&amp;label=Release&amp;labelColor=343b43&amp;logo=github&amp;logoColor=white&amp;color=007ec6" width="167" height="30" alt="Latest GitHub release">](https://github.com/SocialGouv-OpenSource/equipage/releases/latest) [<img src="https://img.shields.io/badge/Licence-MIT-7042bd?style=for-the-badge&amp;labelColor=343b43&amp;logo=opensourceinitiative&amp;logoColor=white" width="152" height="30" alt="MIT licence">](LICENSE)

Equipage is the parent component of the SocialGouv collaborative suite. A signed
organisation profile configures the tools of the suite, so that nobody types a
gateway address or a model name. Bridges between the tools go through open
contracts.

[Read the illustrated guide in French](https://socialgouv-opensource.github.io/equipage/)
for a walkthrough of the planned user journey and the architecture behind it.

## Status

The [contracts](crates/equipage-contract/) and [conformance vectors](conformance/vectors/)
are in development. The [decision records](docs/adr/README.md) describe the
planned core and host integrations.

## The family

Equipage integrates and configures three tools, each developed in its own
repository:

- [Alpaga](https://github.com/SocialGouv-OpenSource/alpaga), a Tchap/Matrix client;
- [Sepia](https://github.com/SocialGouv-OpenSource/sepia), an AI agent harness;
- [iterion](https://github.com/iterion-cloud/iterion), an AI workflow engine.

## Working on it

The tools are pinned by [devbox](https://github.com/jetify-com/devbox). Git is
the one exception: it stays the machine's own, 2.43 or later, because commit
signing depends on the machine's signing setup. Nothing else needs to be
installed.

```sh
devbox install
devbox run -- task          # list every command
devbox run -- task check    # the gate, the same command CI runs
```

The gate says pass or fail: any non-zero exit is a failure. Before a first
commit the guards read untracked files with
`devbox run -- task check UNTRACKED=1`; the variable is read after the task
name only, never from the environment.

## Rules

The rules for agents and contributors start in [AGENTS.md](AGENTS.md); the pages
read on demand live under [docs/agents/](docs/agents/).

## Licence

[MIT](LICENSE).
