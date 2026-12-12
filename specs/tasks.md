<!-- markdownlint-disable MD013 -->

# Implementation Plan: Hexward

## Overview

This plan implements [requirements.md](requirements.md) following [design.md](design.md), milestone by milestone.
Groups 1–9 are M0 Salt, 10–15 are M1 Ward, and 16–19 are M2 Veil; together they are the MVP.
Groups 20–25 are M3 Augury, 26–28 are M4 Coven, and 29–33 are M5 Bloom; together they complete the MLP.

Every property-test task is mandatory: a milestone checkpoint passes only when all of its properties pass.
Each group lists what it depends on; no task depends on a component from a later milestone.

## Tasks

### M0 Salt

- [ ] 1. Workspace, store, and CI (M0)
  - Depends on: nothing
  - [x] 1.1 Create the Cargo workspace with every crate from the design (later crates as stubs), `rust-toolchain.toml`, and the CI matrix for macOS and Linux
    - Add CI scripts: crate milestone ordering, requirement-to-task coverage, property-to-task coverage, capability-to-requirement coverage, markdownlint, link checking
    - _Requirements: 19.5, 20.1, 20.5_
  - [x] 1.2 Implement the Writer_Task, Read_Pool, and blocking-call offloading
    - _Requirements: 3.1, 3.2, 3.3, 3.4_
  - [x] 1.3 Implement embedded migrations and schema version checks
    - _Requirements: 3.5, 3.6, 3.7_
  - [ ] 1.4 Property test: **Property 18: Writer order and migration atomicity**
    - _Validates: Requirements 3.2, 3.5, 3.6_

- [ ] 2. Protocol, daemon, and sessions (M0)
  - Depends on: 1
  - [ ] 2.1 Define the IPC protocol, envelope, error codes, and schema versioning in `hexward-protocol`
    - _Requirements: 2.4, 2.5, 2.6_
  - [ ] 2.2 Implement root detection, the daemon lock, startup, endpoint permissions, client auto-start, build-mismatch restarts, and idle exit
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.7, 1.10, 1.11_
  - [ ] 2.3 Implement the Session_Manager with per-session state and labels
    - _Requirements: 1.6, 1.8, 1.9_
  - [ ] 2.4 Property test: **Property 19: One daemon per repository**
    - _Validates: Requirements 1.1, 1.2, 1.3, 1.4_
  - [ ] 2.5 Property test: **Property 21: Envelopes are always well formed**
    - _Validates: Requirements 2.4, 2.5_

- [ ] 3. Walking, tiers, and the structural index (M0)
  - Depends on: 1
  - [ ] 3.1 Implement the ignore-aware walker, tier classification, file hashes, and per-file commit units with resume
    - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_
  - [ ] 3.2 Link the curated grammar set and per-language symbol, reference, import, export, test, and scope-naming queries
    - _Requirements: 5.1, 5.2, 5.3, 5.6, 5.7, 5.8_
  - [ ] 3.3 Implement re-index by diff with stable keys and rename detection
    - _Requirements: 5.4, 5.5_
  - [ ] 3.4 Property test: **Property 12: Tier classification is total and exclusive**
    - _Validates: Requirements 4.1, 4.2, 4.3_
  - [ ] 3.5 Property test: **Property 13: Interrupted indexing converges**
    - _Validates: Requirements 4.4, 4.5_
  - [ ] 3.6 Property test: **Property 10: Stable keys survive re-indexing**
    - _Validates: Requirements 5.4, 5.5_

- [ ] 4. Freshness (M0)
  - Depends on: 3
  - [ ] 4.1 Implement the startup scan, filesystem watching, git ref watching, and fallback scan
    - _Requirements: 6.1, 6.2, 6.3_
  - [ ] 4.2 Implement verify on read, the pending set with timeout, always-hash paths, and racy-file hashing
    - _Requirements: 6.4, 6.5, 6.6, 6.8_
  - [ ] 4.3 Property test: **Property 9: The index equals a fresh index**
    - _Validates: Requirements 4.3, 5.1, 6.1, 6.2_

