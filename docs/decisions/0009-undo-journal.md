<!-- markdownlint-disable MD013 -->

# ADR-0009: Undo uses a file journal; the index is re-derived

**Status:** Accepted

## Context

The original design restored database state through SQLite savepoints, which cannot outlive a transaction.
The index, ledger positions, and symbol rows are all derived from the files.

## Decision

- Every applied change set writes a journal entry: the original bytes (or absence) of every touched path, the new file hashes, and inverse records for the few non-derived rows (move history).
- Each journal entry is an **undo point**. `undo` restores the files of the most recent undo point (or the nth), then re-indexes the touched files through the normal path.
- Before restoring, undo checks each file's current hash against the hash the journal recorded after the change. If a file changed since, undo asks the developer: keep their version, undo anyway, or cancel.
- Journal entries live in `.hexward/journal/` and are pruned to a configurable window (default 50 undo points or 7 days).

## Consequences

- Undo is exact for files and correct for the index by construction.
- Undo never silently overwrites the developer's work.
