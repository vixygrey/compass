<!-- markdownlint-disable MD013 -->

# ADR-0028: Freshness checks hash racy files, and results are honest about timing

**Status:** Accepted (supersedes [ADR-0005](0005-verify-on-read.md))

## Context

ADR-0005 checks each file's size and modification time before returning results and claims that "a result never reflects a stale file".
That claim is too strong:

- a file rewritten with the same size within one timestamp tick of the last check keeps the same size and modification time, so the check misses it (git calls this the "racy" case);
- a file can change between the check and the moment the result reaches the agent.

## Decision

Everything in ADR-0005 stands, with these changes:

- A file whose stored modification time is not older than the check that recorded it by at least the filesystem's timestamp granularity is **racy**, and it is hashed on every check until it settles, as git does for its index.
- Served lines and file tokens are hashed from the exact bytes that were served, never from stored values, so an anchor always describes what the agent saw.
- Documents describe freshness as: a result reflects each file as it was when Hexward read it; a change after that is caught at the next read, by the file-changed notice, or by the stale check on edit.

The rest of ADR-0005 restated: the daemon checks size and modification time on start and hashes only files that differ; file and git events trigger scoped re-validation, falling back to a full stat scan; before any tool returns a file's content or structure, Hexward checks it and re-indexes it inline if it changed; queries wait for pending files up to a timeout; configured paths are always hashed; served lines of files changed outside Hexward are dropped, and the session is told.

## Consequences

- Same-size edits within one timestamp tick are no longer missed.
- Edits stay safe regardless of timing, because the stale check re-hashes target lines on disk.
- Recently changed files cost a hash per check until their timestamps settle.
