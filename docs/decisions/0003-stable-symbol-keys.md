<!-- markdownlint-disable MD013 -->

# ADR-0003: Symbols have stable keys and are updated by diff

**Status:** Accepted

## Context

The original design replaced all of a file's symbol rows on every re-index, so symbol ids changed on every save.
Anything that referred to a symbol (references, review baselines, leases) lost its target even when the code did not change.

## Decision

- Every symbol has a stable key: `(file_id, kind, qualified_path, ordinal)`. `qualified_path` is the nesting path from the grammar (for example `impl Invoice / fn total`); `ordinal` separates overloads and duplicate names in one scope.
- Re-indexing a file is an upsert diff: matched keys keep their row and id, with spans and body hashes updated; unmatched old rows are deleted; new ones are inserted.
- When a deleted and an inserted symbol in the same re-index share a body hash, the change is recorded as a rename and the row keeps its id.
- Moving a file keeps its `file_id`; symbols are re-parsed so qualified paths that depend on the file's location update, and rows keep their ids.
- References are stored with the target name and an optional resolved symbol id, so unresolved and external targets are still recorded.

## Consequences

- Leases, impact baselines, and review diffs can refer to symbols across edits.
- "The index equals a fresh index" holds up to row ids.