- [ ] 5. Ledger and read tools (M0)
  - Depends on: 2, 4
  - [ ] 5.1 Implement the Ledger: recording, anchor resolution, prefix configuration, keyed hashes with the per-repository key, and persistence by session label
    - _Requirements: 12.1, 12.2, 12.3, 12.7, 12.8, 12.10_
  - [ ] 5.2 Implement `map` and `outline`, including content and opaque behavior and file tokens
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_
  - [ ] 5.3 Implement `read` by range and symbol, with limits and closest-match errors
    - _Requirements: 8.1, 8.2, 8.3, 8.4_
  - [ ] 5.4 Implement `find_symbol` with ranked suggestions and the grep hint, and symbol reference parsing and resolution
    - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_
  - [ ] 5.5 Implement `refs` with resolution labels and truncation reporting
    - _Requirements: 10.1, 10.2, 10.3, 10.4_
  - [ ] 5.6 Implement `grep` with anchors, limits, and typed pattern errors
    - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5_
  - [ ] 5.7 Property test: **Property 1: Anchors address duplicate lines exactly**
    - _Validates: Requirements 12.1, 12.2, 12.3, 12.7_
  - [ ] 5.8 Property test: **Property 14: Outlines reconstruct the file**
    - _Validates: Requirements 7.2, 7.4_
  - [ ] 5.9 Property test: **Property 15: Grounding never invents names**
    - _Validates: Requirements 9.1, 9.2, 9.4_
  - [ ] 5.10 Property test: **Property 16: Reference traversal equals breadth-first search**
    - _Validates: Requirements 10.1, 10.2, 10.4_
  - [ ] 5.11 Property test: **Property 17: Grep equals a reference scan**
    - _Validates: Requirements 11.1, 11.2, 11.3, 28.2_ (local-only exclusion is added in M2)
  - [ ] 5.12 Property test: **Property 49: Served hashes are keyed**
    - _Validates: Requirements 12.8_
  - [ ] 5.13 Drop every session's served lines for a file changed outside Hexward, and add the file-changed notice to the next result
    - _Requirements: 6.7_
  - [ ] 5.14 Property test: **Property 11: Queries reflect disk**
    - _Validates: Requirements 6.4, 6.7, 6.8_
  - [ ] 5.15 Property test: **Property 50: Symbol references round-trip**
    - _Validates: Requirements 5.8, 9.5_
  - [ ] 5.16 Property test: **Property 51: Resumed ledgers match disk**
    - _Validates: Requirements 1.9, 12.10_

- [ ] 6. Editing and the pipeline skeleton (M0)
  - Depends on: 5
  - [ ] 6.1 Implement the Pipeline with the resolve, stale, and apply steps and pass-through slots for later gates
    - _Requirements: 22.1, 22.2, 22.3, 22.4, 22.5, 22.6_
  - [ ] 6.2 Implement stale validation with windowed unique relocation of contiguous ranges
    - _Requirements: 12.4, 12.5, 12.9_
  - [ ] 6.3 Implement line edits, file operations, atomic writes, and returned anchors
    - _Requirements: 13.1, 13.2, 13.3, 13.4, 13.5, 13.6, 13.7_
  - [ ] 6.4 Implement ledger remapping from applied diffs
    - _Requirements: 12.6_
  - [ ] 6.5 Implement symbol-level edits
    - _Requirements: 14.1, 14.2, 14.3_
  - [ ] 6.6 Property test: **Property 2: Served positions stay true after edits**
    - _Validates: Requirements 12.6, 13.6, 22.9_
  - [ ] 6.7 Property test: **Property 3: Stale edits are rejected or uniquely relocated**
    - _Validates: Requirements 12.4, 12.5, 12.9_
  - [ ] 6.8 Property test: **Property 4: Edits match the line model**
    - _Validates: Requirements 13.1, 13.6, 14.3_
  - [ ] 6.9 Property test: **Property 5: Change sets are all or nothing**
    - _Validates: Requirements 13.2, 22.3, 22.4, 22.5, 22.7, 22.8_ (journal entries are asserted from M0 and logbook entries from M2)
  - [ ] 6.10 Property test: **Property 6: File operations keep the index one to one**
    - _Validates: Requirements 13.3, 13.4, 13.5_
  - [ ] 6.11 Property test: **Property 7: Symbol edits require a current body**
    - _Validates: Requirements 14.1, 14.2_
  - [ ] 6.12 Property test: **Property 8: The pipeline never touches files before apply**
    - _Validates: Requirements 22.1, 22.2, 22.3, 22.6_
  - [ ] 6.13 Implement the apply journal and crash recovery on daemon start
    - _Requirements: 22.7, 22.8_
  - [ ] 6.14 Defer re-validation of in-flight paths until the apply transaction commits
    - _Requirements: 22.9_

