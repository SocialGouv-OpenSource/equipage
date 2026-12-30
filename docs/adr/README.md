# Decision records

Each record fixes one decision of Equipage: its context, the options
weighed, the decision, its consequences and how it is verified. A record
says its status on its first lines.

| Record | Status | Read it when |
|---|---|---|
| [0001](0001-shape-and-scope.md) | Accepted | You need the shape of Equipage: open contracts and their one owner, the core without I/O, the binary, the crates, the first slice and the delivery graph. |
| [0002](0002-trust-chain-and-signed-envelope.md) | Accepted | You touch what is signed or verified: the envelope, signers and counting, the chain, freshness, the vectors of verification, the codes. |
| [0003](0003-organisation-profile-and-resolved-view.md) | Accepted | You touch the profile, the resolved view, the endpoint, `admit()` or consent. |
| [0004](0004-one-key-per-tool.md) | Accepted | You touch how a tool holds its key and binds it to a destination. |
| [0005](0005-threat-model.md) | Accepted | You weigh an adversary, an input a caller must not select, or a residual risk. |
| [0006](0006-shared-state-protocol.md) | Accepted | You touch the shared state: its location, the generation file, reading, publishing, continuity. |
| [0007](0007-conformance-vectors-and-the-tools-of-lot-1.md) | Accepted | You write, hold or judge a conformance vector in lot 1, or a tool or guard of that lot; its [traceability annex](0007-annex-traceability.md) maps every line of 0001 to 0006 to a ticket. |
| [0008](0008-alpaga-the-front-door.md) | Accepted | You design how a user reaches the suite's tools from Alpaga: the front door, the handoff to Sepia and its tab, the hosted workflow instance of the second slice. |
| [0009](0009-installing-alpaga-the-entry-point.md) | Proposed | You design how a user goes from installing Alpaga to a configured suite: the signed file at an address, the installation of Sepia, a key issued to each tool. |
