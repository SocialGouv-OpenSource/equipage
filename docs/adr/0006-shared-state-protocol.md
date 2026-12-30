# 0006 — Shared state protocol

Status: Accepted by the owner on 2026-12-23, as written: what this record marks as proposed is accepted with it. Amended on 2026-12-23: section 6 point 5 and one open question, by the owner's answers on #42. Amended on 2026-12-24: section 7 and section 13, by the owner's answers B1 and B2 on #78, recorded in decision record 0007; section 3 and the Verification row "Strict file", by the owner's answers R6 and R3 on #85, recorded in decision record 0007. Amended on 2026-12-26: section 6 point 5, section 10, section 13 and the open item on the bound of the descriptor, by the owner's answers on #51, recorded in decision record 0007. Amended on 2026-12-26: section 6 point 5, by the owner's answer on the plan of #52, recorded in decision record 0007. Amended on 2026-12-27: section 3 point 2 and section 6 point 4, by the owner's answer on the plan of #142, recorded in decision record 0007. Amended on 2026-12-28: section 7, by the owner's answers on the plan of #144, recorded in decision record 0007. Amended on 2026-12-29: section 2 point 2, section 3 points 2 and 6, section 7, section 10 and section 13, by the owner's answers R1, R7, R8 and O3 on the plan of #60, recorded in decision record 0007. Amended on 2026-12-29: section 7, by the owner's answer on the review of #60, recorded in decision record 0007. Amended on 2026-12-30: section 7, the inputs of a publication, by the owner's acceptance of decision record 0009 on #164. Amended on 2026-12-30: section 6 (points 7 and 8), section 10 and section 13, by the owner's answers on #173, recorded in decision record 0007.

This record fixes how the verified bundle of an organisation and the trust
state that goes with it are kept on a workstation, so that two processes of
different versions read and write them without losing, tearing or silently
replacing anything. MUST and MUST NOT are used as decision record 0001 uses
them.

## Context

Decision record 0001 gives one code two delivery forms: the core linked in
Alpaga's engine, and the binary `equipage` that Sepia pins and starts. Both
reach the state through `equipage-host-std`, at two versions that move apart
whenever one host updates before the other. The same directory is therefore
written by **two processes of different versions**, and nothing resident
arbitrates between them: there is no daemon.

The designs that preceded the plan kept this state in three places (one file
per user, a private directory of Alpaga, a floor file per organisation) and a
fourth copy in Sepia's own registry. The reviews named the defect: two
imports and two rollback memories for "one profile configures both tools";
"one writer with compare-and-swap" stated with no file format, no lock, no
rule for the pair bundle plus trust state, no migration and no recovery; and
files readable and writable by every process of the user presented as if
they isolated anything. The approved plan answers with one protocol, which
this record writes down. What a process of the same user can do to this
directory is not answered here: it is
[decision record 0005](0005-threat-model.md).

### Precedents in a host