- [ ] 7. MCP adapter and library (M0)
  - Depends on: 5, 6
  - [ ] 7.1 Implement `hexward mcp` on `rmcp` with the M0 tools, server instructions, and text and JSON renderings
    - _Requirements: 2.1, 2.2, 2.3_
  - [ ] 7.2 Implement the model register renderer with no decoration
    - _Requirements: 2.7_
  - [ ] 7.3 Implement the library facade in client and embedded modes
    - _Requirements: 18.1, 18.2, 18.3, 18.4_
  - [ ] 7.4 Property test: **Property 22: Model-facing text has no decoration**
    - _Validates: Requirements 2.7_
  - [ ] 7.5 Property test: **Property 25: Library modes agree**
    - _Validates: Requirements 18.1, 18.4_

- [ ] 8. Configuration, voice, onboarding, and health (M0)
  - Depends on: 2 (8.1–8.3), 3 and 7 (8.4–8.6)
  - [ ] 8.1 Implement the Config_Loader layers, schemas, `explain`, all-or-nothing loading, live reload, the safety floor, and safety-key change announcements
    - _Requirements: 15.1, 15.2, 15.3, 15.4, 15.5, 15.6, 15.7_
  - [ ] 8.2 Implement the Message_Catalogue with `familiar`, `ritual`, `plain`, and `quiet` voices and the build-time fact check
    - Write the initial catalogue from the examples in docs/experience.md, with each message's class, and check `Acting` templates against the themed vocabulary
    - _Requirements: 17.1, 17.2, 17.3, 17.11_
  - [ ] 8.3 Implement terminal capability detection, glyph fallbacks, the delayed moon-phase spinner, the default `yozakura` theme, `--json` output, plain command names with themed aliases, and seasonal touches
    - _Requirements: 17.4, 17.5, 17.6, 17.7, 17.8, 17.9, 17.10_
  - [ ] 8.4 Implement `hexward init` with indexing progress and the sight card
    - _Requirements: 4.6, 16.1, 16.2_
  - [ ] 8.5 Implement `hexward status`
    - _Requirements: 16.3_
  - [ ] 8.6 Implement `hexward doctor` and `--fix`
    - _Requirements: 16.4, 16.5_
  - [ ] 8.7 Property test: **Property 20: Configuration precedence per key**
    - _Validates: Requirements 15.1, 15.2, 15.3, 15.4, 38.1, 38.5_ (pack layers are generated as empty until M5)
  - [ ] 8.8 Property test: **Property 23: Voices carry the same facts**
    - _Validates: Requirements 17.1, 17.2, 17.3, 17.11_
  - [ ] 8.9 Property test: **Property 24: Terminal capabilities are respected**
    - _Validates: Requirements 17.4, 17.5, 17.6_

