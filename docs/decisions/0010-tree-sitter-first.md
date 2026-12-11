<!-- markdownlint-disable MD013 -->

# ADR-0010: Tree-sitter first, language servers as a later enrichment

**Status:** Accepted

## Context

Language servers give exact name resolution but must be installed per language, are slow to start, and vary in quality.
Tree-sitter works instantly with no setup, but references derived from syntax alone are approximate.

## Decision

- Compass indexes with tree-sitter grammars statically linked into the binary. The curated core set is Rust, Python, TypeScript and TSX, JavaScript, Go, Java, C, C++, C#, Ruby, PHP, Bash, TOML, JSON, YAML, and Markdown.
- Files without a grammar are still content-indexed (hashed, served with anchors, grep-able, editable) and binary or oversized files are tracked by path only.
- Every reference carries a resolution label: `exact` (resolved to one definition in scope), `name_match` (one or more candidates by name), or `unresolved`.
- Language-server enrichment (exact references, rename) is a post-MLP candidate, adopted only if the benchmark shows it matters.

## Consequences

- Compass works on any repository the moment it is installed.
- Reference results are honest about their precision.
- Building Compass needs a C toolchain; running it does not.