Sepia already runs an inter-process protocol on files that two programs
write. Read on 2026-12-22 in a checkout of its default branch, 14 commits
after tag `v0.1.0-preview.2`, where the two files cited do not differ from
that tag; to be read again at the tag Sepia ships before lot 4 ([hosts](../agents/workflow/host-repositories.md#reading-host-source)).

| Where | What it does | Taken here |
| --- | --- | --- |
| `extensions/shared/pi-lock.ts` of Sepia | A waiter gives up after a bounded wait (`WAIT_MS`, 30 s) with an explicit refusal, `ELOCKED` | A bounded wait that ends in an explicit refusal |
| `extensions/shared/profiles.ts` of Sepia, `changeProfiles` | Under the lock the file is read again and the change is applied to what it holds then; a file of a newer version is never written (refusal `newer`); the write is a draft created new with mode 0600, written whole and flushed, then renamed over the file | All three |
| `teardown` in `src-tauri/src/matrix.rs` of Alpaga (default branch, 57 commits after tag `v0.4.15`) | Signing out removes the account's store directory | The reason this state cannot live in an account store: signing out would erase the memory that refuses a rollback |

A precedent is cited for what it does right. Where this protocol chooses
otherwise, the options below give the reason, which is a property of
Equipage's case: it writes both sides of its lock, and what it stores is a
trust state.

### Facts looked up

All read on 2026-12-22. A source whose host is not on the allow-list of this
repository is cited by name and section.

| Fact | Source |
| --- | --- |
| When the new name exists, the directory entry "shall remain visible to other threads throughout the renaming operation" and refers "either to the file referred to by new or old before the operation began". When a process has the replaced file open, "the removal of the file contents shall be postponed until all references to the file are closed" | POSIX.1-2024 (IEEE Std 1003.1-2024, Base Specifications Issue 8), System Interfaces, `rename()` |
| "If newpath already exists, it will be atomically replaced, so that there is no point at which another process attempting to access newpath will find it missing." It fails with `EXDEV` when the two names "are not on the same mounted filesystem" | Linux man-pages 6.20, rename(2) |
| "Calling fsync() does not necessarily ensure that the entry in the directory containing the file has also reached disk. For that an explicit fsync() on a file descriptor for the directory is also needed." The call "blocks until the device reports that the transfer has completed" | Linux man-pages 6.20, fsync(2) |
| A lock made by `flock()` is "associated with an open file description" and is released by an explicit unlock or "when all such file descriptors have been closed"; it places "advisory locks only"; descriptors duplicated by `fork` or `dup` "refer to the same lock", while two descriptors a process got by opening the file twice "are treated independently", so that one "may be denied by a lock that the calling process has already placed via another file descriptor"; on Linux there is "no interaction" between `flock()` locks and `fcntl` locks; "Since Linux 2.6.12, NFS clients support flock() locks by emulating them as fcntl(2) byte-range locks on the entire file" | Linux man-pages 6.20, flock(2) |
| At process termination all file descriptors "open in the calling process shall be closed" | POSIX.1-2024, System Interfaces, `_exit()` |
| `File::lock` and `File::try_lock` are stable since Rust 1.89.0; they correspond to `flock` with `LOCK_EX` on Unix and to `LockFileEx` with `LOCKFILE_EXCLUSIVE_LOCK` on Windows; the lock "may be advisory or mandatory" and "will be released when this file (along with any other file descriptors/handles duplicated or inherited from it) is closed" | [Rust standard library, `std::fs::File`](https://doc.rust-lang.org/std/fs/struct.File.html) |
| `File::sync_all` "attempts to sync all OS-internal file content and metadata to disk"; the page says nothing of a directory | same page |
| `std::fs::rename` corresponds to `rename` on Unix and to `MoveFileExW`, with a fallback, on Windows; it "will not work if the new name is on a different mount point" | [Rust standard library, `std::fs::rename`](https://doc.rust-lang.org/std/fs/fn.rename.html) |
| On Unix, the open of a file adds `O_CLOEXEC` to the flags of every `OpenOptions`: a handle is not inherited by a program the process starts | [source of the Rust standard library](https://github.com/rust-lang/rust/blob/master/library/std/src/sys/fs/unix.rs), `File::open_c`, default branch |
| `OpenOptions::create_new` is atomic and allows no file at the target, "also no (dangling) symlink" | [Rust standard library, `std::fs::OpenOptions`](https://doc.rust-lang.org/std/fs/struct.OpenOptions.html) |
| `std::fs::Dir`, whose `open_file` and `open_dir` open relative to a directory handle, is "a nightly-only experimental API" (feature `dirfd`): the stable standard library has no such open | [Rust standard library, `std::fs::Dir`](https://doc.rust-lang.org/std/fs/struct.Dir.html) |
| `$XDG_STATE_HOME` is "the base directory relative to which user-specific state files should be stored"; unset or empty, "a default equal to `$HOME`/.local/state should be used"; a relative path is "invalid" and ignored; a missing directory is created "with permission `0700`", and the permissions of an existing one "should not be changed" | XDG Base Directory Specification, version 0.8 (8 May 2021), sections 3 "Environment variables", 2 "Basics" and 4 "Referencing this specification" |
| `FOLDERID_LocalAppData` is a per-user folder whose default path is `%LOCALAPPDATA%` | [Microsoft Learn, KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid) |
| An exclusive `LockFileEx` lock "denies all other processes both read and write access to the specified region"; a lock left by a process that ended is unlocked by the system, after a time that "depends upon available system resources" | [Microsoft Learn, LockFileEx](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-lockfileex) |
| Base64 with the URL and filename safe alphabet, and when padding is omitted | [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648.html), sections 5 and 3.2 |

Not verified:

- that a file and its directory, both flushed, survive a **power loss** as
  the last generation published: POSIX says what concurrent observers see,
  not what a crash leaves, and no test here cuts the power;
- that `File::sync_all` on a handle opened on a directory is the directory
  flush of fsync(2): the Rust page does not say so, lot 2 proves it with a
  system-call trace;
- that the toolchain a release is built with opens the lock file
  close-on-exec on every target: the source was read on its default branch
  only, and section 5 makes it a witnessed requirement;
- atomic replacement on Windows: the page of `MoveFileExW` on Microsoft Learn
  says nothing of atomicity;
- the per-user application support directory of macOS and the durability of
  a flush there: the vendor's page did not render;
- locking on a network file system beyond the sentence quoted above.

## Options considered

### Where the state lives

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| A. Each tool keeps its own copy and its own floor | No shared directory, no lock between programs, nothing to agree on with a host | Two imports, and two memories that disagree | Alpaga accepts version 13 of a profile that retires a gateway host; Sepia, never told, still accepts version 12 by e-mail attachment the week after |
| B. The operating system's secret store or registry | A store that already exists | The state is not a secret; the stores differ on every platform; decision record 0004 keeps Equipage out of every secret store | The binary would link a secret-store client, which decision record 0001 forbids |
| **C. One directory per user, kept per root and per organisation (chosen)** | One import serves both tools; one memory; pilot and production never mix | A protocol to write, and two versions to keep compatible | The user imports once in Alpaga; at its next start Sepia sees by a local read that something newer than what it applied is there |

### What is published

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| A. Two files, the bundle and the trust state, each renamed in turn | The bundle stays a plain file any tool can inspect | No instant at which both change: an interruption between the two renames leaves a bundle with the trust state of another | Power is cut after the bundle is renamed: the next reader pairs version 13 with the floor of version 12, or the reverse |
| B. A directory per generation and a pointer renamed last | Whole generations; history kept | Three kinds of leftover to collect (directories never pointed at, old generations, a pointer to a collected directory), and a reader that follows the pointer while a collector runs | The older binary collects a generation the newer core is still reading |
| **C. One file holding both, replaced by one rename (chosen)** | A reader sees the previous generation or the next, never a mix; one leftover to clean, one name to protect | The bundle is carried encoded inside the file: about a third larger, and not inspectable without decoding | The reader that opens the file during a publication gets the old generation whole |

### The lock

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| A. No lock: each writer renames, the last one wins | Nothing to wait for | The decision is taken on a state another writer has replaced meanwhile | Two imports start on version 11: one publishes 13, the other, which compared 12 with 11, publishes 12 over it. A rollback nobody refused |
| B. A lock folder taken over when it is too old | Works wherever `mkdir` is atomic; visible with `ls`; the choice left when the other side of the lock is a program one does not write | Rests on a clock and on a bound every holder must stay under. Equipage writes both sides of its lock and needs neither | An import paused past the bound: for a trust state, a takeover decided on an age costs a floor |
| C. A lock file that names its holder's process | No clock involved | A process identifier means nothing across process-identifier namespaces, and is reused | A confined runtime that gives the binary its own namespace: the identifier it writes names another process, or none, outside. Whether a host's confined runtime does so is not verified |
| **D. An advisory lock of the kernel on a permanent file (chosen)** | Released by the kernel, with no age, no heartbeat and no takeover, under the condition of section 5, point 5 | A file system that cannot lock is refused; the lock is invisible to `ls`; a holder that is alive and stuck blocks until it ends, and so does a process that kept a descriptor of the lock | The binary is killed in the middle of a publication: the next writer takes the lock at once, and its publication removes the orphan |

### Two versions on one format

| Option | What it wins | What it loses | One concrete case |
| --- | --- | --- | --- |
| A. A tolerant reader: read what is known, ignore the rest, rewrite | A lagging tool keeps working | A floor it does not know is a floor it drops at its next write | Format 2 adds a floor per root; the older binary imports a bundle and writes format 1 back without it |
| B. Migrate when read, or at start-up | Every file is soon in the newest format | A read that writes; the first tool updated locks the other one out at once, with no import by anyone | Alpaga updates on Monday and rewrites the file at start-up; Sepia cannot read it on Tuesday |
| **C. Refuse what is not known, move the format forward only when a publication happens anyway, read one format ahead (chosen)** | No information is ever dropped; a format change spans two releases, so a tool one release behind keeps reading | A tool further behind is shut out until it updates, and says so; a format change costs two releases | Sepia pins a binary one release old: it still reads what Alpaga wrote, and refuses to import over it with a message that names the update |

## Decision

### 1. Vocabulary and scope

1. A **generation** is what one publication makes current for one
   organisation under one root: the exact bytes of the signed bundle that
   was verified, and the trust state the core returned for it. Bundle and
   trust state are never published apart.
2. The **shared state** is the set of generations of one user, in one
   directory, on platforms that have such a directory.
3. Every access goes through `equipage-host-std`, in process for Alpaga and
   through the binary for Sepia, with one exception: the light read of
   section 6, point 6. A host MUST NOT write below the state directory by
   its own code.
4. A **publication** makes a generation current. It configures nothing: each
   tool applies a generation afterwards, with its own writers, its own key
   and its own record of consent. An interruption between the publication
   and a tool's own writes leaves that tool behind the shared state, which is
   an ordinary state (section 10), not a failure to repair here.

### 2. Location and layout

1. The base directory comes from the platform's standard directories, never
   from an argument:

   | Platform family | Base directory | Shared between tools | First slice |
   | --- | --- | --- | --- |
   | Linux and the desktops that follow the XDG specification | `$XDG_STATE_HOME` when it is set, not empty and absolute; otherwise `$HOME/.local/state` | Yes | Built |
   | macOS | The user's application support directory | Yes, outside an application sandbox (not verified) | Not built: the record of that platform decides it |
   | Windows | `%LOCALAPPDATA%` (`FOLDERID_LocalAppData`, not the roaming folder) | Yes | Not built: same |
   | Android, iOS | A root private to the application, supplied by the host | No | Not built: section 12 |

2. When no base directory can be determined (`$HOME` unset, empty or
   relative with no valid `$XDG_STATE_HOME`), the answer is
   `state_dir_unavailable`. No other location is tried.

   *Amended on 2026-12-29 by the owner's answer R8 on the plan of #60,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A base that is determined and does not exist is not
   this case: a read answers `absent` (section 6, point 2) and a
   publication creates it (section 7, step 2). `$HOME` itself is the
   exception, for a publication alone: when the base comes from `$HOME`
   and `$HOME` does not exist, the answer is `state_dir_unavailable`.
3. Below the base directory:

   ```
   equipage/
     roots/
       <root>/
         lock
         orgs/
           <org-id>/
             generation.json
             generation.json.tmp     only while a writer holds the lock
   ```

   `<root>` is the fingerprint of the pinned root, as decision record 0002
   defines and renders it: one fixed string of lowercase hexadecimal digits.
   `<org-id>` is the organisation identifier of the delegation.
4. Before a path is built, the state layer checks the organisation
   identifier itself, whatever its caller checked, against the grammar of
   decision record 0003: 1 to 63 bytes, small letters, digits and dashes, no
   dash first or last, no dot. Anything else is refused and no path is
   built. No capital, so that a file system that ignores case cannot merge
   two organisations.
5. A build opens the directory of its own pinned root and no other. A
   generation is never copied, moved or read across roots: a pilot root and a
   production root keep two states that never meet.
6. No other name is created below `equipage/`. A name this section does not
   list is left alone: never read, never removed.

### 3. The generation file, format 1

`generation.json` is one JSON object, in UTF-8 without a byte-order mark, of
262 144 bytes at most. A bundle is bounded at 131 072 bytes by decision
record 0002 (rule 1.11): a rule of the core, the same for an import through
the binary and for one made in process.

| Member | Type | Value |
| --- | --- | --- |
| `state_format` | integer | `1` |
| `root` | string | The name of the `<root>` directory that holds the file |
| `org` | string | The name of the `<org-id>` directory that holds the file |
| `bundle` | string | The exact bytes of the bundle, in base64 with the URL and filename safe alphabet, without padding |
| `bundle_sha384` | string | SHA-384 of those bytes, 96 lowercase hexadecimal digits: an integrity check of this file and the hint of the light read (section 6), not an identity |
| `trust` | object | The trust state of this organisation under this root. Its members belong to decision record 0002 |
| `writer` | string | Name and version of the crate that wrote the file, 64 bytes at most. For a diagnostic only: no decision reads it |

1. A reader takes `state_format` first. A format outside its read set is
   `state_format_unsupported` (section 9), whatever else the file holds.
2. Under a format it reads, the file is `state_corrupt` when: it is not one
   JSON object; a member is missing, duplicated, unknown or of the wrong
   type; `root` or `org` differs from the directory that holds the file;
   `bundle` does not decode; the digest of the decoded bytes differs from
   `bundle_sha384`; or the core finds that `trust` does not describe this
   bundle.

   *Amended on 2026-12-24 by the owner's answer R6, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The base64 of `bundle` is as strict as decision
   record 0002, rule 1.3: a padding character, white space, a line break, a
   character outside the alphabet, or a last character whose unused bits
   are not zero is a `bundle` that does not decode.

   *Amended on 2026-12-24 by the owner's answer R3, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A file whose string or member name holds an escape
   that decodes to a surrogate not part of a pair is refused as the row of
   decision record 0003, rule 9 refuses such a JSON text: it is
   `state_corrupt`.

   *Amended on 2026-12-27 by the owner's answer on the plan of #142,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The checks of this point run in two groups. First,
   those that read the file alone: it is one JSON object; its members,
   their names, types and values; `root` and `org` against the
   directories; `bundle` decodes; the digest of the decoded bytes. Then,
   after the bundle is authenticated (section 6, point 4), the comparison
   of `trust` with what the core computes from that authenticated bundle.
   A refusal of the first group is `state_corrupt` before any byte of the
   bundle is interpreted.

   *Amended on 2026-12-29 by the owner's answer R1 on the plan of #60,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* The second group compares one thing more, once the
   bundle is authenticated: the organisation its delegation names is the
   one of the directory the reader selected. A difference is
   `state_corrupt`. A generation copied under the directory of another
   organisation, its `org` rewritten, is refused this way.
3. There is no member a reader may ignore. Any change to the members of the
   file, the members of `trust` included, is a new format.
4. The **identity** of a generation is its position, the six members of
   `trust` (decision record 0002, rule 5.3): three versions and the digests
   of the three payloads. Two generations are the same when their positions
   are equal member for member, whatever the bytes of their envelopes:
   signatures are re-made and entries reordered without changing what was
   signed, and there is no second identity. `bundle_sha384` detects a
   damaged file (point 2) and tells the light read that the bytes changed;
   no comparison between two generations reads it. SHA-384 is an identifier
   here, not an authentication: the authority is the signature inside the
   bundle. Digests are computed by the core, the only crate that names a
   cryptographic library.
5. The format version is independent of the profile schema, of the envelope
   and of every contract: a new profile schema changes no byte of this
   format, and a new state format changes no signed document.
6. Every later format keeps: the file name; a JSON object; the integer
   member `state_format`; the layout of section 2; the lock file, its path
   and its scope (section 5); and the temporary name. A format changes what
   a generation file holds, never how two writers exclude each other: a
   writer that knows only an older format, or finds no file at all, still
   takes the same lock on the same file. A file that is not a JSON object,
   or whose `state_format` is absent or is not an integer, is
   `state_corrupt`, since no reader could tell which format refused it.

   *Amended on 2026-12-29 by the owner's answer R7 on the plan of #60,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* `state_format` is an integer when it is written in
   decimal digits, without fraction or exponent. Any other spelling of a
   number, `1.0` and `1e0` among them, is `state_corrupt`. The rule judges
   how the number is written, as decision record 0003, rule 10 does for a
   signed document, but does not take the range of that rule: `0` is an
   integer, so a format, and stays `state_format_unsupported` (point 1).

### 4. Permissions

1. Directories are created with mode 0700, files with mode 0600. An existing
   directory or file is never given new permissions.
2. **Checks are made on handles, never on paths.** The base directory is
   opened once. Each directory from `equipage/` down to the one used is
   then opened relative to the checked handle of its parent, by its one
   name, without following a link, and is checked on its own handle before
   anything is opened below it: it MUST be a directory, owned by the
   effective user, with no write permission for the group or for others.
   The files `lock`, `generation.json` and `generation.json.tmp` are opened
   relative to the checked handle of their directory, without following a
   link, and MUST be regular files under the same two conditions, read
   from the handle that is then read, written or locked. The file judged
   is the file used, and the directory judged is the one it was found in.
3. A failure is `state_dir_untrusted`: nothing is read, nothing is written,
   nothing is repaired. A directory another user can write is refused, not
   corrected.
4. **The base directory is judged too**, on its handle: a base that is not
   a directory owned by the effective user, or that the group or others
   can write, is `state_dir_untrusted`. The specification that defines the
   base leaves an existing one the permissions it has, and so does this
   protocol: it refuses, it does not correct. Whoever can write the base
   can move `equipage/` away and put another in its place between two
   writers, and no check made below the base can see it. What lies above
   the base is not judged (open, Consequences).

   What a handle closes, and what it does not. A directory renamed after
   its handle is open is still the directory that handle refers to, so a
   writer never ends in a tree it did not check. Two writers can still be
   separated: one that opened `equipage/` before a rename and one that
   opened the directory put in its place take two different lock files,
   and both publish, each in its own tree. Neither can refuse: each sees a
   correct tree. Once the base is the user's alone, only another process
   of the same user can do this. It is a limit of this protocol, stated
   here once: decision record 0005 carries it (T5, T6, risk R14).
5. These checks answer another user of the workstation (T7 of decision
   record 0005) and nobody else: section 14.

### 5. The lock

1. The lock is an exclusive advisory lock of the operating system
   (`File::lock` and `File::try_lock` of the Rust standard library: `flock`
   on Unix) on the file `roots/<root>/lock`. The file is empty, created once
   when absent, and its content, its size and its times mean nothing. The
   lock is never taken on `generation.json` itself: where the system's lock
   is mandatory, it would stop the readers of section 6.
2. Its scope is every organisation under that root: a publication for any of
   them holds it. Readers do not take it (section 6).
3. The lock file is never removed, renamed or replaced, by any operation, in
   any state. Two processes that lock two different files exclude nothing.
4. A writer tries for 10 seconds, then answers `state_locked`: it has
   changed no generation and no temporary file, and may leave the empty
   artefacts section 7 enumerates. The cadence of the tries is free. A
   file system that cannot grant the lock is `state_lock_unsupported`. No
   writer ever proceeds without the lock.
5. **No lock is judged stale, and none is broken.** The lock belongs to the
   open file description behind the holder's handle. The system releases
   it when the holder unlocks, or when every descriptor that refers to
   that description is closed: at the end of the holder's process when no
   other process holds such a descriptor, and otherwise only when the last
   of them closes. A descriptor that a child inherited by `fork` refers to
   the same lock and outlives its parent; point 9 constrains that. A lock
   file that is present says nothing about a holder. No age, no process
   identifier and no heartbeat is read: a holder that is alive, or a
   process that kept a descriptor, is waited for, then reported.
6. What a crashed writer leaves is `generation.json.tmp`. Whoever holds the
   lock is the only process allowed to create that name, so a temporary
   file found under the lock is an orphan. The next publication that
   writes removes it, at step 6 of section 7 and not before: a refusal
   leaves it where it is.
7. While the lock is held, the thread that holds it MUST NOT: wait for
   input, for a person or for the network; start a process; take any other
   lock; call a writer of a host; read or write a secret store; write
   outside the organisation directory it publishes. One exception: it
   creates that directory when it is missing and flushes its parent,
   `orgs/` (step 6 of section 7). Reading the bundle and verifying its
   signatures happen before the lock is taken. The lock is the innermost
   one: a host may hold its own locks when it calls, never the reverse.
8. One process holds at most one handle on the lock file, behind a mutex of
   the state layer, taken first. The threads of one process are ordered by
   that mutex, not by the kernel: where `flock` is emulated by `fcntl`
   locks, two handles of one process do not exclude each other.
9. **Inheritance.** The handle of the lock file MUST be close-on-exec, MUST
   NOT be duplicated and MUST NOT be passed to another process. Point 7
   binds the thread that publishes; another thread of the host may start a
   program at that moment, and close-on-exec keeps the handle out of that
   program. It does not cover a child that is forked and executes nothing:
   such a child keeps the lock until it ends. The binary never forks. A
   host whose process forks without executing while a publication runs is
   outside the release condition of point 5 for as long as that child
   lives: writers wait, then answer `state_locked`, and nothing is lost.

### 6. Reading

1. A reader takes no lock and creates nothing: no directory, no lock file.
   It checks section 4, opens `generation.json` once, reads that handle to
   the end and never opens the file a second time for the same decision.
   Because a generation is replaced by one rename, and a file replaced while
   it is open keeps its content until it is closed, what it read is one
   whole generation, the previous or the next.
2. An absent `generation.json`, or an absent directory above it, is the
   answer `absent`. It is not an error, and it is not yet a first import:
   section 10 says which.
3. A reader never opens `generation.json.tmp`.
4. **What is stored is input, not a verdict.** After the checks of section 3
   the reader authenticates the stored bundle with its own core and its own
   pinned root, exactly as it authenticates an imported one (decision record
   0002, rule 3.9: sizes, envelopes, signatures, chain), and a refusal
   carries the verification's own code. The time and order checks of an
   import are not run on what is stored: a generation that has expired is
   read, and its expiry is a state (0002, section 6), so that a later import
   can replace it. A bundle the reader's core cannot interpret
   (a requirement of the profile it does not know) is refused by the rules
   of decision record 0003, even though a newer core published it: the
   state format and the profile schema are two axes.

   *Amended on 2026-12-27 by the owner's answer on the plan of #142,
   recorded in decision record 0007:* the first sentence of this point
   reads: After the checks of section 3 that read the file alone (point 2,
   first group), the reader authenticates the stored bundle with its own
   core and its own pinned root, exactly as it authenticates an imported
   one (decision record 0002, rule 3.9: sizes, envelopes, signatures,
   chain), and a refusal carries the verification's own code; only then
   does it compare `trust` with what the core computes from that bundle
   (point 2, second group).
5. A tool that reads in order to apply records the position it read, and
   hands it to the apply entry point (`org apply` through the binary),
   which reads again immediately before the tool's own writes: when the
   position has changed the apply is refused with `state_position_changed`,
   and the tool starts its preview again instead of applying what it showed.
   This closes the window between the preview and the second read, and no
   other. A publication that lands after the second read is not seen: the
   tool applies the generation it previewed, which was current at that
   read, and ends behind the shared state, in the ordinary class `ahead`
   of section 10, reported at its next read.

   *Amended on 2026-12-23 by the owner's answer to decision 12 of the design
   page of #42.*

   *Amended on 2026-12-26 by the owner's answer on #51, recorded in
   decision record 0007:* the refusal is `state_position_changed`
   (section 13).

   *Amended on 2026-12-26 by the owner's answer on the plan of #52,
   recorded in decision record 0007:* through the binary the position
   travels as six options of `org apply`, one per member, in the order of
   the position (decision record 0001, section 3, rule 2). A position that
   is missing, doubled, out of order or outside its grammar is
   `usage_invalid` before any read, so the second read judges only a
   well-formed position.
6. **The light read.** A host may read `generation.json` by its own code,
   without starting the binary, for one purpose: to compare `bundle_sha384`
   with the hint of its applied record. The only answers are "the same
   bytes", "other bytes" and "cannot tell" (absent, unreadable, or a
   `state_format` it does not know). "Other bytes" means that something may
   have changed: a renewal, a re-made signature or a new generation. Which
   one is said by the core alone, on a user's action, and its answer carries
   the record with a refreshed hint (0002, rule 5.7), so that the same bytes
   do not ask twice. The host decides nothing else from the file.
7. **The list.** *Added on 2026-12-30 by the owner's answers on #173,
   recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open".* One read answers every organisation of the shared
   state, for a tool that does not know which one to ask for: `org list`, and
   the same entry point in process. It takes no organisation, no applied
   record and no identity.
   - It enumerates `orgs/` of its own root, on the handle section 4 checked.
     A name outside the grammar of section 2, point 4 is left alone. Every
     other name is read as points 1 to 4 read one organisation, and judged
     by the candidate verdict of 0002, rule 6.1. The time is read once for
     the whole list.
   - An organisation with no `generation.json` is `absent` and is not listed.
     One whose read is refused, by a check of section 4 on its directory or
     its file, by section 3, by the verification, by point 8 or because it
     has no verdict, is listed with that refusal, and hides no other.
   - A list is whole or refused. An absent base, or an absent directory down
     to `orgs/`, is the empty list. A refusal of section 2, point 2, or of
     section 4 down to `orgs/`, and an enumeration that does not reach its
     end, refuse the list.
   - The entries stand in the byte order of their identifiers. Each has
     `org`; `name`, `email_domains` and `matrix_servers`, the delegation's;
     the `generation` of section 10 and its `validity`; and `refusal`. All
     seven are present, null where they do not apply: `refusal` in an entry
     that was read, every other member but `org` in one that was refused,
     and the three of the delegation where the verdict is `revoked`, since
     no tool takes a value of it (0002, rule 5.8).
   - The list is no verdict on what a tool applied and no continuity class:
     a tool that applied something asks for its organisation, with its
     record.
8. **A read the system fails.** *Added on 2026-12-30 by the same answers.*
   When the system refuses or fails a call that opens, inspects, enumerates
   or reads what this section reads, and the cause is neither an absent name
   (point 2) nor a check of section 4, the answer is `state_read_failed`. It
   is never `absent`, never an empty list, and never the `state_io` of a
   publication, whose steps are those of section 7. A publication whose own
   read of the state fails so, before step 6, answers it too and writes
   nothing.

### 7. Publishing

A publication takes the bytes of a bundle, the identity input of decision
record 0002 (section 4: an identity, or its stated absence) and, when the
caller is a tool that already applied something for this organisation, that
tool's applied record (section 10). No input of the caller can make a
publication accept what it would refuse without it: an input only adds
refusals.

*Amended on 2026-12-30 by the owner's acceptance of
[decision record 0009](0009-installing-alpaga-the-entry-point.md),
rule 2.5:* A host that fetches again from an accepted address hands one more
input, the organisation it expects. A bundle that names another one is
refused at step 1 and creates nothing. The code of that refusal enters the
closed registry, with its vectors, in the change that builds that rule.

1. Read the bundle whole, within its bound, authenticate it, and run the
   checks of 0002, rule 5.4, that need no state: `bind`, the dates, the
   compiled floor, the snapshot's lifetime and its floor. A refusal here
   creates nothing: not a directory, not the lock file. A bundle whose
   pair is under its own floor is refused here as `revoked` when a read
   made as section 6 does finds no generation; when it finds one, rule 5.8
   of that record (proposed) takes the import on, and every directory of
   step 2 exists already.
2. Create the missing directories down to `roots/<root>/orgs/`, each
   flushed into its parent, and check section 4.
3. Take the lock (section 5), creating the empty lock file when absent.

   *Amended on 2026-12-24 by the owner's answer B1, recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A directory of step 2 or the lock file of step 3 that
   cannot be created is answered `state_io`, with `step` 2 or 3 and
   `uncertain` false.

   *Amended on 2026-12-29 by the owner's answer R8 on the plan of #60,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* Step 2 starts with the base itself.

   - The missing directories of the path of the base are created one by
     one, mode 0700, each flushed into its parent; then the base is judged
     as section 4 does. When the base comes from `$HOME` they are `.local`
     and `.local/state`; `$HOME` itself is then never created, nor anything
     above it: a publication under an absolute `$HOME` that does not exist
     is `state_dir_unavailable`, and creates nothing.
   - A valid `$XDG_STATE_HOME` is created the same way, every missing
     directory of its path, whatever `$HOME` is.
   - What exists above the base is used as it is. Its mode is neither
     judged nor changed, and a link there is followed: section 4, point 4.
   - A directory that cannot be created is `state_io`, `step` 2 and
     `uncertain` false, as above; a file that stands where one is needed,
     at `.local` for instance, is among the causes.

   *Amended on 2026-12-29 by the owner's answer on the review of #60,
   recorded in
   [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
   "What stays open":* A file in the place of a directory is that cause
   above the base alone. The base itself, and each directory from
   `equipage/` down, is judged by section 4: when what stands in its place
   is not a directory, the answer is `state_dir_untrusted`, as a read gives
   it, and nothing is created there.
4. Under the lock, read `generation.json` as section 6 does; an absent
   organisation directory is the answer `absent`. What is stored must be
   authentic, and that it has expired refuses nothing. Nothing read before
   the lock is used from here on. Nothing is created or removed at this
   step.
5. Decide, with the core, by the checks of 0002, rule 5.4, that read the
   state: from the trust state just read (or none), the caller's applied
   record (or none) and the bundle, the answer is a next trust state, or
   "already current", or a refusal.
   - A refusal, an unsupported format, a corrupt file: answer it and write
     nothing. An orphan temporary file stays where it is.
   - "Already current" (the bundle's position is the stored one, whatever
     its bytes): answer `unchanged` and write nothing. An import repeated
     after an interruption ends here.
6. Only now that the decision is to publish: create `orgs/<org-id>/` when
   missing and flush its parent `orgs/`, the one write this protocol makes
   outside the organisation directory while it holds the lock (section 5,
   point 7); remove an orphan `generation.json.tmp`; create
   `generation.json.tmp` new, mode 0600, write the whole document, flush
   the file (content and metadata) and close it.
7. Rename `generation.json.tmp` to `generation.json`.
8. Flush the directory `orgs/<org-id>/`.
9. Release the lock and answer `published`, with the member `generation`
   of section 10.

The temporary file is in the directory of the file it replaces: a rename
does not cross a mount point. A generation is never written in place,
appended to or truncated.

**What a refused writer may leave.** A refusal of step 1 leaves nothing. A
refusal after it may leave these empty artefacts, and no other trace: the
directories `equipage/`, `roots/`, `<root>/` and `orgs/`, and the empty
file `lock`. It never leaves an organisation directory or a temporary
file, and it changes no name that existed: every generation file and every
orphan is byte-identical afterwards. "Nothing changes on a refusal" means
this, here and in decision record 0002, rule 7.1.

When a step from 6 on fails without the process ending: the temporary file
is removed when the rename has not happened, the lock is released and the
answer is `state_io`, naming the step; an organisation directory that step
6 created may stay, empty. When the rename succeeded and the
directory flush failed, the answer says the publication is **uncertain**:
the caller reads again to learn what is current, and nothing is written a
second time to "undo".

*Amended on 2026-12-24 by the owner's answer B2, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* The detail of `state_io` is the object
`{ "step", "uncertain" }`: `step` is the number of the step that failed, one
of 2, 3, 6, 7 and 8, and `uncertain` is a boolean, true only when the rename
of step 7 succeeded and the flush of step 8 failed. Step 8 follows the
rename, so `uncertain` is true exactly when `step` is 8.

*Amended on 2026-12-28 by the owner's answers on the plan of #144,
recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* The rule above that preserves every existing name
and orphan applies to refusals **before step 6**. Only the missing
prefix of directories reached at step 2 and the empty lock created at
step 3 may remain from those steps. Neither an ordinary refusal nor
`unchanged` undoes those creations. The lock, once created, stays.

For `state_io` at steps 6 to 8, when the process answers:

- At step 6 an old orphan may still be there, byte for byte, if the
  failure preceded its removal, or be gone. At step 7 it is gone. At
  either step no new temporary file remains; the generation is unchanged
  or still absent. A directory for the organisation created at step 6
  may remain empty or be removed. No finer step is reported.
- At step 8 the new generation is visible, just as for `published`, and
  the temporary name is absent. The answer is a refusal, not a success
  with a generation. Uncertainty concerns durability, not which file a
  reader sees now.

*Amended on 2026-12-29 by the owner's answer R8 on the plan of #60,
recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* The directories of the path of the base that step 2
created join what a writer refused after step 1 may leave, and what an
`unchanged` answer keeps. A refusal of step 1 still leaves nothing.

### 8. After an interruption

This table is about the death of a process on a machine that stays up:
what "is visible" is what every other process then reads. What a power
loss leaves at each step is not in it. It is open, pending evidence on
each platform and file system (Consequences), and this record claims
nothing about it: the flushes of steps 6 and 8 are what the system calls
ask for, not a proven result.

| The process ends | What is visible | What the next process does |
| --- | --- | --- |
| Before step 6 | The previous generation; perhaps the empty artefacts of section 7 | Nothing to repair. The lock is free |
| During or after step 6, before step 7 | The previous generation, and `generation.json.tmp`, whole or partial; perhaps a new, empty organisation directory | A reader ignores the temporary file. The next publication that writes removes it under the lock (step 6) |
| After step 7, before step 8 | The next generation | The caller that got no answer reads again, or imports again and gets `unchanged` |
| After step 8, before the answer | The next generation | The same: reading again, or importing again, is idempotent |
| A tool, between the publication and its own writes | The shared state is ahead of what that tool applied | Section 10, class "ahead": the tool resumes with its own writers, under its own record |

No recovery step reads a clock, and none runs outside the lock.

### 9. Format versions

A build has one **write format** `W`, and reads `W`, `W − 1`, every older
format no decision record has retired, and `W + 1` when it was released
knowing it.

| Format of the file found | Read | Publish over it |
| --- | --- | --- |
| Older than `W − 1` | Yes, until a decision record retires that format; then `state_format_unsupported` | As it reads: the result is written at `W` |
| `W − 1` | Yes, always | Yes; the result is written at `W` |
| `W` | Yes | Yes |
| `W + 1` | Yes when the build knows it; otherwise `state_format_unsupported` | Never, even when it reads it: `state_format_unsupported` |
| Later | `state_format_unsupported` | Never |

A `state_format` that is absent or is not an integer is not a format: it is
the `state_corrupt` of section 3, point 6.

1. A refusal of this table changes nothing that exists: the file is not
   rewritten, not renamed aside, not removed, and an orphan temporary file
   beside it stays. A writer refused here may only have created, before
   the lock, the empty artefacts section 7 enumerates.
2. The format moves forward only in step 6 of a publication the core
   decided anyway. There is no migration when reading, at start-up, or on
   "already current".
3. **Two releases per format.** A format `W + 1` is first frozen in this
   series of records with its vectors; then released builds read it while
   still writing `W`; only a later release writes it. No build writes a
   format that the previous release of each artefact carrying the core (the
   core linked in a host, the binary pinned by a host) cannot read.
4. A tool shut out by this table says so with the code. It never falls back
   to a private copy of the state.

The same rules read across three consecutive releases, in the worst case
where each release moves the write format by one and no format is retired
(by point 3, release N already reads the format release N + 1 writes):

| File written by release ↓, process of release → | N − 1 | N | N + 1 |
| --- | --- | --- | --- |
| N − 1 (format `W − 1`) | reads, publishes | reads, publishes at `W` | reads, publishes at `W + 1` |
| N (format `W`) | reads, never publishes | reads, publishes | reads, publishes at `W + 1` |
| N + 1 (format `W + 1`) | refuses | reads, never publishes | reads, publishes |

### 10. Continuity: the shared state and what a tool applied

Every answer that reads or publishes a generation, the resolved view of
decision record 0003 included, carries a member `generation`:
`{ "bundle_sha384": …, "position": … }`. `position` is the identity of the
generation: the six members of decision record 0002, rule 5.3.
`bundle_sha384` is the hint of the light read. It is not the
`profile.sha384` of the resolved view, which is the digest of one document
inside the bundle.

The answer of a publication and the answer of a read are open, as the
resolved view is (decision record 0003, rule 38): a reader ignores a member
it does not know, while the documents they carry keep the
closedness their own rules give, the applied record (decision record 0002,
rule 5.7) and the answer of `bind` (rule 4.5 there) closed.

*Amended on 2026-12-26 by the owner's answer on the plan of #51, recorded
in decision record 0007:* the answers are open.

*Amended on 2026-12-30 by the owner's answers on #173, recorded in decision
record 0007:* so are the list of the organisations (section 6, point 7) and
each of its entries; the refusal an entry carries is closed.

A tool that applied a generation keeps the **applied record** the core
returned for it, whose members decision record 0002 fixes once (rule 5.7):
the position, the two `expires_at` of what it applied, the destinations,
the answer of `bind`, the last `valid_until` and the hint, under a format
number of its own. The tool stores it as it is, per root and organisation,
hands it back as it is, and never computes or edits one. It lives in the
tool's own files, in a place that neither a sign-out nor the removal of an
account's store erases: it names an organisation and no account. That is a
requirement on each adapter. The core compares the two sides; the order
between two positions is the one decision record 0002 uses to refuse a
rollback, and no second order exists.

| Shared generation | Applied record | Class | What the tool does |
| --- | --- | --- | --- |
| Absent | None | `none` | Nothing is imported. An import is a first import and is shown as one |
| Present | None | `available` | It may apply it, with its own preview and consent |
| Present, same position | Present | `in-sync` | Nothing: the bytes may differ, the generation does not |
| Present, position after the record's | Present | `ahead` | Something newer than what it applied is there. When the pair is the record's, it is a renewal: the tool takes the refreshed record, with no preview and no consent. Otherwise it offers to apply it, after the candidate verdict of 0002, rule 6.1 |
| **Absent** | Present | conflict, `missing` | See below |
| Present, position before the record's | Present | conflict, `behind` | See below |
| Present, neither same, after nor before | Present | conflict, `diverged` | See below |

*Amended on 2026-12-29 by the owner's answer O3 on the plan of #60,
recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* **a fork is judged before the order.** The shared
generation forks from the applied record when a document of the same
version, for the profile of the same pair, has another digest: the
predicate of decision record 0002, rule 5.4, and no other. A generation
that forks is `diverged`, whether its versions are after the record's,
before them or the same. The order of rule 5.3 there does not change, and
the rows `in-sync`, `ahead` and `behind` read it only when nothing forks.
An import keeps its own answer to a fork, `version_fork`, and as in every
conflict there is no verdict (0002, rule 6.3).

In a conflict, which is what a state that disappeared or was restored looks
like from a tool that had applied one:

1. The tool reports `state_conflict` with its reason. It MUST NOT present
   the situation as a first import, as "no organisation configured" or as an
   ordinary update.
2. It applies nothing from the shared state, and removes or rewrites nothing
   of its own because of the conflict. Its applied record is never lowered
   or dropped by conflict handling.
3. The only way out is an import made by the user in that tool. That
   publication carries the tool's applied record (section 7): a bundle
   before the shared trust state, when there is one, or before the applied
   record, is refused as a rollback. A bundle whose position is the one
   applied, or a later one, is published, whatever its bytes, and the class
   becomes `in-sync` or `ahead`.
4. A generation that is unreadable (`state_corrupt`,
   `state_format_unsupported`, `state_dir_untrusted`) is not a conflict and
   not an absence: it is its own refusal, and no publication replaces it.
   The first slice has no verb that repairs it.

A tool with no applied record cannot tell a disappearance from a first
import, and nothing in the directory can tell it: this is the limit that the
floors compiled into each build bound (decision record 0002).

### 11. What is shared, what stays private

| Kept in the shared state | Kept by each tool, in its own files, by its own writers | Kept nowhere |
| --- | --- | --- |
| The signed bundle of the current generation, byte for byte | Its key, in its own store (decision record 0004) | The resolved view: it is computed from the bundle at each use |
| The trust state of the organisation under this root | Its record of consent | A previous generation |
| The integrity digest and the diagnostic `writer` | Its applied record (section 10) and the list of what it wrote in its own configuration | A clock value read from the machine |

1. The shared state MUST NOT hold a secret, a key, a digest of a key, a
   record of consent, a value typed by the user, or anything that names what
   a tool did.
2. A tool keeps privately only what it wrote in its own files. It MUST NOT
   keep a second trust state or a floor of its own, and MUST NOT keep a copy
   of the bundle to use in place of the shared one. The trust state has one
   memory.
3. One tool never reads or writes another tool's private record.

### 12. A platform without a shared directory

On Android and iOS, and on a desktop where a host is given no directory
outside its own data, the host supplies a root private to the application
and persists the generation through its own storage.

1. Nothing is shared and nothing pretends to be: the status the tool shows
   says that this organisation was imported in this tool only.
2. What still holds: a generation is published whole (bundle and trust state
   in one atomic write of the host's store); the format and its version
   rules; the verification of the stored bundle at each read; the
   continuity rule of section 10; and a location that signing out does not
   erase.
3. The lock, the layout and the permission checks of this record apply to
   the shared directory only. The record of each such platform says how its
   store gives the properties of point 2, and what a device backup restored
   later does to the state.

### 13. Codes

These enter the closed registry owned by `equipage-contract`, where their
final spelling is fixed:

| Code | When |
| --- | --- |
| `state_dir_unavailable` | No base directory can be determined |
| `state_dir_untrusted` | A check of section 4 fails |
| `state_locked` | The lock was not obtained within its bound |
| `state_lock_unsupported` | The file system cannot grant the lock |
| `state_format_unsupported` | The table of section 9 refuses |
| `state_corrupt` | A check of section 3 fails |
| `state_conflict` | Section 10, with the reason `missing`, `behind` or `diverged` |
| `state_io` | A step failed; the answer names the step and says when a publication is uncertain |
| `state_org_invalid` | Section 2, point 4: the organisation identifier is outside the grammar; no path is built |
| `document_too_large` | Section 3: the generation file is longer than 262 144 bytes |
| `state_position_changed` | Section 6, point 5: the position read again before an apply is not the one the tool previewed |

*Amended on 2026-12-24 by the owner's answer B1, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* The rows `state_org_invalid` and `document_too_large`
are added; `document_too_large` is the code of decision record 0002, rule
1.11, reused.

*Amended on 2026-12-30 by the owner's answers on #173, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* the row
`state_read_failed` is added: a call of the system that reads the state
failed (section 6, point 8). It carries no detail.

*Amended on 2026-12-26 by the owner's answer on #51, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* The row `state_position_changed` is added, the code of
section 6 point 5.

*Amended on 2026-12-29 by the owner's answers R1 and R8 on the plan of #60,
recorded in [decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* `state_dir_unavailable` is also the answer of a
publication whose base comes from a `$HOME` that does not exist (section 7,
step 2). `state_corrupt` covers the organisation of the stored delegation
(section 3, point 2).

### 14. What this protocol does not protect against

The lock is advisory, and the permissions separate users, not programs.
**Another process of the same user**, an agent a host does not confine
included (T5 and T6 of decision record 0005), can read the bundle, remove or
replace the directory, also between two writers (section 4, point 4), put
back an older authentic generation, point a tool at another base directory
through the environment, or hold the lock for ever. It cannot write a trust state of its own choosing: a `trust` that is
not the one the core computes from the bundle beside it is `state_corrupt`. None of this is prevented here, and
decision record 0005 says what is claimed about it and what is not. What
bounds the damage lives elsewhere: a stored bundle is authenticated again at
every read, so a forged one configures nothing; the floors compiled into a
build and the short life of a snapshot (decision record 0002); and each
tool's applied record, in files that tool's host protects.

Nor does it protect against: an administrator of the machine; a restore of
the whole account, where the shared state and every applied record go back
together and nothing can notice; two tools given different base directories
by their packaging, which then share nothing and cannot know it.

## Consequences

**What it costs.**

- A format change takes two releases of every artefact that carries the
  core, and a tool more than one release behind is shut out of the shared
  state until it updates.
- Every read verifies signatures again. The cost is paid at each use, and
  buys that nothing stored is ever taken on trust.
- The bundle is stored encoded, about a third larger, and cannot be handed
  as it is to an independent verifier without decoding.
- One lock per root: two imports for two organisations wait for each other.
- There is no repair verb in the first slice. A generation that is corrupt
  or of an unknown format stays refused until someone removes the
  organisation's directory by hand, which turns it into a disappearance and
  is handled as one.
- The stable standard library has no call for the effective user
  identifier and no open relative to a directory handle, the workspace
  forbids unsafe code, and decision record 0001 gives `equipage-host-std`
  the standard library only. Section 4 therefore asks lot 2 for a decision
  on how both are obtained.
- A base directory open to a group, which the specification of the base
  allows, is refused: on such an installation there is no shared state
  until the base is the user's alone.
- Each host owes its part: the denies and the mounts of decision record
  0005, rule 3; an applied record; the second read of section 6.

**What it forbids.** A trust state or a floor private to a tool. A write in
place. A lock broken on its age or on a process identifier. A read that
writes. A migration outside a publication. A file renamed aside because it
could not be read. An option of the binary that selects the state directory.
A host that writes below the state directory by its own code. A process
started while the lock is held.

**What becomes possible.** One import serves every tool of the workstation.
A tool learns at start-up, by a local read and without starting anything,
that something changed. Pilot and production coexist on one machine without
a migration. A third tool joins by reading. A reset verb or a history of
generations can arrive later as a new format, with the rules of section 9
already in place. A second lock scope cannot: the lock is an invariant of
every format (section 3, point 6).

**What stays open, and who answers.**

| Question | Who answers | Until then |
| --- | --- | --- |
| What a tool in `state_conflict`, or shut out by an unsupported or corrupt state, does with the configuration it already applied | The owner, at acceptance of the "No verdict" row of decision record 0002, rule 6.3 | That row: it applies nothing new, erases nothing, sends only until the `valid_until` of its applied record, and reports the refusal wherever it reports the organisation's status |
| Whether Alpaga keeps its applied record outside the account store that its sign-out removes (section 10). The record names an organisation and no account | Alpaga's core team, with its personal-data page | If refused: after a sign-out Alpaga holds no applied record, a state that disappeared is a first import there, and Alpaga says so |
| Whether the directories above the base are judged too: whoever can write one of them can replace the base itself | Lot 2, in review, with the decision on the effective user below | Not judged: section 4, point 4 |
| The repair of an unreadable generation: which verb, on which surface, and what it records | The owner | Removal by hand, documented as such |
| How `equipage-host-std` learns the effective user, and opens a directory relative to one it has checked, without unsafe code and without a new dependency | Lot 2, in review; a dependency is a change to decision record 0001 | Section 4 is not implemented by skipping the check |
| Whether Alpaga accepts a state directory outside its own data | Alpaga's core team (decision record 0001) | If refused: section 12 applies to Alpaga's desktop too, one import per tool, said plainly |
| How Sepia's strict runtime mounts the directory for the binary and hides it from agents | Sepia's maintainers, in Sepia's own record | Lot 4 does not start on the strict runtime |
| macOS and Windows: the exact directory, atomic replacement, the flush, the check that stands for section 4, path length | The record of each platform | Linux only; nothing here is claimed for them |
| Phones: the store, and a device backup restored later | The record of that platform, with Alpaga's core team | Not built |
| A home directory on a network file system | Lot 3a, by a run on one, or "not re-proven" | `state_lock_unsupported` when the lock is refused; otherwise unproven |
| What a power loss leaves at each step of section 8 | Evidence on each platform and file system: lot 3a for Linux, or "not re-proven"; the record of each other platform | Nothing is claimed: section 8 is about the death of a process |

*Amended on 2026-12-26 by the owner's answer on #51, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open":* The bound of the inherited descriptor that hands an
applied record to the binary is 262 144 bytes, and that question leaves
the table. The record crosses byte for byte as the core wrote it, compact
UTF-8 with no escaping beyond JSON's own (decision record 0002, rule 5.7):
its worst case, a profile at its 32 768-byte bound with about 216 resources
each repeating an organisation name of 128 characters, is about 173 000
bytes. A record re-encoded with every character escaped can exceed the
bound and is refused; a host hands back the bytes it received.

## Verification

Each guarantee has a positive and a negative witness; the negative one turns
red on its own mutation, and the results of anything concurrent are built in
both orders ([the mutation rule](../agents/testing/testing.md#the-mutation-rule)).
Every test gets its base directory from the environment, under the temporary
directory of the test, and never touches the real one
([isolation](../agents/testing/testing.md#a-test-stays-in-its-scratch)). Tests
that end a process at a chosen step use a seam of the test build that stops
at that step, never a delay. The fixtures are the `state` operation of the
conformance vectors, each negative one beside a valid twin that differs by
one field.

| Guarantee | Positive witness | Negative witness, and its mutation |
| --- | --- | --- |
| A generation is whole | After a publication, a second process reads a bundle equal byte for byte to the input, with its trust state | A reader looping during a publication stopped half-way through its write never sees a partial document. Mutation: the file written in place |
| Two writers, two versions | The in-process binding and the binary import versions 12 and 13 on one directory: 12 then 13 ends on 13; 13 then 12 refuses 12 and ends on 13 | With one writer stopped between its read and its rename, the other's publication is not lost. Mutations: the lock removed; the decision taken on a read made before the lock |
| The lock is released with its last descriptor (5.5) | A holder that has no child, killed while it holds: the next writer publishes at once, with no wait | A holder kept alive: the waiter answers `state_locked` at its bound and the tree is identical byte for byte. A child forked from the holder by a test helper, executing nothing and kept alive, then the holder killed: the waiter answers `state_locked` as well, which is the condition of point 5, **expected**. Mutation: the writer proceeds when the lock is refused |
| The lock orders threads and is not inherited (5.8, 5.9) | Two threads of one process publish versions 12 and 13, in both orders: the result is 13 and neither publication is lost; a system-call trace shows the lock file opened close-on-exec | A program started by another thread while the lock is held, then its parent killed: the next writer publishes at once. Mutations: the mutex removed and a second handle opened; the close-on-exec flag cleared |
| Nothing is started or awaited under the lock (5.7) | — | Not witnessed by a test of behaviour: a guard reads the sources of the state layer and refuses a process start, a network call or a secret-store call between the lock and its release, seen red on a planted call |
| Recovery at each step | The process is ended before step 6, between 6 and 7, between 7 and 8, after 8: each time a reader gets one whole generation and the next publication succeeds | An orphan temporary file is removed by the next publication that writes, and never read. Mutation: the removal dropped (the next publication fails on its exclusive creation) |
| What is flushed, in order | A system-call trace of a publication shows the file flushed before the rename and the directory flushed after it; on a first import, the organisation directory created and `orgs/` flushed under the lock, and nothing else written outside that directory (5.7) | Mutations: either flush removed; the trace assertion turns red. A power loss is not witnessed, and nothing is claimed about it (section 8) |
| Format refused without change | The valid fixture at the build's format is read and published over | Its twin, `state_format` one above, with an orphan temporary file beside it: read refused, publication refused, the tree hashed before and after is identical, the orphan included; `state_format` as a string: `state_corrupt`. Mutations: an unknown format read as the current one; the orphan removed before the decision |
| Two versions, from the second format on | The fixture of each earlier format is read by the current build; the last released binary and the current library run on one directory; a build that reads ahead reads the next format | That same build refuses to publish over the next format; a read, a start and an "already current" answer rewrite nothing. Mutations: a migration on read; a publication over a format read ahead |
| Strict file | The valid fixture | One fixture per refusal of section 3: unknown member, duplicate member, digest that does not match, `root` of another directory (a generation copied from another root), trust state of another bundle, a string or a member name that holds an escape of a lone surrogate (`state_corrupt`, #60). One mutation per check |
| Stored bytes are authenticated again | A stored bundle is read through the verifier | A bundle altered in the file, with its digest recomputed, is refused with the verifier's code. Mutation: the verification skipped on read |
| An expired generation is read and replaced (6.4, 7) | The stored snapshot has expired: the generation is read, its state is `expired`, and a renewal imported on that installation is published | Mutation: the time checks of an import run on the stored generation at step 4; the renewal is then refused and the witness turns red |
| One identity (3.4, 10) | The stored documents imported again with re-made signatures and with added white space: `unchanged`, and the class is `in-sync` | The same versions with one payload byte changed: `version_fork`. Mutation: equality judged on `bundle_sha384` |
| Read again before a tool's own writes (6.5) | A tool previews and applies with no publication in between | A publication slipped between a tool's preview and its second read, through each adapter: the tool starts its preview again and writes nothing of the first. A publication made after the second read: the tool applies what it previewed and its class is `ahead` afterwards, **expected**, the limit of 6.5. Mutation: the second read removed |
| Permissions and handles (4) | A tree created by the code has modes 0700 and 0600 | A base directory another user can write: `state_dir_untrusted` before anything is created. A directory writable by the group, a link in place of the organisation directory, a file owned by another user: `state_dir_untrusted`, nothing modified. A directory renamed after its handle is open, with a link put under its name: the writer goes on in the directory it checked and never follows the link. One mutation per check; for the handles, a component opened again by its path |
| The rename between two writers (4.4) | — | Writer A holds the lock; a process of the same user renames `equipage/` and creates another; writer B publishes there. Both answer `published` and A's generation is not the current one: **expected**, the stated limit, written as a test so that no claim drifts past it (decision record 0005, R14). The same sequence attempted by another user fails at the rename, and a base that user could write is refused first |
| A disappearance is a conflict | No applied record and no state: a first import, shown as one | An applied record and the directory removed: `state_conflict` with `missing`; an older directory put back: `behind`; an older bundle imported in that state: refused, its twin (the applied documents, re-signed) published. For Alpaga, the same after a sign-out. Mutation: the applied record ignored when the state is absent |
| What a refusal leaves (7) | A tampered bundle: nothing is created at all, the tree is identical | A rollback refused under the lock leaves the generation identical byte for byte. On an empty base, an older bundle imported with an applied record is refused under the lock: the tree then holds the four empty directories and the empty lock file of section 7, and nothing else; a waiter that answers `state_locked` there leaves the same. Mutations: the temporary file created before the decision; the organisation directory created before the decision |
| Nothing but the generation is shared | After a full import and application by both tools, the tree holds only the names of section 2 | A key, a consent or an applied record written below `equipage/` turns a test of the names red |
| One state for two tools | Lot 3b, ten runs: a bundle imported once is announced by both tools with the same organisation, version, digest and `generation` member | The tampered bundle of lot 3b: the shared state and Sepia's files compared byte for byte, before and after |

*Amended on 2026-12-24 by the owner's answer R3, recorded in
[decision record 0007](0007-conformance-vectors-and-the-tools-of-lot-1.md),
"What stays open": the row "Strict file".*

Not proven by any witness above, and written as such in a report: a power
loss, a network file system, macOS, Windows and phones.