- [ ] 9. Benchmark harness and M0 gate (M0)
  - Depends on: 7, 8
  - [ ] 9.1 Build test-support generators and the multi-language fixture corpus
    - _Requirements: 19.1, 19.2_
  - [ ] 9.2 Build the task-suite runner with and without Hexward, recording completion, edit failures, input, output, and cached tokens, and wall time
    - _Requirements: 19.3_
  - [ ] 9.3 Add integration tests with real git repositories and a scripted MCP client, and smoke tests for binary contents and static grammars
    - _Requirements: 19.6, 20.2, 20.3, 20.4, 20.6_
  - [ ] 9.4 Run the M0 benchmark gate and record results in docs/roadmap.md
    - _Requirements: 19.4_
  - [ ] 9.5 Checkpoint: M0 exit criterion in docs/roadmap.md

### M1 Ward

- [ ] 10. Rules engine (M1)
  - Depends on: 6, 8
  - [ ] 10.1 Implement path, pattern (`ast-grep-core`), dependency, rewrite-limit, and command rules with severities
    - _Requirements: 21.1, 21.2, 21.3, 21.4_
  - [ ] 10.2 Add the rules gate to the Pipeline, `hexward rules check`, and the example rule written by `hexward init`
    - _Requirements: 16.1, 21.5, 21.6, 21.7_
  - [ ] 10.3 Property test: **Property 26: Rules equal a reference matcher and block before apply**
    - _Validates: Requirements 21.2, 21.3, 21.5, 21.6_
  - [ ] 10.4 Add protected paths to the Pipeline: approval for configuration and host files, rejection for `.hexward/` and `.git/`
    - _Requirements: 21.8, 21.9_

- [ ] 11. Verification (M1)
  - Depends on: 6, 8
  - [ ] 11.1 Implement the Verifier: declared commands, modes, scopes, timeouts with process groups, trimming, and `on_blocking_failure`
    - _Requirements: 23.1, 23.2, 23.3, 23.4, 23.6, 23.8, 23.11_
  - [ ] 11.2 Add the `verify` tool with `change` and `full` scopes
    - _Requirements: 2.2, 23.5, 23.7_
  - [ ] 11.3 Property test: **Property 27: Verification outcomes follow mode and scope**
    - _Validates: Requirements 23.2, 23.3, 23.4, 23.6, 23.11_
  - [ ] 11.4 Implement `hexward trust`, trust checks before running declared commands, and trust recorded by `hexward init`
    - _Requirements: 16.6, 23.9, 23.10_
  - [ ] 11.5 Property test: **Property 48: Untrusted configuration neither runs commands nor loosens safety**
    - _Validates: Requirements 15.6, 23.9, 23.10_

- [ ] 12. Undo (M1)
  - Depends on: 6
  - [ ] 12.1 Implement the Journal, undo points, retention, and undo through the apply step
    - _Requirements: 24.1, 24.2, 24.5, 24.6_
  - [ ] 12.2 Implement conflict detection with the keep, undo anyway, or cancel decision and the unattended policy
    - _Requirements: 24.3, 24.4_
  - [ ] 12.3 Add the `undo` tool and `hexward undo`, applied through the Pipeline's gates
    - _Requirements: 2.2, 24.8_
  - [ ] 12.4 Property test: **Property 28: Undo is exact and never clobbers**
    - _Validates: Requirements 24.1, 24.2, 24.3, 24.4, 24.6, 24.8_

- [ ] 13. Approvals (M1)
  - Depends on: 6, 7, 10
  - [ ] 13.1 Implement the Approval_Gate: requests, digests, MCP elicitation, desktop notification, pending results, and `hexward approve` and `hexward deny`
    - _Requirements: 26.1, 26.2, 26.3, 26.4_
  - [ ] 13.2 Implement the unattended policy, pre-authorized classes, and approval expiry
    - _Requirements: 26.5, 26.6, 26.10_
  - [ ] 13.3 Property test: **Property 30: Approval-required changes never apply unapproved**
    - _Validates: Requirements 26.3, 26.4, 26.5, 26.6, 26.7, 26.10_ (logging is asserted against the in-memory event stream until the logbook lands in M2)
  - [ ] 13.4 Implement confirmation codes and the developer decision channel for approvals and undo conflicts
    - _Requirements: 24.7, 26.8, 26.9_
  - [ ] 13.5 Property test: **Property 46: Developer decisions need a developer channel**
    - _Validates: Requirements 24.7, 26.8, 26.9_

