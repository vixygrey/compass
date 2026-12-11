<!-- markdownlint-disable MD013 -->

# ADR-0026: Change sets recover from an apply journal after a crash

**Status:** Accepted

## Context

The apply step writes each file to a temporary file and renames it into place (ADR-0006).
Renaming several files is not one atomic operation, so a crash or power loss part-way through leaves some files changed and others not.
Nothing in the design noticed or repaired that, yet the threat model rated "multi-file change half-applies" as a strong defense.

## Decision

- Applying a change set follows a fixed protocol:
  1. Write an **apply journal** entry with the original content (or absence) and the intended content hash of every touched path, marked `applying`, and flush it to disk.
  2. Write every temporary file and flush it.
  3. Rename each file into place.
  4. Commit the index, ledger, and journal changes in one Writer_Task transaction that marks the entry `committed`, then append the logbook entries for it.
- When the daemon starts, it looks for entries still marked `applying`. For each touched path:
  - content equal to the intended content is restored to the original;
  - content equal to the original is left alone;
  - anything else was changed by someone after the crash, so it is left alone and reported for the developer to resolve.
- A committed entry whose logbook entries are missing is completed by appending them.
- The apply journal exists from M0. Undo points (M1) are built on the same entries.

## Consequences

- A crash at any point leaves each change set fully applied or fully rolled back, except for files someone changed after the crash, which are never overwritten.
- Each apply pays for a few extra flushes to disk.
