# Equipage

Parent component of the SocialGouv collaborative suite; the instructions every agent harness shares are imported here:

@AGENTS.md

## Claude Code only

Repository skills live under `.agents/skills/`. Claude Code looks for project
skills under `.claude/skills/`, which is git-ignored here, so it does not find
them by itself: read the file named, at the moment named.

- Before any cryptography choice or review (algorithms, keys, signatures,
  certificates, TLS, hashes, tokens, randomness), read
  [.agents/skills/pq-crypto/SKILL.md](.agents/skills/pq-crypto/SKILL.md).
- Before a push, read
  [.agents/skills/adversarial-review-loop/SKILL.md](.agents/skills/adversarial-review-loop/SKILL.md).
