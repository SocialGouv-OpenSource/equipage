<!--
This repository is public: nothing internal in this text (no internal hostname,
identity realm, team, model list, private repository or machine path) and no
personal data of a user or a colleague.
-->

## What and why

Closes #

## Gate

<!-- The command run, whole, on the last commit of this branch, and its exit code. -->

- Command: `devbox run -- task check`
- Exit code:

## Mutation

<!--
What was mutated in the code (not in the test) and which test went red on its
own assertion; or "not verified by mutation" with the reason.
-->

## Review rounds

<!--
The local adversarial rounds run on this change. A contract or trust-chain
change reviewed by one model family only says "reviewed by one family only".
-->

- Rounds:
- Model:
- Another model family reviewed:

## Review findings

<!-- One line per finding: fixed (commit), dismissed (reason and proof), or deferred (follow-up issue). -->

## Public-repository check

<!-- `devbox run -- task publish:check TEXT=<file holding this text>`: it judges the commits this branch publishes and this text. -->

- [ ] `publish:check` run on the commits of this branch, exit code:
- [ ] `publish:check` run on this text (`TEXT=`), exit code:

## Not proven

<!-- A live target that did not run is written "not re-proven" with what is missing; "nothing" when everything was proven. -->
