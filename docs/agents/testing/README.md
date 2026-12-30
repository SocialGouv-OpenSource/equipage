# Testing — how a change is proven

| Leaf | Read it when |
|---|---|
| [testing.md](testing.md) | Adding or changing a test, choosing between the deterministic and the live layer, mutating a fix, running the gate, isolating a test, meeting a flaky one. |
| [openssl-measure.md](openssl-measure.md) | Calling `openssl` from a tool or a test: key forms, sizes, exit statuses, outputs, a failed verification told from a tool error, deterministic signing, timings. |
| [test-keys.md](test-keys.md) | Adding or using a test key, a control, a triple or the golden envelope under `conformance/keys/test/`, meeting a finding or an exit 2 of `conformance:crypto`. |
| [corpora.md](corpora.md) | Copying, refreshing or reading a foreign test corpus under `conformance/corpora/`, its source record or its mapping, meeting a finding or an exit 2 of `conformance:corpora`. |
| [recipes.md](recipes.md) | Writing a template or recipe, or reading lint rules 4, 7 and 8. |
| [recipe-storage.md](recipe-storage.md) | Changing the generator plan, regenerating segments, reviewing ownership or recovering a failed application. |
| [state-trees.md](state-trees.md) | Writing a generation recipe (`generation/1`), a seed and its edit, or a state vector's tree; a finding of lint rule 4, 7, 8 or 9 on a generation, a seed, a tree, a digest source or siblings. |
| [state-vectors.md](state-vectors.md) | Writing or reviewing a vector of an import, a verdict or an apply: the dated documents of `org-a`, what a mutation entry may claim, two faults at once, a file at its bound. |
| [state-list.md](state-list.md) | Writing a vector of `state/list` (`org list`). |
| [admission-vectors.md](admission-vectors.md) | Writing or reviewing a vector of `admit` or `consent.cover`, or one that hands an applied record of another root, of a later format or with a fault. |
| [verify-vectors.md](verify-vectors.md) | Writing or reviewing a vector of `verify`: its documents, its groups, its traps. |
| [conformance-vectors.md](conformance-vectors.md) | Adding a vector, a scalar table or a schema under `conformance/` or the contract crate, meeting a finding of `conformance:check`, regenerating the index, mutating the conformance crate. |
| [wire-documents.md](wire-documents.md) | Adding a wire type, a wire fixture or a contract schema an answer carries, writing a refusal's detail, carrying an applied record in a vector, meeting the NEVER check of `tests/schemas.rs`. |

How the proof reaches a pull request is in
[review and merge](../workflow/review-and-merge.md#the-pull-request).
