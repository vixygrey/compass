<!-- markdownlint-disable MD013 -->

# ADR-0016: The logbook is an operational record with an evidence export

**Status:** Superseded by [ADR-0027](0027-logbook-store-and-anchors.md)
**Supersedes:** [ADR-0012](0012-hash-chained-logbook.md)
**Refs:** [issue #1](https://github.com/vixygrey/hexward-mcp/issues/1)

## Context

ADR-0012 made the logbook a tamper-evident compliance record, anchored in git through commit trailers from M5 (capability F33).
On 2026-12-11, TrueNorth MCP refocused as a verification and provenance layer for agent-written code ([TrueNorth ADR-0023](https://github.com/vixygrey/truenorth-mcp/blob/main/specs/adr/0023-verification-and-provenance-focus.md)).
Its plan includes signed receipts bound to commits and a pull-request evidence check, aimed at the same regulated teams.
Two provenance systems from one author would confuse those buyers and duplicate work.
Hexward still holds facts no other tool has: which edits were made against a fresh view, which anchors were relocated, which rules ran, and who approved what.

## Decision

- The logbook stays an append-only, hash-chained table, as in ADR-0012, with the same contents and the same rule that it never records source text or secret values. `hexward grimoire verify` still detects edited or deleted entries.
- The logbook is Hexward's **operational record**. It feeds `hexward grimoire`, recaps, stats, and the watch view. Hexward makes no claim that it is compliance evidence.
- Hexward does **not** add commit trailers, git notes, signed receipts, or pull-request checks. Capability F33 (commit provenance) is retired, and its identifier is not reused.
- Hexward adds an **evidence export** (capability F37, M2): `hexward evidence export` writes selected logbook entries as JSON Lines in a published, versioned schema, from a given sequence number or time, either once or as a live stream.
  - Exported kinds: change set applied, undo, rule result, approval request and decision, verification result, hook decision.
  - Each record carries its logbook sequence number and chain hash, so a consumer can verify continuity.
  - Change set records carry paths, file hashes before and after, the anchors used with their freshness result (fresh or relocated), rule results, approval ids, the undo point id, and the session label.
- Verification command scopes become `change` (run after each change set) and `full` (run when `verify` is called with scope `full`). Hexward's verification is feedback for the agent's loop; it is not evidence. The commit-time scope that depended on the provenance hook is removed.

## Consequences

- Provenance tools, TrueNorth first among them, can include Hexward's facts in their own evidence without Hexward becoming an evidence system.
- The logbook's tamper evidence is now local only. That suffices for an operational record, and the threat model says so.
- The MLP loses F33. M2 gains F37, which is small because it is a projection of the logbook.
