<!-- markdownlint-disable MD013 -->

# ADR-0005: Every result is checked against disk before it is returned

**Status:** Superseded by [ADR-0028](0028-racy-freshness.md)

## Context

Grounding is only valuable if the index matches the files.
Files change through the developer's editor, formatters, branch switches, pulls, and other tools, and while the daemon is not running.

## Decision

- **Check on start:** the daemon compares each indexed file's size and modification time with stored values, hashes only files that differ, and re-parses only files whose hash changed. New and deleted files are found by the same walk.
- **Watch the filesystem and git:** file events and changes to `.git/HEAD` and the refs it points at trigger scoped re-validation. After a checkout, pull, merge, or rebase, Hexward re-validates the files git reports as changed, falling back to a full stat scan.
- **Verify on read:** before any tool returns a file's lines, outline, symbols, or references, Hexward checks that file's size and modification time and re-indexes it inline if they changed.
- A query touching a file that a bulk scan has not reached yet waits for that file, with a timeout.
- Paths configured as having unreliable timestamps are always hashed.
- When a file changes outside Hexward, its served lines are dropped and the next tool result for that session says so.

## Consequences

- A result never reflects a stale file.
- The cost is one `stat` per file in a result, plus re-indexing when something changed.
