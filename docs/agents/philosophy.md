# Philosophy — the pillars, long form

[AGENTS.md](../../AGENTS.md) gives each pillar one line; this page says what
each asks. Read it before arguing with a rule. The first pillar is the
owner's; the five after it are candidates.

## 1. Durable, modular, reliable first

The owner's, set on 2026-12-26. Every choice ranks its options by what lasts:

- **Durability.** Prefer what the next host, the next major of a format and
  the next release extend without rewriting. A data contract stays stable
  and carries no logic; behaviour lives where it can change without
  breaking a consumer: a contract crate holds wire forms, the core the code
  that builds and checks them.
- **Modularity — the Nth-variant test**, as iterion writes it: a new
  capability implements an existing seam; if the next variant would need an
  `if`, build the seam first. Here the seam is the contract and the host
  adapter (pillar 4).
- **Reliability.** A fact over a guess, a refusal over a silent fallback, a
  test seen red over a test believed. Speed never buys it back.

An arbitration put to the owner names, for each option, what it costs later:
what it freezes, and what it makes harder to extend. The recommendation is
the most durable option the present needs. When a cheaper option wins today,
say what would make it change, and how it extends.

## The candidate pillars

These five await the owner's arbitration. Until then they guide a choice and
settle no dispute: when one of them decides a design, say so in the pull
request.

2. **The signed profile is the only authority.** A host is configured from
   it, never from a value written in this code
   ([where values live](workflow/public-repository.md#where-these-values-live)).
3. **Refuse rather than guess.** An explicit error, never a silent fallback
   ([blocking code](workflow/adversarial-review-loop.md#blocking-code-here)).
4. **The contract is the seam.** A new host is a new adapter, never an
   `if host ==`
   ([the adapter](workflow/host-repositories.md#what-equipage-may-do-to-a-host)).
5. **Hosts stay usable without Equipage, the others without Alpaga**: a
   host that never imports a profile works as it did, and no host but Alpaga
   needs Alpaga, the front door of the suite, to work
   ([the adapter](workflow/host-repositories.md#what-equipage-may-do-to-a-host);
   [decision record 0008](../adr/0008-alpaga-the-front-door.md), rule 1.5).
6. **Public by construction.** What belongs to one organisation is data,
   kept outside this repository
   ([the rule](workflow/public-repository.md)).