- [ ] 14. Host hooks (M1)
  - Depends on: 10, 13
  - [ ] 14.1 Implement `hexward hook` and the Claude Code adapter at full tier, with timeout fallbacks
    - _Requirements: 25.1, 25.2, 25.3, 25.4, 25.7, 25.12, 25.13, 25.14_
  - [ ] 14.2 Implement `hexward init --host` with install plans and diffs, coexistence with other tools' hooks, host tiers and hook order in docs and `hexward doctor`, and hook, rule, and undo point status in `hexward status` and `hexward doctor`
    - _Requirements: 16.3, 16.4, 25.5, 25.6, 25.8, 25.9, 25.10_
  - [ ] 14.3 Property test: **Property 29: Hook decisions equal policy**
    - _Validates: Requirements 25.1, 25.2, 25.3, 25.4, 25.12, 28.4, 28.6_ (local-only cases are added in M2)
  - [ ] 14.4 Property test: **Property 45: Host installs preserve other tools' hooks**
    - _Validates: Requirements 25.8_
  - [ ] 14.5 Deny native writes to protected paths
    - _Requirements: 25.11_
  - [ ] 14.6 Property test: **Property 47: Protected paths change only with approval**
    - _Validates: Requirements 21.8, 21.9, 25.11_

- [ ] 15. M1 gate and checkpoint (M1)
  - Depends on: 10, 11, 12, 13, 14
  - [ ] 15.1 Run the M1 benchmark gate and record results
    - _Requirements: 19.4_
  - [ ] 15.2 Checkpoint: M1 exit criterion in docs/roadmap.md

### M2 Veil (MVP)

- [ ] 16. Secret tokenization (M2)
  - Depends on: 6, 7
  - [ ] 16.1 Implement detectors, the allowlist, and the per-session vault
    - _Requirements: 27.1, 27.2, 27.3, 27.6_
  - [ ] 16.2 Add tokenization to the response path and detokenization and unknown-token rejection to the Pipeline; hash original lines in the Ledger
    - _Requirements: 27.4, 27.5, 27.7_
  - [ ] 16.3 Property test: **Property 31: Tokenization round trips**
    - _Validates: Requirements 27.1, 27.2, 27.4, 27.7, 27.8, 27.9_
  - [ ] 16.4 Property test: **Property 32: Unknown tokens are rejected**
    - _Validates: Requirements 27.5, 27.10_
  - [ ] 16.5 Implement vault tags with resume-window retention, literal token escaping, and per-line tokenization of multi-line secrets
    - _Requirements: 27.8, 27.9, 27.10_

- [ ] 17. Local-only files (M2)
  - Depends on: 5, 14
  - [ ] 17.1 Implement withheld notices in every serving path, grep exclusion counts, and edit rejection
    - _Requirements: 28.1, 28.2, 28.3, 28.5_
  - [ ] 17.2 Extend the hook adapter to deny native reads of local-only files, also from configuration alone when the daemon is unreachable
    - _Requirements: 28.4, 28.6_
  - [ ] 17.3 Property test: **Property 33: Local-only files are never served**
    - _Validates: Requirements 28.1, 28.3, 28.5_

- [ ] 18. Logbook and evidence export (M2)
  - Depends on: 6, 13
  - [ ] 18.1 Implement hash-chained entries for every required event, without source text or secrets
    - _Requirements: 15.7, 22.4, 26.7, 29.1, 29.2, 29.3_
  - [ ] 18.2 Implement `hexward logbook`, filters, export, and `verify`
    - _Requirements: 29.4, 29.5_
  - [ ] 18.3 Property test: **Property 34: The logbook is complete and tamper-evident**
    - _Validates: Requirements 29.1, 29.2, 29.3, 29.4, 29.7, 29.8_
  - [ ] 18.4 Implement `hexward evidence export` with the versioned record schema, starting points, and `--follow`
    - _Requirements: 41.1, 41.2, 41.3, 41.4, 41.5, 41.6_
  - [ ] 18.5 Property test: **Property 44: The evidence export is a faithful projection**
    - _Validates: Requirements 41.1, 41.2, 41.4, 41.5_
  - [ ] 18.6 Keep the logbook in its own store, record chain heads outside the repository, and add `hexward logbook anchor` and head checks in `verify`
    - _Requirements: 29.4, 29.6, 29.7, 29.8_

