# Testing — how a change is proven

| Leaf | Read it when |
|---|---|
| [testing.md](testing.md) | Adding or changing a test, choosing between the deterministic and the live layer, mutating a fix, running the gate, isolating a test from the machine, meeting a test that fails now and then. |
| [openssl-measure.md](openssl-measure.md) | Calling `openssl` from a tool or a test: the measured key forms, encodings, sizes, exit statuses and outputs that tell a failed verification from a tool error, deterministic signing, the context, the timings. |
| [conformance-vectors.md](conformance-vectors.md) | Adding a vector, a scalar table or a schema under `conformance/` or the contract crate, meeting a finding of `conformance:check`, regenerating the index, mutating the conformance crate. |

How the proof reaches a pull request is in
[review and merge](../workflow/review-and-merge.md#the-pull-request).
