<!-- markdownlint-disable MD013 -->

# ADR-0002: Lines are addressed by `LINE:HASH` anchors

**Status:** Superseded by [ADR-0023](0023-keyed-line-anchors.md)

## Context

The original design identified a line only by the BLAKE3 hash of its content.
Real files contain many identical lines (closing braces, blank lines, repeated statements), which share a hash, so those lines could never be targeted.
Insertions are usually anchored on exactly those lines.

## Decision

Every line Hexward serves carries an anchor of the form `LINE:PREFIX`, for example `142:a3f9`.

- The line number locates the line; the hash validates it.
- `PREFIX` is the first characters of the full BLAKE3 hash of the line's bytes (default 4 hex characters, configurable from 4 to 16).
- The ledger stores the full hash and the line number for every served line, per session.
- To resolve an anchor, Hexward looks up the served entry at that line and requires its full hash to begin with the prefix.
- Before an edit, Hexward re-hashes the line on disk. If it does not match, Hexward searches a window (default ±20 lines) for exactly one line with the served full hash. A unique match is used and reported as relocated; anything else rejects the edit as stale.
- After Hexward applies an edit, it remaps every served line in that file using the diff, so later anchors stay valid without a re-read.
- A line that was never served cannot be edited.

## Consequences

- Duplicate lines are addressable.
- Agents can make several edits in one file without re-reading.
- Line identity is position plus content, never content alone and never the prefix alone.
