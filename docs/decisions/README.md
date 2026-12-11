<!-- markdownlint-disable MD013 -->

# Pacts

*The decision records.*

Each pact records one design decision: the context, the decision, and its consequences.
Specs cite pacts by their plain id (for example "ADR-0002"), and file names stay as they are.
A pact changes only through a new one that supersedes it.

| ADR | Decision | Status |
| :--- | :--- | :--- |
| [0001](0001-library-and-mcp-server.md) | Hexward is a library and MCP server, not an agent harness | Accepted |
| [0002](0002-line-hash-anchors.md) | Lines are addressed by `LINE:HASH` anchors | Superseded by 0023 |
| [0003](0003-stable-symbol-keys.md) | Symbols have stable keys and are updated by diff | Accepted |
| [0004](0004-per-repo-daemon.md) | One daemon per repository owns all state | Accepted |
| [0005](0005-verify-on-read.md) | Every result is checked against disk before it is returned | Superseded by 0028 |
| [0006](0006-gate-pipeline.md) | One gate pipeline with a single commit point | Accepted |
| [0007](0007-enforcement-through-host-hooks.md) | Rules reach native host tools through hooks | Superseded by 0025 |
| [0008](0008-reversible-secret-tokenization.md) | Secrets are tokenized reversibly, per session | Superseded by 0024 |
| [0009](0009-undo-journal.md) | Undo uses a file journal; the index is re-derived | Accepted |
| [0010](0010-tree-sitter-first.md) | Tree-sitter first, language servers as a later enrichment | Accepted |
| [0011](0011-no-model-calls.md) | Hexward never calls a model | Accepted |
| [0012](0012-hash-chained-logbook.md) | The logbook is hash-chained and anchored in git | Superseded by 0016 |
| [0013](0013-voice-and-personality.md) | Hexward has a voice, and models never hear it | Superseded by 0019 |
| [0014](0014-toml-only-config.md) | All configuration is TOML | Accepted |
| [0015](0015-truenorth-separation.md) | TrueNorth MCP is a development tool, not a dependency | Superseded by 0017 |
| [0016](0016-operational-logbook-and-evidence-export.md) | The logbook is an operational record with an evidence export | Superseded by 0027 |
| [0017](0017-compass-and-truenorth-boundary.md) | Hexward and TrueNorth have separate jobs and a documented contract | Accepted |
| [0018](0018-hexward-name.md) | The project is named Hexward | Accepted |
| [0019](0019-witchy-voice.md) | Hexward has a witchy voice, and models never hear it | Superseded by 0030 |
| [0020](0020-developer-decision-channel.md) | Developer decisions travel on a channel the agent cannot drive | Accepted |
| [0021](0021-protected-paths.md) | Hexward's own configuration and the host's hook settings are protected paths | Accepted |
| [0022](0022-project-trust.md) | Project configuration is trusted before it runs commands, and cannot loosen safety | Accepted |
| [0023](0023-keyed-line-anchors.md) | Line anchors use keyed hashes and ranges relocate together | Accepted |
| [0024](0024-session-tagged-secret-tokens.md) | Secret tokens carry a session tag, and literal token text is escaped | Accepted |
| [0025](0025-native-write-policy.md) | Hooks cover every native write and fail closed on private reads | Accepted |
| [0026](0026-apply-journal-recovery.md) | Change sets recover from an apply journal after a crash | Accepted |
| [0027](0027-logbook-store-and-anchors.md) | The logbook has its own store and records its head outside the repository | Accepted |
| [0028](0028-racy-freshness.md) | Freshness checks hash racy files, and results are honest about timing | Accepted |
| [0029](0029-symbol-references.md) | Models name symbols with a served text reference | Accepted |
| [0030](0030-full-occult-identity.md) | Hexward commits fully to an occult identity, everywhere a person reads | Accepted, amended by 0031 |
| [0031](0031-plain-where-it-matters.md) | Hexward keeps plain names where people act, install, and filter | Accepted |
