<!-- markdownlint-disable MD013 -->

# ADR-0023: Line anchors use keyed hashes and ranges relocate together

**Status:** Accepted (supersedes [ADR-0002](0002-line-hash-anchors.md))

## Context

ADR-0002 addresses lines by `LINE:PREFIX` anchors, where the prefix comes from the plain BLAKE3 hash of the line, and serves a file token that is the full plain hash of the file.
Hashes are computed over original bytes, including lines that contain secrets (ADR-0024).
Everything in such a file except the secret is visible to the model, so a short or guessable secret can be recovered by hashing candidates and comparing them with a served hash.
A full-file token makes that comparison exact.

ADR-0002 also relocates each target line independently, so a multi-line target could be matched to lines that are no longer next to each other.

## Decision

Everything in ADR-0002 stands, with these changes:

- Every hash Hexward serves or logs (anchor prefixes, file tokens, and logbook hashes) is a **keyed** BLAKE3 hash. The one exception is the git blob ids that the evidence export carries so that provenance tools can match changes to commits ([ADR-0027](0027-logbook-store-and-anchors.md)).
  - The key is 32 random bytes generated per repository on first start.
  - It is stored in the user state directory, outside the repository, readable only by the current user, and never served.
  - The ledger stores keyed hashes; internal change detection may use plain hashes that never leave the daemon.
- Relocation works on ranges. A contiguous run of target lines relocates by one offset, and only if exactly one offset within the window matches every line in the run. Otherwise the edit is rejected as stale.

The rest of ADR-0002 restated: anchors are `LINE:PREFIX` (default 4 hex characters, configurable from 4 to 16); the ledger stores the full hash and line number of every served line per session; an anchor resolves only against a served entry at that line whose hash begins with the prefix; Hexward re-hashes target lines before an edit; after applying an edit it remaps served lines from the diff; a line that was never served cannot be edited; line identity is position plus hash, never the prefix alone.

## Consequences

- Served hashes no longer let anyone confirm guesses about a file's contents without the key.
- An agent whose shell can read the user state directory can read the key, but it could then read secrets directly; the key protects transcripts, logs, and exports that leave the machine.
- Multi-line edits never apply to a shuffled set of lines.
- Hashes are not comparable across repositories or with hashes computed by other tools; provenance tools use the git blob ids in the evidence export instead.
