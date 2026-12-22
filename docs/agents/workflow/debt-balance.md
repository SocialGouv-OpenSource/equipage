# Debt balance — a lot leaves less debt than it found

A lot closes having resorbed more debt than it created or revealed. A ticket
costs two minutes to open; closing it costs a later session the whole context
the finder already held. So the finder fixes, and a ticket is the exception.

A **lot** is one step of the delivery plan, carried on the board by its
`epic:` issue ([the board](board.md#epics)). That issue is the lot's
**anchor**.

## Decide at discovery

A finding outside the scope of the pull request gets one of four outcomes,
decided when it is found, in this order:

1. **Fixed in the pull request**: it is small and sits in code the change
   touches, or in the class the change fixes.
2. **Fixed in a sibling pull request, by the same session**, right after the
   landing, while the code is still the context the session holds. It goes
   through the whole lane like any change
   ([review and merge](review-and-merge.md)); it is simply small.
3. **Ticketed**: only when it needs the owner's arbitration, another surface,
   or a budget the session does not have.
4. **Dropped**, with one line of reason and its evidence in the pull request
   description. "Not worth it" is a reason only with the fact that makes it
   so: the command run, the output seen.

Two cases are not debt of this repository:

- **A defect in a host** is filed in that host, under its rules; Equipage
  keeps a tracking ticket
  ([host repositories](host-repositories.md#a-defect-found-in-a-host)).
- **An idea with no trigger** is not a ticket: one line,
  `not now — trigger: <event>`, in the body of its epic. It becomes a ticket
  when the trigger fires.

## Caused or revealed

Every follow-up ticket carries one of two labels:

| Label | The lot | Examples |
|---|---|---|
| `debt:caused` | made it | a residual its fix leaves; a guarantee whose test is ticketed instead of written; a side effect on another reader; a refusal shipped without its negative witness |
| `debt:revealed` | found it, older than itself | the sibling site of a class sweep; a review finding on code the change did not touch; a gap a live proof exposes |

Caused debt is the lot's own unfinished work. Revealed debt is information:
revealing stays welcome, and the remedy is fixing, never silence.

## What a follow-up ticket carries

What a cold session needs to start without deriving it again, which is what
the follow-up form of the repository asks for:

- **The defect, at `path/to/file:line`**: what is wrong, not what to do.
- **The test that must go red**: existing or to write, the one that fails
  while the defect is present. A follow-up with no red test in sight is not
  ready: say what observation would show the defect instead.
- **A size**: small (one site, under an hour), medium (several sites, or a
  new test harness), large (a design decision comes first).
- **Its label**, caused or revealed, and the change that caused or revealed
  it.
- **`Refs #<anchor>`** in its body, and a sub-issue link to the epic, so it
  shows on the board under its lot.

A ticket is public: [the public-repository rule](public-repository.md)
applies to every line of it, the defect's description included. A defect of
the trust chain that could be used before it is fixed is reported to the
owner first, not opened as a public ticket.

## The ledger

The anchor issue keeps the balance, in a section a session updates as it
goes:

- every follow-up opened, with its label and its state;
- the queue of sibling pull requests still to open;
- the count: caused open, revealed opened against revealed closed.

Each pull request description says what became of each finding: fixed here,
sibling pull request, ticket, or dropped with its reason
([what a pull request owes](review-and-merge.md#the-pull-request)).

A session that resumes work on a lot reads the ledger first. When a pull
request has just landed and the sibling queue is not empty, that queue comes
before the next main item.

## Closing a lot

The anchor issue goes to Done when both hold:

- **No open caused debt.** No `debt:caused` ticket the lot opened is still
  open, unless the owner accepted it by name as a reduced promise, recorded
  on the anchor.
- **At least as much revealed debt closed as opened.** Any `debt:revealed`
  ticket counts, those in the code the lot touched first.

When the budget runs out first, the owner decides: resorb now, accept, or
hand the rest to another lot. A lot never closes silently in debt, and a
session never closes a debt ticket to make the count come out: a ticket
closes with the commit that fixes it or with the reason it is dropped.

## Work in batches

Follow-ups that share a crate or a page form a batch: one session loads the
context once and closes several tickets. Order batches by how fresh the code
is in the session's context, then by what a batch unblocks.

## Measure

Per lot: a follow-up is a sub-issue of its anchor, so the parent selects the
lot's tickets.

```sh
gh issue list --label debt:caused --state open --limit 500 --json number,title,parent \
  --jq '.[] | select(.parent.number == <anchor>) | "#\(.number) \(.title)"'
gh issue list --label debt:revealed --state all --limit 500 --json number,state,parent \
  --jq '.[] | select(.parent.number == <anchor>) | "#\(.number) \(.state)"'
```

The first must print nothing for a lot to close. The second, read with the
anchor's ledger, gives revealed opened against revealed closed. Keep
`--limit` above the number of tickets that carry the label
([why](board.md#adding-a-ticket)).
