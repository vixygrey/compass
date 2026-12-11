<!-- markdownlint-disable MD013 -->

# ADR-0012: The logbook is hash-chained and anchored in git

**Status:** Superseded by [ADR-0016](0016-operational-logbook-and-evidence-export.md)

## Context

Teams in regulated industries need to show what an agent changed, which checks ran, and who approved what.
A plain local log can be edited without trace.

## Decision

- The logbook is an append-only table in the repository store. Each entry includes the hash of the previous entry, so editing or deleting an entry breaks the chain, which `hexward grimoire verify` detects.
- Entries record change sets (paths, before and after hashes, anchors used), rule results, approvals with the approver's decision, verification results, served-content summaries (paths, byte counts, tokens issued, withheld files), and hook decisions. They never record source text or secret values.
- From M5, an optional git hook adds commit trailers (`Hexward-Change:` and `Hexward-Logbook:`) naming the change sets in the commit and the chain head at commit time. Once pushed, this anchors the chain in shared history, so a later local rewrite is detectable.

## Consequences

- The logbook is tamper-evident, not tamper-proof: a local attacker can rewrite unanchored entries, and the docs say so.
- The logbook doubles as the source for recaps, stats, and the watch view.
