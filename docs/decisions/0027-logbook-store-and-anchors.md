<!-- markdownlint-disable MD013 -->

# ADR-0027: The logbook has its own store and records its head outside the repository

**Status:** Accepted (supersedes [ADR-0016](0016-operational-logbook-and-evidence-export.md))

## Context

ADR-0016 keeps the logbook as a hash-chained operational record in `.hexward/state.db`, next to the index, and adds an evidence export for provenance tools.
Two problems remain:

- The index can be rebuilt from the files, and a developer clearing a broken index would destroy the logbook with it, along with every record the evidence export would later have published.
- A hash chain cannot detect that its last entries were removed: a truncated chain is still a valid chain. Consumers of the export would see a shorter history with no sign that anything was cut.

ADR-0023 also makes every hash Hexward serves or logs a keyed hash, which provenance tools cannot compare with anything of their own.

## Decision

Everything in ADR-0016 stands, with these changes:

- The logbook lives in its own SQLite database, `.hexward/logbook.db`. Index rebuilds, migrations of the index store, and `hexward doctor --fix` never delete it.
- After every append, the daemon records the chain head (sequence number and hash) in the user state directory, outside the repository.
- `hexward grimoire anchor` prints the current head so that it can be kept elsewhere.
- `hexward grimoire verify` recomputes the chain and checks it against every recorded head it can find: the user state directory and any heads passed on the command line. A chain that is shorter than a recorded head, or disagrees with one, is reported as tampered.
- Logbook entries store keyed hashes (ADR-0023). Change set entries also store the git blob id of each path before and after, and the evidence export carries those blob ids as its file hashes, so provenance tools can match changes to commits.

The rest of ADR-0016 restated: the logbook is an append-only, hash-chained operational record that never stores source text or secret values; it feeds `hexward grimoire`, recaps, stats, and the scry view; Hexward makes no compliance claim and adds no commit trailers, notes, receipts, or pull-request checks; `hexward evidence export` writes selected entries as versioned JSON Lines with their sequence numbers and chain hashes; verification scopes are `change` and `full`.

## Consequences

- Rebuilding the index never costs the operational record or the evidence it feeds.
- Removing entries from the end of the chain is detected up to the most recent recorded head. Entries written after the last head that left the machine can still be removed by someone with local access; the logbook remains tamper-evident, not tamper-proof.
- Git blob ids of changed files appear in the export. For a file that is never committed, its blob id lets someone holding the export confirm a guess about its whole content; local-only files never appear, because Hexward never changes them.
- Because SQLite cannot commit across two WAL databases atomically, logbook appends follow the apply journal's commit (ADR-0026), which completes any missing entries after a crash.
