<!-- markdownlint-disable MD013 -->

# ADR-0017: Hexward and TrueNorth have separate jobs and a documented contract

**Status:** Accepted
**Supersedes:** [ADR-0015](0015-truenorth-separation.md)
**Related:** [ADR-0007](0007-enforcement-through-host-hooks.md), [ADR-0016](0016-operational-logbook-and-evidence-export.md)
**Refs:** [issue #1](https://github.com/vixygrey/hexward-mcp/issues/1)

## Context

ADR-0015 described TrueNorth MCP as a development tool and not a dependency, at a time when TrueNorth was a general workflow runtime.
TrueNorth has since refocused as a verification and provenance layer for agent-written code ([TrueNorth ADR-0023](https://github.com/vixygrey/truenorth-mcp/blob/main/specs/adr/0023-verification-and-provenance-focus.md)).
It runs test commands itself and records the results, checks edits and commits through hooks on the same agent hosts Hexward targets, and plans signed receipts bound to commits.
Both projects have the same author and are often installed in the same repository, so their responsibilities and their meeting points need to be explicit.

## Decision

### Separate jobs

- **Hexward helps the agent read and change code correctly:** structural grounding, anchored edits, change sets and undo, content rules, approvals, secret tokenization, local-only files, codemods, impact analysis, leases, and the watch view.
- **TrueNorth proves what happened:** verification evidence it observed itself, tamper checks, receipts, and provenance tied to commits and pull requests.
- Hexward does not produce receipts, commit trailers, pull-request checks, or compliance claims.
- TrueNorth does not index code or edit files on the agent's behalf.

### Feedback and evidence

Hexward's verification commands give the agent **feedback**: fast runs after each change, affected tests only, and diagnostics mapped to editable lines.
TrueNorth's verification is **evidence**: committed commands whose results the server observed and bound to commits.
A project using both declares its feedback commands in `hexward.toml` and its evidence commands in TrueNorth, and may use the same commands in both.

### The contract

The projects meet in exactly two places, both documented and versioned:

1. **The evidence export** (ADR-0016). Hexward publishes what happened through its own tools, including edits applied through its MCP `edit` tool that a host's native-edit hooks never see. TrueNorth or any other provenance tool can consume it.
2. **Hook coexistence** on shared hosts:
   - Each tool installs its own hook entries; neither installs or edits the other's.
   - `hexward init --host` keeps other tools' entries byte-for-byte and adds Hexward's entries ahead of them for the same events. Hexward goes first because its hook redirects native edits to its MCP tool, and checks that follow should see the calls that remain.
   - Each hook returns only its own decision. Where a host combines several decisions, deny takes precedence over ask, and ask over allow. Some hosts run matching hooks concurrently; there, ordering has no effect and only this precedence applies.
   - `hexward doctor` lists other tools' hook entries per host and reports whether Hexward's entries come first.

### No code dependency

Neither project links, bundles, or requires the other.
Hexward is complete on its own, and its MCP server is built on the official Rust SDK (`rmcp`), as before.
Using TrueNorth while developing Hexward remains a development-workflow choice, as in ADR-0015.

## Consequences

- Hexward is positioned for developers and teams who use coding agents. Regulated teams that need evidence are served by TrueNorth, with Hexward as one of its sources.
- Changing the evidence export schema or the hook coexistence rules is a contract change, recorded in a new ADR and coordinated with TrueNorth.
- Edits made through Hexward become visible to provenance tools only through the evidence export. A host that supports hooks on MCP tools can also let TrueNorth check Hexward's `edit` calls directly; that is TrueNorth's choice to make.