- [ ] 19. MVP release (M2)
  - Depends on: 15, 16, 17, 18
  - [ ] 19.1 Complete MVP documentation: install, host setup, configuration reference, rules cookbook, and `hexward doctor` coverage
  - [ ] 19.2 Run the M2 benchmark gate and publish the MVP task-suite results
    - _Requirements: 19.4_
  - [ ] 19.3 Checkpoint: M2 exit criterion in docs/roadmap.md; tag v0.3

### M3 Augury

- [ ] 20. Structural codemods (M3)
  - Depends on: 10, 16
  - [ ] 20.1 Implement `apply_pattern` preview and apply through the Pipeline with the file-count approval threshold
    - _Requirements: 2.2, 30.1, 30.2, 30.3, 30.4, 30.5_
  - [ ] 20.2 Property test: **Property 35: Codemod preview equals apply**
    - _Validates: Requirements 30.1, 30.2, 30.3, 30.4_

- [ ] 21. Impact and affected tests (M3)
  - Depends on: 5, 11
  - [ ] 21.1 Implement the Impact_Analyzer: changed symbols, callers, public API changes, test identification, conventions, and `hexward coverage import`
    - _Requirements: 2.2, 31.1, 31.2, 31.3_
  - [ ] 21.2 Implement affected-test selection templates in the Verifier
    - _Requirements: 31.4, 31.5_
  - [ ] 21.3 Property test: **Property 36: Impact equals reference reachability**
    - _Validates: Requirements 31.1, 31.3_

- [ ] 22. Change review (M3)
  - Depends on: 12, 18, 21
  - [ ] 22.1 Implement the Reviewer and its JSON, approval card, and Markdown renderings; add `review` to edit results and approval cards
    - _Requirements: 2.2, 26.2, 32.1, 32.2, 32.3, 32.4_
  - [ ] 22.2 Property test: **Property 37: Reviews are deterministic**
    - _Validates: Requirements 32.1, 32.2_

- [ ] 23. Edit-ready diagnostics (M3)
  - Depends on: 11
  - [ ] 23.1 Implement parsers for cargo JSON, `tsc`, ESLint JSON, `pytest`, Go, and the generic form, with symbol and anchor mapping
    - _Requirements: 33.1, 33.2, 33.3, 33.4_
  - [ ] 23.2 Property test: **Property 38: Diagnostics map to real anchors**
    - _Validates: Requirements 33.1, 33.2_

- [ ] 24. Budgeted context (M3)
  - Depends on: 5, 21
  - [ ] 24.1 Implement the Context_Builder with deterministic ranking, reference-tokenizer budgeting, and the omitted list
    - _Requirements: 2.2, 34.1, 34.2, 34.3, 34.4, 34.5_
  - [ ] 24.2 Property test: **Property 39: Context fits its budget**
    - _Validates: Requirements 34.2, 34.3, 34.4_

- [ ] 25. M3 gate and checkpoint (M3)
  - Depends on: 20, 21, 22, 23, 24
  - [ ] 25.1 Run the M3 benchmark gate, including multi-file refactor tasks and affected-test timing
    - _Requirements: 19.4_
  - [ ] 25.2 Checkpoint: M3 exit criterion in docs/roadmap.md

### M4 Coven

