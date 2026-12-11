<!-- markdownlint-disable MD013 -->

# Decision Records

Each file records one design decision: the context, the decision, and its consequences.
Specs cite decisions by number (for example "ADR-0002").
A decision changes only through a new record that supersedes it.

| ADR | Decision | Status |
| :--- | :--- | :--- |
| [0001](0001-library-and-mcp-server.md) | Hexward is a library and MCP server, not an agent harness | Accepted |
| [0002](0002-line-hash-anchors.md) | Lines are addressed by `LINE:HASH` anchors | Accepted |
| [0003](0003-stable-symbol-keys.md) | Symbols have stable keys and are updated by diff | Accepted |
| [0004](0004-per-repo-daemon.md) | One daemon per repository owns all state | Accepted |
| [0005](0005-verify-on-read.md) | Every result is checked against disk before it is returned | Accepted |
| [0006](0006-gate-pipeline.md) | One gate pipeline with a single commit point | Accepted |
| [0007](0007-enforcement-through-host-hooks.md) | Rules reach native host tools through hooks | Accepted |
| [0008](0008-reversible-secret-tokenization.md) | Secrets are tokenized reversibly, per session | Accepted |
| [0009](0009-undo-journal.md) | Undo uses a file journal; the index is re-derived | Accepted |
| [0010](0010-tree-sitter-first.md) | Tree-sitter first, language servers as a later enrichment | Accepted |
| [0011](0011-no-model-calls.md) | Hexward never calls a model | Accepted |
| [0012](0012-hash-chained-logbook.md) | The logbook is hash-chained and anchored in git | Superseded by 0016 |
| [0013](0013-voice-and-personality.md) | Hexward has a voice, and models never hear it | Superseded by 0019 |
| [0014](0014-toml-only-config.md) | All configuration is TOML | Accepted |
| [0015](0015-truenorth-separation.md) | TrueNorth MCP is a development tool, not a dependency | Superseded by 0017 |
| [0016](0016-operational-logbook-and-evidence-export.md) | The logbook is an operational record with an evidence export | Accepted |
| [0017](0017-compass-and-truenorth-boundary.md) | Hexward and TrueNorth have separate jobs and a documented contract | Accepted |
| [0018](0018-hexward-name.md) | The project is named Hexward | Accepted |
| [0019](0019-witchy-voice.md) | Hexward has a witchy voice, and models never hear it | Accepted |
