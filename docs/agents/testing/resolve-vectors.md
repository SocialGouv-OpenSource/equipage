# Endpoints and effort tables: the cases, the traps

The vectors of `endpoint.canonical` and `endpoint.equal`, and the table
`conformance/hosts/<host>/efforts.json` of each host (#58). They hold record
0003, rules 19 to 22 and 28 to 30, and the destination of record 0004. Nothing
here is signed: a vector is an address and its answer, about 1 000 bytes with
its line in the index.

## Where a case stands

| Group | What it proves |
|---|---|
| `endpoint.canonical/accepted/` | The three strings of each form the constructor normalises, and what it leaves alone: `/v1` inside the path, `/v10`, `/V1` and `/gateway-v1` at its end, a dot that begins a segment, a label that begins with a digit |
| `endpoint.canonical/bounds/` | The value on each bound: ports 1 and 65535, a label of 63 bytes, a host of 253, an input of 1 024 |
| `endpoint.canonical/refused/` | One fault each. The name begins with the part at fault: `scheme-`, `host-`, `port-`, `path-`, `v1-`, `input-`; five say their own: no input, a space first, a line feed last, nothing after the scheme, user information |
| `endpoint.equal/same/`, `other/` | The path counts, and so does the port; neither a prefix, a sub-domain nor the end of a name is enough |
| `endpoint.equal/typed/` | What the constructor makes of an address typed by hand, `b`, beside the destination of a profile (record 0004, rule 9). Refused, it is no destination of a profile; that the host then asks for a new key is the witness of the host |
| `endpoint.equal/refused/` | The answer names the address refused, here the first |

**Neither operation runs through the binary.** No host hands an address to the
core: a faulty root reaches the binary through a profile, in the vectors of
`verify/bundle`.

## Which wrong core a case is for

A case is here because one plausible program fails it and passes its
neighbours. Some are easy to take for doubles:

- `refused/line-feed-last`: a pattern whose `$` also matches before a final
  line feed.
- `refused/port-sign`, `port-letter-last`: one integer parser takes `+8443` and
  leading zeros, another stops at the first letter.
- `refused/path-query-empty`, `path-fragment-empty`: a URL parser answers no
  query for a final `?`.
- `refused/host-digit-not-ascii`, `port-digit-not-ascii`,
  `path-digit-not-ascii`, `host-not-ascii`, `path-not-ascii`: `\d` and `\w` take other scripts in many pattern engines.
- `refused/v1-three-times`: a check written for `/v1/v1` alone.
- `refused/input-1025`: its root has 1 024 bytes, so a core that bounds the
  root accepts it. The bound is the input's (open point O1).
- `refused/host-last-label-of-digits`: a core that refuses IPv4 literals alone
  accepts it.
- `accepted/slash-alone` and `accepted/no-path`: a URL parser writes a final
  slash there.
- `accepted/v1-slash`: the slash goes before the `v1`; a core that looks for
  `v1` first leaves it.
- `typed/host-capital`: a comparison of two parsed URLs puts the host in small
  letters.
- `other/path-above` and `other/name-ending-in-the-other` change `a`, the
  others change `b`: a comparison by prefix or by suffix may look one way only.

## Traps

- **Nothing in lot 1 judges an answer.** The schemas hold the shape of the three
  strings, not that they are those of the input. The answers were written by
  hand and compared with two models written apart, one by patterns, one a
  character at a time. Each mutation entry was run on both, and `reddens` is
  what both gave. Do the same for a case you add.
- **The public guard reads every host.** An address literal stands in a
  documentation range. `example` and `llm.example.1` are the two hosts the
  allow-list takes for these vectors, and no other: a last label that holds a
  digit or a dash is a row of `scalars/host.json`, where no scheme stands before
  it. An empty host is written `https://`.
- **`bound` measures a whole string.** The input has one; the host and the label
  inside it do not, so `bounds/host-253` names no constant.
- **Two refused addresses at once** have no answer in the records: which one is
  named is not written. Write no such vector.

## What the lint compares in an answer

An answer states values it derives from the generation it read, and a vector
declares only the digest of the bundle. Lint rule 8 (`answers.rs`) computes the
others again:

| Where | What it must be |
|---|---|
| `position`, beside each `bundle_sha384`, steps and entries of a list included | The three versions and the three digests of the documents of that bundle |
| A record answered by `state/verdict` or `admit` | The record of the input, but for `binding`, `bundle_sha384` and `valid_until`: its position is what the tool applied, not what was read (record 0002, rule 5.7) |
| `profile` and each `slug` of a resolved view | The pair and the digest of the profile; the slug of the organisation and the resource |
| The `root` of a record answered, of the entry of an admission and of a consent asked | The root the build pins |

So a document signed again turns red every answer that still gives its former
digest: write the value the finding names. Nothing compares the rest of what an
operation makes of a document: the names, the resources, the catalogue and the
validity of a view, the dates of a record an apply answers. They rest on the
second model.

## The effort tables

One row for each effort of the vocabulary: `sends`, the word of the host, or
`refused`, the code the host shows. `absent` is a role that recommends none. No
operation runs a table: the adapter of the host is tested against it.

Read the values in the source of the host, at the revision you name in the pull
request: the list its configuration command accepts for Alpaga's digest, the
thinking levels for Sepia. A host that changes what it accepts changes its table
in a reviewed commit (record 0003, rule 30).