- [ ] 26. Leases (M4)
  - Depends on: 2, 6
  - [ ] 26.1 Implement leases, conflicts, expiry with activity renewal, implicit leases, release on session end, and the `lease` and `release` tools
    - _Requirements: 2.2, 35.1, 35.2, 35.5, 35.6_
  - [ ] 26.2 Add the lease gate to the Pipeline with advisory and enforced modes
    - _Requirements: 35.3, 35.4_
  - [ ] 26.3 Property test: **Property 40: Leases never conflict in enforced mode**
    - _Validates: Requirements 35.1, 35.2, 35.3, 35.6_

- [ ] 27. Watch (M4)
  - Depends on: 13, 18, 22, 26
  - [ ] 27.1 Implement `hexward watch`: feed, moments, coven view, counters, approvals, themes, and voices, per docs/experience.md
    - _Requirements: 36.1, 36.5_
  - [ ] 27.2 Implement one-key approvals, diff and review views, confirmed undo, and input responsiveness under load
    - _Requirements: 36.2, 36.3_
  - [ ] 27.3 Implement plain streaming mode
    - _Requirements: 36.4_
  - [ ] 27.4 Property test: **Property 41: Watch state is a pure fold**
    - _Validates: Requirements 36.1_

- [ ] 28. M4 gate and checkpoint (M4)
  - Depends on: 26, 27
  - [ ] 28.1 Run the two-agent task suite and watch rendering benchmarks
    - _Requirements: 19.4_
  - [ ] 28.2 Checkpoint: M4 exit criterion in docs/roadmap.md

### M5 Bloom (MLP)

- ~~29. Commit provenance (M5)~~ Retired: commit provenance was retired by [ADR-0016](../docs/decisions/0016-operational-logbook-and-evidence-export.md). This number is not reused.

- [ ] 30. Policy packs (M5)
  - Depends on: 8, 10
  - [ ] 30.1 Implement pack loading by built-in name, installed name, and path, with override reporting
    - _Requirements: 38.1, 38.2, 38.5_
  - [ ] 30.2 Write the built-in starter packs with heuristic labels
    - _Requirements: 38.3_
  - [ ] 30.3 Implement `hexward pack add`, `list`, and `show`
    - _Requirements: 38.4_

- [ ] 31. Stats and recaps (M5)
  - Depends on: 18
  - [ ] 31.1 Implement session recaps with tarot cards and their closing lines, `hexward recap`, and `hexward stats`, all derived from the logbook
    - _Requirements: 39.1, 39.2, 39.3, 39.4, 39.5, 39.6_
  - [ ] 31.2 Property test: **Property 43: Stats agree with the logbook**
    - _Validates: Requirements 39.1, 39.2, 39.5_
  - [ ] 31.3 Property test: **Property 52: Every reading draws exactly one card**
    - _Validates: Requirements 39.6_

- [ ] 32. Polish and Windows (M5)
  - Depends on: 8, 27
  - [ ] 32.1 Ship the `yozakura`, `higanbana`, `carmilla`, `belladonna`, `bloodmoon`, `nosferatu`, `bone`, and `mono` themes in light and dark variants
    - _Requirements: 40.1_
  - [ ] 32.2 Generate shell completions and man pages led by each command's plain name, listing its themed alias
    - _Requirements: 40.2_
  - [ ] 32.3 Port the daemon to named pipes and file watching on Windows, and add Windows to CI
    - _Requirements: 20.5, 40.3, 40.4_

- [ ] 33. MLP release (M5)
  - Depends on: 30, 31, 32
  - [ ] 33.1 Run the MLP benchmark gate, publish results, and replace every headline target in docs/roadmap.md with a measured value
    - _Requirements: 19.4_
  - [ ] 33.2 Checkpoint: M5 exit criterion in docs/roadmap.md; tag v1.0

## Notes

- Property tests run at least 256 cases each and are mandatory.
- Benchmark gates record measurements; they do not fail the build on a target. Decisions they trigger are recorded in docs/open-questions.md.
- Checkpoints are groups 9.5, 15.2, 19.3, 25.2, 28.2, and 33.2. The MVP ships at 19.3 and the MLP at 33.2.
