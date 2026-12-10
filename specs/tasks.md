<!-- markdownlint-disable MD013 -->

# Implementation Plan: Compass

## Overview

This plan implements [requirements.md](requirements.md) following [design.md](design.md), in Rust, milestone by milestone. Tasks 1 to 11 are Milestone 0, 12 to 14 are M1, 15 to 18 are M2, and 19 to 22 are M3; together they are the Minimum Lovable Product. Tasks 23 to 40 are Milestones 4 to 8, and task 41 is the post-MLP consolidation feature. Each milestone ends with its benchmark gate and a checkpoint.

Property-test tasks are marked optional with `*`. Each one implements exactly one correctness property from the design with `proptest`, at least 256 cases.

One sequencing note departs from the overview's feature list: a baseline pattern-based Redaction_Filter and Egress_Audit record are built in Milestone 0 (task 3.3), because the M0 reference adapter already sends data to a cloud model. The full #40 and #43 features (reflex-assisted detection, air-gap, `privacy-report`) land in Milestone 5 as planned.

## Tasks

- [ ] 1. Workspace and storage foundation (M0)
  - [ ] 1.1 Create the Cargo workspace and CI
    - Create the crates listed in the design's workspace layout, with stubs for later-milestone crates
    - Add the CI matrix for macOS, Linux, and Windows running unit and property tests
    - Add a dependency-tree check that fails if TrueNorth or any MCP-integration crate is linked
    - _Requirements: 61.8, 62.2, 62.5_
  - [ ] 1.2 Implement the Writer_Task and Read_Pool
    - One dedicated writer thread draining a FIFO queue, single-op and batch transactions, read-only pooled connections, WAL mode, all SQLite calls off the async runtime
    - _Requirements: 4.1, 4.2, 4.3, 4.4_
  - [ ] 1.3 Implement the Repo_Lock and Global_Writer_Lock
    - Lock files with OS advisory locking, holder PID and start time, read-only attach or decline when held, stale-holder reclaim
    - _Requirements: 4.5, 4.6, 4.7_
  - [ ] 1.4 Implement versioned migrations
    - Embedded numbered migrations, one transaction each through the writer, `schema_meta.version`, refuse write-open on a newer version
    - _Requirements: 4.8, 4.9, 4.10_
  - [ ]\* 1.5 Write property test for writer ordering
    - **Property 7: The writer applies requests in submission order**
    - **Validates: Requirements 4.2**
  - [ ]\* 1.6 Write property test for migration atomicity
    - **Property 8: Migrations are atomic**
    - **Validates: Requirements 4.9**

- [ ] 2. Spinal loop core (M0)
  - [ ] 2.1 Implement the Tool trait, ToolClass, registry, and echo tool
    - _Requirements: 1.2, 1.6_
  - [ ] 2.2 Implement `SpinalLoop::run_turn` and the hook registry
    - Dispatch loop, typed error observations, turn and session state, the hook points from the design
    - _Requirements: 1.1, 1.3, 1.4, 1.7_
  - [ ] 2.3 Implement the Spinal_Stream
    - Append-only JSONL per session with the `SpinalEvent` enum, excerpts and hashes instead of large source text
    - _Requirements: 1.5_
  - [ ]\* 2.4 Write property test for dispatch and error observations
    - **Property 1: Every tool call is dispatched and every error becomes an observation**
    - **Validates: Requirements 1.1, 1.4**
  - [ ]\* 2.5 Write property test for the Spinal_Stream
    - **Property 2: The Spinal_Stream is complete and append-only**
    - **Validates: Requirements 1.5**

- [ ] 3. Reasoning provider and egress baseline (M0)
  - [ ] 3.1 Implement the internal message schema, `ReasoningProvider` trait, and SSE transport
    - Include a fake adapter test proving a second adapter needs no loop change
    - _Requirements: 2.1, 2.2, 2.4_
  - [ ] 3.2 Implement the Anthropic reference adapter
    - Schema mapping both ways, `base_url`, buffered tool calls discarded on malformed responses, typed failure and timeout errors
    - _Requirements: 2.3, 2.5, 2.6, 2.7_
  - [ ] 3.3 Implement the egress middleware baseline
    - Pattern-based redaction of keys, tokens, and private IPs before every request, and an append-only egress record of destination, size, and redaction count
    - _Requirements: 17.6, 39.2, 39.3, 39.5_
  - [ ]\* 3.4 Write property test for provider normalization
    - **Property 3: Provider normalization round trip**
    - **Validates: Requirements 2.1**
  - [ ]\* 3.5 Write property test for malformed responses
    - **Property 4: Malformed responses yield no tool calls**
    - **Validates: Requirements 2.6**

- [ ] 4. Configuration, credentials, and token counting (M0)
  - [ ] 4.1 Implement the Config_Loader formats and parsers
    - YAML, TOML, JSON, JSONL into typed structs, `serde_yaml_ng` and `serde-yaml-bw` by source trust, all-or-nothing loading with file, field, and reason errors
    - _Requirements: 14.1, 14.2, 14.3, 14.4, 14.6, 14.7_
  - [ ] 4.2 Implement layered precedence and `explain`
    - _Requirements: 16.1, 16.2, 16.3_
  - [ ] 4.3 Implement provider tier config and credential references
    - `[reasoning]`, `[reflex]`, `[embedder]` blocks, local defaults for unset tiers, `env:` and `keychain:` references only, refusal of literal secrets
    - _Requirements: 17.1, 17.2, 17.3, 17.4_
  - [ ] 4.4 Implement the Credential_Store and `compass auth`
    - `keyring` per platform, announced encrypted-file fallback, environment-variable references, no plaintext secrets
    - _Requirements: 17.5, 18.1, 18.2, 18.3, 18.4_
  - [ ] 4.5 Implement the Reference_Tokenizer and basic Token_Ledger
    - Pinned `cl100k_base` via `tiktoken-rs`, reported versus estimated tokens, estimate labels, no remote counting
    - _Requirements: 20.1, 20.2, 20.3, 20.4, 20.5_
  - [ ]\* 4.6 Write property test for hardened YAML parsing
    - **Property 28: Hardened YAML parsing is bounded**
    - **Validates: Requirements 14.4**
  - [ ]\* 4.7 Write property test for config precedence
    - **Property 30: Config precedence per key**
    - **Validates: Requirements 16.1, 16.2, 16.3**
  - [ ]\* 4.8 Write property test for secret handling
    - **Property 31: Secrets never appear in config or on disk in plaintext**
    - **Validates: Requirements 17.3, 17.4, 18.4**
  - [ ]\* 4.9 Write property test for usage recording
    - **Property 33: Reported usage wins, estimates are flagged**
    - **Validates: Requirements 20.1, 20.2**

- [ ] 5. Indexer (M0)
  - [ ] 5.1 Implement tier classification and the ignore-aware walker
    - _Requirements: 5.2, 5.3, 5.4, 5.5_
  - [ ] 5.2 Implement the grammar set
    - Statically linked core grammars, runtime grammar loading with the single-binary warning
    - _Requirements: 5.7, 5.8_
  - [ ] 5.3 Implement per-file indexing
    - Symbols, relationships, imports, symbol body hashes, file-level hash, one write op per file
    - _Requirements: 5.1_
  - [ ] 5.4 Implement N-hop traversal with recursive CTEs
    - _Requirements: 5.9_
  - [ ] 5.5 Implement History from `gitoxide` reads
    - _Requirements: 5.6, 51.1_
  - [ ]\* 5.6 Write property test for tier classification
    - **Property 9: Tier classification is total, exclusive, and respects ignore rules**
    - **Validates: Requirements 5.2, 5.3, 5.4, 5.5**
  - [ ]\* 5.7 Write property test for symbol rows
    - **Property 10: Symbol rows match the source**
    - **Validates: Requirements 5.1**
  - [ ]\* 5.8 Write property test for graph traversal
    - **Property 11: Graph traversal equals the reference model**
    - **Validates: Requirements 5.9**

- [ ] 6. Ledger, grep, folding, and grounding (M0)
  - [ ] 6.1 Implement the Content_Hash_Ledger
    - File-level hashes, packed served-line sets per file and session, prefix resolution among served hashes, ambiguity rejection, `drop_served`
    - _Requirements: 9.1, 9.3, 9.4, 9.5, 9.6, 9.8_
  - [ ] 6.2 Implement served-line plumbing
    - `ServedLine` in observations and the `after_tool_call` hook that records hashes
    - _Requirements: 6.3, 8.2, 9.2_
  - [ ] 6.3 Implement the Grep_Engine
    - _Requirements: 8.1, 8.3, 8.4_
  - [ ] 6.4 Implement the Folder
    - Folded views, symbol bodies, content-indexed ranges, `folded_eager_unfold` mode
    - _Requirements: 6.1, 6.2, 6.4, 6.5_
  - [ ] 6.5 Implement the Grounding_Service and `query_symbols`
    - _Requirements: 7.1, 7.2, 7.3_
  - [ ]\* 6.6 Write property test for returned-line hashes
    - **Property 13: Every returned line carries a recorded hash**
    - **Validates: Requirements 6.3, 8.2, 9.2**
  - [ ]\* 6.7 Write property test for grep
    - **Property 15: Grep equals a reference scan**
    - **Validates: Requirements 8.1, 8.3**
  - [ ]\* 6.8 Write property test for folding
    - **Property 12: Folding round trip**
    - **Validates: Requirements 6.1, 6.2**
  - [ ]\* 6.9 Write property test for grounding
    - **Property 14: Grounding never invents or denies indexed symbols**
    - **Validates: Requirements 7.1, 7.2**
  - [ ]\* 6.10 Write property test for file-level hashes
    - **Property 16: File-level hashes track content**
    - **Validates: Requirements 9.1**
  - [ ]\* 6.11 Write property test for prefix resolution
    - **Property 17: Prefix resolution is exact and served-only**
    - **Validates: Requirements 9.4, 9.5, 9.8**
  - [ ]\* 6.12 Write property test for served-hash invalidation
    - **Property 18: External changes invalidate served hashes**
    - **Validates: Requirements 9.6**

- [ ] 7. Edit engine and change sets (M0)
  - [ ] 7.1 Implement edit operations and rejection rules
    - Replace, remove, insert; unserved-line and whole-file-rewrite rejection; `similar`-based line changes
    - _Requirements: 10.1, 10.2, 10.4, 10.5_
  - [ ] 7.2 Implement stale-context validation
    - Re-hash targets and anchors on disk, reject on mismatch, no file locks, a notification hook for the Context_Firewall
    - _Requirements: 11.1, 11.2, 11.3, 11.4_
  - [ ] 7.3 Implement change-set application
    - One Writer_Task batch, temp files and restore journal, index and ledger updates in the same transaction, returned new-line hashes recorded as served
    - _Requirements: 10.3, 12.1, 12.2, 12.3_
  - [ ] 7.4 Implement create, delete, and move
    - Create collision rejection, hash-validated delete routed as a Sink, rename recorded once without re-hashing
    - _Requirements: 12.4, 12.5, 12.6_
  - [ ]\* 7.5 Write property test for edit operations
    - **Property 19: Edits match the line model and return usable hashes**
    - **Validates: Requirements 10.1, 10.3**
  - [ ]\* 7.6 Write property test for edit rejection
    - **Property 20: Unserved lines and whole-file rewrites are rejected**
    - **Validates: Requirements 10.2, 10.4**
  - [ ]\* 7.7 Write property test for stale context
    - **Property 21: Stale context is always rejected**
    - **Validates: Requirements 11.1, 11.2**
  - [ ]\* 7.8 Write property test for change-set atomicity
    - **Property 22: Change sets are all or nothing**
    - **Validates: Requirements 12.1, 12.2**
  - [ ]\* 7.9 Write property test for create and delete
    - **Property 24: Create and delete keep the index one to one**
    - **Validates: Requirements 12.4, 12.5**
  - [ ]\* 7.10 Write property test for moves
    - **Property 25: Moves preserve identity**
    - **Validates: Requirements 12.6**

- [ ] 8. Index validation and onboarding (M0)
  - [ ] 8.1 Implement startup scan and verify on read
    - Size and mtime pre-check, hash comparison, re-parse on change, pending set, always-hash paths, verify before every query result
    - _Requirements: 7.4, 13.1, 13.4, 13.5, 13.6_
  - [ ] 8.2 Implement git ref watching
    - Watch `.git/HEAD` and refs, scoped re-scan of the commit diff, fallback scan
    - _Requirements: 13.2, 13.3_
  - [ ] 8.3 Implement `compass init`
    - Preflight report, `.compass/` and `.gitignore`, minimal commented config, `global.db` creation under the Global_Writer_Lock, initial build with progress
    - _Requirements: 15.1, 15.2, 15.3, 15.4, 15.5, 15.8_
  - [ ] 8.4 Make the initial build resumable
    - _Requirements: 15.6, 15.7_
  - [ ]\* 8.5 Write property test for index equivalence
    - **Property 23: The index equals a fresh index of the tree**
    - **Validates: Requirements 12.3, 13.1, 15.5, 37.4**
  - [ ]\* 8.6 Write property test for verify on read
    - **Property 26: Queries reflect disk**
    - **Validates: Requirements 7.4, 13.4**
  - [ ]\* 8.7 Write property test for interrupted builds
    - **Property 29: Interrupted builds converge**
    - **Validates: Requirements 15.6, 15.7**

- [ ] 9. TUI shell and basic headless frontend (M0)
  - [ ] 9.1 Implement the TUI event loop, reducer, and core panels
    - _Requirements: 19.1, 19.2, 19.3, 19.4_
  - [ ] 9.2 Implement theme loading, `NO_COLOR`, and capability detection
    - _Requirements: 19.5, 19.6, 19.7_
  - [ ] 9.3 Implement the non-TTY frontend emitting JSONL events
    - _Requirements: 60.1_
  - [ ]\* 9.4 Write property test for the UI reducer
    - **Property 32: UI state is a pure fold of events**
    - **Validates: Requirements 19.3**

- [ ] 10. Benchmark harness bootstrap (M0)
  - [ ] 10.1 Build the test-support generators, `criterion` harness, and fixture corpus
    - _Requirements: 61.1, 61.2_
  - [ ] 10.2 Build the Task_Suite runner and plain-wrapper baseline
    - _Requirements: 61.4, 61.6_
  - [ ] 10.3 Implement the M0 benchmark gate
    - Folding reduction and reach with completion quality, Reference_Tokenizer estimate error, ledger size and re-validation latency including a large branch switch
    - _Requirements: 61.5_
  - [ ] 10.4 Add build smoke tests
    - Core runs in a clean container with nothing else installed, grammars statically linked, C toolchain needed only at build time
    - _Requirements: 62.1, 62.3_

- [ ] 11. Checkpoint: Milestone 0 exit
  - Run all tests and the M0 gate, confirm the M0 exit criterion in the overview (init, layered config, keychain credentials, map, fold, query, hash-validated edit rejected on disk change, echo round trip), record results, and ask the user if questions arise.

- [ ] 12. Reflex provider (M1)
  - [ ] 12.1 Implement the `ReflexProvider` trait and the local Candle default
    - Output validation, deadlines, no network on the local path
    - _Requirements: 3.1, 3.2, 3.3, 3.5_
  - [ ] 12.2 Implement cloud reflex adapters on the shared transport
    - Every request passes the egress middleware from task 3.3
    - _Requirements: 3.4_
  - [ ] 12.3 Implement the escalation helper and fallback recording
    - _Requirements: 3.6, 3.7, 3.8_
  - [ ]\* 12.4 Write property test for reflex outputs
    - **Property 5: Reflex outputs are well formed**
    - **Validates: Requirements 3.1, 3.2**
  - [ ]\* 12.5 Write property test for gate independence
    - **Property 6: Reflex outputs never change a deterministic gate**
    - **Validates: Requirements 3.6, 23.4, 43.5**

- [ ] 13. Reflex features (M1)
  - [ ] 13.1 Implement the Triage_Service and high-risk gate
    - _Requirements: 25.1, 25.2, 25.3, 25.4_
  - [ ] 13.2 Implement the Skill_Injector mechanism
    - _Requirements: 26.1, 26.2, 26.3, 26.5_
  - [ ] 13.3 Implement Memory_Triage with prune stubs and `show_pruned`
    - _Requirements: 22.1, 22.2, 22.3, 22.4, 22.5, 22.6, 22.7_
  - [ ] 13.4 Implement the Circuit_Breaker
    - _Requirements: 23.1, 23.2, 23.3, 23.4_
  - [ ] 13.5 Implement the Prefetcher
    - _Requirements: 21.1, 21.2, 21.3, 21.4, 21.5, 21.6_
  - [ ] 13.6 Implement the Sparklines panel
    - _Requirements: 24.1, 24.2, 24.3_
  - [ ]\* 13.7 Write property test for speculation
    - **Property 34: Speculation is bounded and invisible on a miss**
    - **Validates: Requirements 21.2, 21.3, 21.4, 21.5**
  - [ ]\* 13.8 Write property test for pruning
    - **Property 35: Pruning is reversible**
    - **Validates: Requirements 22.2, 22.3, 22.4, 22.6**
  - [ ]\* 13.9 Write property test for the circuit breaker
    - **Property 36: The circuit breaker halts only on confirmation**
    - **Validates: Requirements 23.2, 23.3, 23.4**
  - [ ]\* 13.10 Write property test for skill injection
    - **Property 37: Injected skills are the class set plus core**
    - **Validates: Requirements 26.2, 26.3**
  - [ ] 13.11 Implement the M1 benchmark gate
    - Labeled intent-routing set, on-device triage latency, misrouting rate, cloud end-to-end latency recorded separately
    - _Requirements: 61.3, 61.5_

- [ ] 14. Checkpoint: Milestone 1 exit
  - Run all tests and the M1 gate, re-run the Task_Suite, confirm routing, triage, and the circuit breaker work with a measured fallback when the provider is unavailable, and ask the user if questions arise.

- [ ] 15. Schemas and search (M2)
  - [ ] 15.1 Implement `schemars` schema generation and validation
    - _Requirements: 3.2, 14.5_
  - [ ] 15.2 Implement the `SearchEngine` and `VectorStore` traits and adapt grep
    - _Requirements: 28.1, 29.1_
  - [ ] 15.3 Implement the `Embedder` trait, local Candle embedder, and lazy embedding
    - Model-id keyed vectors with re-embedding on model change, embedding only for files whose hash changed
    - _Requirements: 27.1, 27.3, 27.4, 27.5, 27.6, 29.2, 29.3_
  - [ ] 15.4 Implement Fusion, the fan-out default, and the Search_Router
    - _Requirements: 28.2, 28.3, 28.4, 28.5, 28.6_
  - [ ]\* 15.5 Write property test for typed config and validated output
    - **Property 27: Typed config and validated output round trip**
    - **Validates: Requirements 14.2, 14.5, 14.6, 49.1**
  - [ ]\* 15.6 Write property test for fusion
    - **Property 38: Fusion equals the reference RRF**
    - **Validates: Requirements 28.3, 28.4**
  - [ ]\* 15.7 Write property test for embedding hygiene
    - **Property 39: Embeddings are lazy and never mixed**
    - **Validates: Requirements 27.4, 27.5, 29.2**

- [ ] 16. Compiled skills and recall, slice A (M2)
  - [ ] 16.1 Add the skill and memory schema and read-only global attachment
    - `compiled_skill`, `skill_edge`, `skill_symbol`, `skill_stats`, FTS5 tables; `global.db` attached read-only on every pooled connection
    - _Requirements: 30.13_
  - [ ] 16.2 Implement the Check_Registry
    - _Requirements: 30.17_
  - [ ] 16.3 Implement Skill_Source parsers for TOML, YAML, and Markdown with front matter
    - _Requirements: 30.6_
  - [ ] 16.4 Implement `compass skill sync` and `compass skills`
    - Directory-based scope, all rejection rules and the repo-path warning, normalization and source hashing, retirement, per-scope transactions with the Global_Writer_Lock, non-zero exit on a partial sync
    - _Requirements: 30.1, 30.2, 30.3, 30.4, 30.5, 30.7, 30.8, 30.9, 30.10, 30.11, 30.12_
  - [ ] 16.5 Implement the FTS5 engine and the Recall_Engine
    - Local embedding of the objective, FTS5 plus vectors through the traits, fusion, top K, keyword-only fallback, per-stage latency
    - _Requirements: 30.14, 30.15, 30.16_
  - [ ] 16.6 Switch the Skill_Injector to Compiled_Skills
    - _Requirements: 26.4_
  - [ ]\* 16.7 Write property test for skill compilation
    - **Property 40: Skill compilation round trips and is idempotent**
    - **Validates: Requirements 30.1, 30.6, 30.9**
  - [ ]\* 16.8 Write property test for invalid sources
    - **Property 41: Invalid or misplaced sources never change the store**
    - **Validates: Requirements 30.2, 30.3, 30.4, 30.5, 30.7**
  - [ ]\* 16.9 Write property test for retirement
    - **Property 42: Removed sources retire**
    - **Validates: Requirements 30.10**
  - [ ]\* 16.10 Write property test for per-scope sync
    - **Property 43: Sync is atomic per scope and converges**
    - **Validates: Requirements 30.11, 30.12**
  - [ ]\* 16.11 Write property test for the global store
    - **Property 44: The global store holds only authored content**
    - **Validates: Requirements 30.13, 54.18**

- [ ] 17. Implement the M2 benchmark gate
  - Live grep latency, retrieval relevance on the labeled query set, recall latency per stage, and the first net-token comparison on the Task_Suite
  - _Requirements: 61.3, 61.5_

- [ ] 18. Checkpoint: Milestone 2 exit
  - Run all tests and the M2 gate, confirm search returns correct fused results with the router disabled, confirm the seam check (search layer reaches only the traits), re-run the Task_Suite, and ask the user if questions arise.

- [ ] 19. Sandbox (M3)
  - [ ] 19.1 Implement the `SandboxProvider` trait, Docker backend, and image lifecycle
    - _Requirements: 31.1, 31.4, 31.5, 31.6_
  - [ ] 19.2 Implement overlay mounts, dispose modes, limits, network policy, timeouts, parallel sandboxes, and output streaming
    - _Requirements: 31.2, 31.3, 32.1, 32.2, 32.3, 32.4, 32.5_
  - [ ] 19.3 Wire opt-in microsandbox and user-owned cloud backends
    - Behind config and Cargo features, with cloud transfers through the egress middleware
    - _Requirements: 31.7, 31.8_
  - [ ] 19.4 Implement execution refusal when no container engine is present
    - _Requirements: 31.9, 62.4_
  - [ ] 19.5 Write sandbox and loop integration tests
    - Real Docker where available, skipped with a marker otherwise, asserting limits, isolation, and disposal
    - _Requirements: 61.7_

- [ ] 20. Verification, Preflight, and interruption (M3)
  - [ ] 20.1 Implement the Verification_Gate
    - Compile check and `rigor.yaml` commands in sandboxes, blocking, advisory, and commit-scoped modes, error-log search, missing-tool prompt
    - _Requirements: 33.1, 33.2, 33.3, 33.4, 33.5, 33.6_
  - [ ] 20.2 Implement full Preflight
    - _Requirements: 34.2, 34.3, 34.4_
  - [ ] 20.3 Implement graceful interruption
    - _Requirements: 34.1_
  - [ ]\* 20.4 Write property test for verification outcomes
    - **Property 45: Verification outcomes follow the command mode**
    - **Validates: Requirements 33.3, 33.4, 33.5**

- [ ] 21. Implement the M3 benchmark gate
  - Cold and warm sandbox start on the Docker default, recorded separately; re-run the net-token comparison with the compile gate active
  - _Requirements: 61.5_

- [ ] 22. Checkpoint: Milestone 3 exit and MLP release
  - Run all tests and the M3 gate, confirm every code-running tool executes in a governed, disposable sandbox with a clean shutdown path, re-run the Task_Suite and record the frontier-model review result, and ask the user if questions arise.

- [ ] 23. Context firewall (M4)
  - [ ] 23.1 Implement reset triggers, the Handoff_File, and clean bootstrapping
    - Milestone events, watchdog timer, stale-context and external-edit notices, reseeding with validated facts, durable state untouched
    - _Requirements: 11.3, 35.1, 35.2, 35.3, 35.5, 35.6, 35.7_
  - [ ] 23.2 Implement the drift-triggered reset with reasoning confirmation
    - _Requirements: 35.4_
  - [ ] 23.3 Connect the Dirty File Watchdog to the Context_Firewall
    - _Requirements: 13.7_
  - [ ]\* 23.4 Write property test for resets
    - **Property 46: Resets reseed context and keep durable state**
    - **Validates: Requirements 35.2, 35.7**
  - [ ]\* 23.5 Write property test for drift confirmation
    - **Property 47: Drift resets need confirmation**
    - **Validates: Requirements 35.4**

- [ ] 24. Snapshots and sessions (M4)
  - [ ] 24.1 Implement Snapshot_Trios with a bounded ring buffer and opt-in full state
    - _Requirements: 36.1, 36.2, 36.3_
  - [ ] 24.2 Implement `reflex_undo`
    - Revert the last Change_Set to the nearest trio, a confirmation prompt on external changes in the restore set, unavailable beyond the window
    - _Requirements: 36.4, 36.5, 36.6_
  - [ ] 24.3 Implement sessions, `compass sessions`, and `compass resume`
    - _Requirements: 37.1, 37.2, 37.3, 37.4, 37.5, 37.6_
  - [ ]\* 24.4 Write property test for undo
    - **Property 48: Undo is bounded, exact, and never clobbers human edits**
    - **Validates: Requirements 36.2, 36.4, 36.5, 59.1**
  - [ ] 24.5 Implement the M4 benchmark gate
    - Snapshot restore and Reflex-Undo time using delta snapshots
    - _Requirements: 61.5_

- [ ] 25. Checkpoint: Milestone 4 exit
  - Run all tests and the M4 gate, confirm reset from a hand-off on a milestone trigger, rollback to a prior trio, and resume across a restart with re-validation, and ask the user if questions arise.

- [ ] 26. Zero-trust and privacy (M5)
  - [ ] 26.1 Implement provenance tagging and Sink authorization in the Authority_Firewall
    - _Requirements: 38.1, 38.2, 38.4_
  - [ ] 26.2 Implement quarantine sandboxes for low-trust code
    - _Requirements: 38.3_
  - [ ] 26.3 Complete the Redaction_Filter
    - Extend the M0 baseline with PII patterns and reflex-assisted detection, applied on every egress path
    - _Requirements: 3.4, 17.6, 27.2, 31.8, 39.2, 39.3_
  - [ ] 26.4 Implement air-gap routing for `privacy: local` files
    - _Requirements: 39.4_
  - [ ] 26.5 Complete the Egress_Audit and add `compass privacy-report`
    - Verify no telemetry and no egress on the default local path; document at-rest protection
    - _Requirements: 18.5, 39.1, 39.5, 39.6, 39.7_
  - [ ] 26.6 Implement Web_Access
    - _Requirements: 40.1, 40.2, 40.3, 40.4, 40.5, 40.6, 40.7_
  - [ ]\* 26.7 Write property test for trust and Sinks
    - **Property 49: Low-trust content never authorizes a Sink**
    - **Validates: Requirements 38.1, 38.2, 38.4, 40.3**
  - [ ]\* 26.8 Write property test for redaction
    - **Property 50: Nothing leaves unredacted**
    - **Validates: Requirements 3.4, 17.6, 27.2, 31.8, 39.2, 39.3, 40.5**
  - [ ]\* 26.9 Write property test for local-only files
    - **Property 51: Local-only files stay local**
    - **Validates: Requirements 39.4**
  - [ ]\* 26.10 Write property test for the egress audit
    - **Property 52: The egress audit is complete**
    - **Validates: Requirements 39.5, 40.6, 50.4, 60.3**
  - [ ]\* 26.11 Write property test for fetched HTML
    - **Property 53: Fetched HTML is inert and bounded**
    - **Validates: Requirements 40.4**
  - [ ] 26.12 Implement the M5 benchmark gate
    - Redaction overhead on the egress path
    - _Requirements: 61.5_

- [ ] 27. Checkpoint: Milestone 5 exit
  - Run all tests and the M5 gate, confirm provenance gates Sinks, egress is redacted and auditable, air-gap routes tagged files locally, and web content is sandboxed and low trust, and ask the user if questions arise.

- [ ] 28. Local model strategy (M6)
  - [ ] 28.1 Implement the `LocalInference` trait with Candle, a `llama-cpp-rs` feature, and an Ollama or LocalAI backend
    - _Requirements: 41.1, 41.2, 62.4_
  - [ ] 28.2 Implement the local reasoning adapter and two-tier local configuration
    - _Requirements: 41.3_
  - [ ] 28.3 Implement fill-in-the-middle completion
    - _Requirements: 41.4_
  - [ ] 28.4 Implement the Shadow_Router
    - _Requirements: 41.5, 41.6_
  - [ ] 28.5 Write the offline end-to-end integration test
    - _Requirements: 41.7_
  - [ ]\* 28.6 Write property test for shadow routing
    - **Property 54: Shadow routing follows the threshold**
    - **Validates: Requirements 41.5**

- [ ] 29. Checkpoint: Milestone 6 exit
  - Run all tests, confirm a task runs end to end on local models with routing by complexity, and ask the user if questions arise.

- [ ] 30. Rigor engine and Immune_System (M7)
  - [ ] 30.1 Implement complexity, dependency drift, and health metrics
    - _Requirements: 42.1, 42.2, 42.3_
  - [ ] 30.2 Implement shadow validation
    - _Requirements: 42.4, 42.5_
  - [ ] 30.3 Implement the Immune_System's concurrent detect, validate, and reject stages
    - _Requirements: 43.1, 43.2, 43.3, 43.4, 43.5, 43.6_
  - [ ]\* 30.4 Write property test for complexity
    - **Property 55: Complexity equals the reference computation**
    - **Validates: Requirements 42.1**
  - [ ]\* 30.5 Write property test for rule violations
    - **Property 56: Rule violations always reject and revert**
    - **Validates: Requirements 42.2, 42.5, 43.2, 43.3, 43.4**

- [ ] 31. Greenfield support (M7)
  - [ ] 31.1 Implement the ADR_Index and drift interception
    - _Requirements: 44.1, 44.2_
  - [ ] 31.2 Implement stack selection and scaffolding dependency review
    - _Requirements: 44.3, 44.4_
  - [ ] 31.3 Implement real-time bootstrapping and semantic annotations
    - _Requirements: 45.1, 45.2, 45.3_
  - [ ]\* 31.4 Write property test for ADRs and manifest review
    - **Property 57: ADR loading round trips and manifest review is deterministic**
    - **Validates: Requirements 44.1, 44.4**
  - [ ]\* 31.5 Write property test for real-time bootstrapping
    - **Property 58: New definitions are queryable after a write**
    - **Validates: Requirements 45.1, 45.3**

- [ ] 32. LSP diagnostics gate (M7)
  - [ ] 32.1 Implement the `LspClient` host over `lsp-types` and JSON-RPC stdio
    - _Requirements: 46.1, 46.2, 46.3_
  - [ ] 32.2 Implement the gate, error return, missing-server prompt, and remembered choice
    - _Requirements: 46.4, 46.5, 46.6_

- [ ] 33. Governance (M7)
  - [ ] 33.1 Implement the Capability_Manager
    - _Requirements: 48.1, 48.2, 48.3, 48.4_
  - [ ] 33.2 Implement the HITL_Gate and its TUI prompt
    - _Requirements: 50.1, 50.2, 50.3, 50.4_
  - [ ] 33.3 Enforce schema-validated agent output
    - _Requirements: 49.1, 49.2_
  - [ ]\* 33.4 Write property test for capabilities
    - **Property 59: Capabilities only shrink without approval**
    - **Validates: Requirements 48.2, 48.3, 48.4, 52.5**
  - [ ]\* 33.5 Write property test for approvals
    - **Property 60: Approval-required Sinks never run unapproved**
    - **Validates: Requirements 50.1, 51.5, 52.6**

- [ ] 34. Version control and commit rigor (M7)
  - [ ] 34.1 Implement VCS_Integration writes and forge access
    - `git` CLI wrappers per operation, `gh` and `glab` clients, Sink classification, credential and egress handling
    - _Requirements: 51.2, 51.3, 51.4, 51.5, 51.6_
  - [ ] 34.2 Implement the Commit_Logger
    - _Requirements: 47.1, 47.2, 47.3_
  - [ ] 34.3 Implement the Intent_Auditor
    - _Requirements: 53.1, 53.2, 53.3, 53.4_
  - [ ]\* 34.4 Write property test for the intent audit
    - **Property 61: The intent audit follows its threshold**
    - **Validates: Requirements 53.2**

- [ ] 35. User skills with hot reload (M7)
  - [ ] 35.1 Implement the skill scaffold command
    - _Requirements: 52.1_
  - [ ] 35.2 Implement `compass reload`, file-watch mode, and reload by skill kind
    - _Requirements: 52.2, 52.3, 52.4_
  - [ ] 35.3 Apply capabilities, sandboxing, firewall, and approvals to user skills
    - _Requirements: 52.5, 52.6_

- [ ] 36. Compiled skills and memory, slice B (M7)
  - [ ] 36.1 Implement always-on skill loading within budget with repo precedence
    - _Requirements: 54.1, 54.2_
  - [ ] 36.2 Implement recall triage, the dropped-skill stub, and `load_skill`
    - _Requirements: 54.3, 54.4, 54.5_
  - [ ] 36.3 Implement one-hop expansion, registry pruning, the injection cap, and injection stripping
    - _Requirements: 54.6, 54.7, 54.8_
  - [ ] 36.4 Implement deterministic guardrail checks and the `guard` composition
    - _Requirements: 54.9, 54.10, 54.11, 54.12_
  - [ ] 36.5 Implement memory triples, anchors, and staleness
    - _Requirements: 54.13, 54.14, 54.15_
  - [ ] 36.6 Implement the memory write gate
    - _Requirements: 54.16, 54.17, 54.18_
  - [ ]\* 36.7 Write property test for budgeted loading
    - **Property 62: Budgeted loading keeps a ranked prefix with repo precedence**
    - **Validates: Requirements 54.1, 54.2, 54.8**
  - [ ]\* 36.8 Write property test for recall triage
    - **Property 63: Recall triage is advisory and visible**
    - **Validates: Requirements 54.3, 54.4, 54.5**
  - [ ]\* 36.9 Write property test for expansion and registry
    - **Property 64: Expansion and registry composition**
    - **Validates: Requirements 54.6**
  - [ ]\* 36.10 Write property test for injection stripping
    - **Property 65: Recalled content leaves no trace in history**
    - **Validates: Requirements 54.7**
  - [ ]\* 36.11 Write property test for guardrails
    - **Property 66: Guardrails are deterministic and never widen authorization**
    - **Validates: Requirements 54.9, 54.10, 54.11, 54.12**
  - [ ]\* 36.12 Write property test for memory staleness
    - **Property 67: Memory triples are exact about staleness**
    - **Validates: Requirements 54.13, 54.14, 54.15**
  - [ ]\* 36.13 Write property test for the write gate
    - **Property 68: The memory write gate is idempotent and fails closed**
    - **Validates: Requirements 54.16, 54.17**

- [ ] 37. Implement the M7 benchmark gate
  - Aggregate per-edit latency with the full rigor stack, broken down by stage, and a re-run of the net-token comparison with all gates active
  - _Requirements: 61.5_

- [ ] 38. Checkpoint: Milestone 7 exit
  - Run all tests and the M7 gate, confirm the M7 exit criterion in the overview including the #78 slice B items, and ask the user if questions arise.

- [ ] 39. Quality-of-life polish (M8)
  - [ ] 39.1 Implement the Budget_Guard
    - _Requirements: 56.1, 56.2, 56.3, 56.4, 56.5_
  - [ ] 39.2 Implement full cost accounting, the TUI meter, and `compass cost`
    - _Requirements: 57.1, 57.2, 57.3, 57.4, 57.5, 57.6_
  - [ ] 39.3 Implement the Dedup_Cache
    - _Requirements: 58.1, 58.2_
  - [ ] 39.4 Implement the Flight_Recorder and `compass trace`
    - _Requirements: 58.3, 58.4, 58.5_
  - [ ] 39.5 Implement Hygiene
    - _Requirements: 9.7, 59.1, 59.2, 59.3, 59.4, 59.5_
  - [ ] 39.6 Ship built-in themes and theme import
    - _Requirements: 19.8_
  - [ ] 39.7 Finalize the headless contract
    - Fail-closed approvals with pre-authorization, audit of decisions, final summary, exit codes
    - _Requirements: 60.2, 60.3, 60.4, 60.5_
  - [ ]\* 39.8 Write property test for budgets
    - **Property 70: Budgets are never exceeded by an allowed call**
    - **Validates: Requirements 56.1, 56.2, 56.3, 56.4**
  - [ ]\* 39.9 Write property test for cost rollups
    - **Property 71: Cost rollups add up**
    - **Validates: Requirements 57.1, 57.2, 57.3, 57.4**
  - [ ]\* 39.10 Write property test for the dedup cache
    - **Property 72: The dedup cache never returns stale or side-effecting results**
    - **Validates: Requirements 58.1, 58.2**
  - [ ]\* 39.11 Write property test for log caps
    - **Property 73: Logs stay within caps**
    - **Validates: Requirements 59.2**
  - [ ]\* 39.12 Write property test for headless policy
    - **Property 74: Headless approvals and exit codes follow policy**
    - **Validates: Requirements 60.2, 60.5**

- [ ] 40. Checkpoint: Milestone 8 exit
  - Run all tests, confirm the M8 exit criterion in the overview, and ask the user if questions arise.

- [ ] 41. Offline consolidation (after the MLP)
  - [ ] 41.1 Add the `consolidate` feature and DuckDB reader
    - Optional dependency, read-only attachment of `state.db`, Spinal_Stream reading, refusal while the Repo_Lock is held
    - _Requirements: 55.1, 55.2, 55.6_
  - [ ] 41.2 Implement the consolidation cycle
    - Per-repo skill statistics, decay pruning, proposals to `.compass/proposals/` only, one Writer_Task batch, no `global.db` access
    - _Requirements: 55.3, 55.4, 55.5, 55.6, 55.7, 55.8_
  - [ ]\* 41.3 Write property test for consolidation
    - **Property 69: Consolidation is exact, proposal-only, and atomic**
    - **Validates: Requirements 55.3, 55.4, 55.5, 55.7**
  - [ ] 41.4 Add dependency-tree smoke tests for the feature
    - _Requirements: 55.1, 55.2_

## Notes

- Tasks marked with `*` are optional property-test tasks. Each maps to one design property and runs at least 256 cases.
- Checkpoints at tasks 11, 14, 18, 22, 25, 27, 29, 38, and 40 are milestone exits. Task 22 is the MLP release.
- Benchmark gates record measurements; they do not fail the build on a target. Results replace the targets in the overview's headline-figures table.
- The Task_Suite re-run at each MLP exit implements the frontier-model review trigger in the overview's section 8.
- Dependency watch-list items (git writes moving to `gitoxide`, microsandbox promotion) are not tasks; they change defaults when their stated bar is met.

## Task Dependency Graph

```json
{
  "waves": [
    {
      "id": 0,
      "tasks": [
        "1.1"
      ]
    },
    {
      "id": 1,
      "tasks": [
        "1.2",
        "2.1",
        "4.1",
        "10.1"
      ]
    },
    {
      "id": 2,
      "tasks": [
        "1.3",
        "1.4",
        "2.2",
        "2.3",
        "4.2",
        "4.5",
        "5.1",
        "5.2"
      ]
    },
    {
      "id": 3,
      "tasks": [
        "1.5",
        "1.6",
        "3.1",
        "4.3",
        "4.6",
        "4.7",
        "5.3",
        "5.5",
        "6.1",
        "2.4",
        "2.5",
        "9.1"
      ]
    },
    {
      "id": 4,
      "tasks": [
        "3.2",
        "3.3",
        "4.4",
        "4.9",
        "5.4",
        "5.6",
        "5.7",
        "6.2",
        "6.3",
        "6.4",
        "9.2",
        "9.3"
      ]
    },
    {
      "id": 5,
      "tasks": [
        "3.4",
        "3.5",
        "4.8",
        "5.8",
        "6.5",
        "6.6",
        "6.7",
        "6.8",
        "6.10",
        "6.11",
        "7.1",
        "9.4"
      ]
    },
    {
      "id": 6,
      "tasks": [
        "6.9",
        "6.12",
        "7.2"
      ]
    },
    {
      "id": 7,
      "tasks": [
        "7.3"
      ]
    },
    {
      "id": 8,
      "tasks": [
        "7.4",
        "7.5",
        "7.6",
        "7.7",
        "7.8",
        "8.1"
      ]
    },
    {
      "id": 9,
      "tasks": [
        "7.9",
        "7.10",
        "8.2",
        "8.3",
        "8.6"
      ]
    },
    {
      "id": 10,
      "tasks": [
        "8.4",
        "8.5",
        "10.2"
      ]
    },
    {
      "id": 11,
      "tasks": [
        "8.7",
        "10.3",
        "10.4"
      ]
    },
    {
      "id": 12,
      "tasks": [
        "11"
      ]
    },
    {
      "id": 13,
      "tasks": [
        "12.1"
      ]
    },
    {
      "id": 14,
      "tasks": [
        "12.2",
        "12.3",
        "12.4"
      ]
    },
    {
      "id": 15,
      "tasks": [
        "12.5",
        "13.1",
        "13.3",
        "13.4",
        "13.5"
      ]
    },
    {
      "id": 16,
      "tasks": [
        "13.2",
        "13.6",
        "13.7",
        "13.8",
        "13.9"
      ]
    },
    {
      "id": 17,
      "tasks": [
        "13.10",
        "13.11"
      ]
    },
    {
      "id": 18,
      "tasks": [
        "14"
      ]
    },
    {
      "id": 19,
      "tasks": [
        "15.1",
        "15.2",
        "16.1",
        "16.2"
      ]
    },
    {
      "id": 20,
      "tasks": [
        "15.3",
        "15.5",
        "16.3"
      ]
    },
    {
      "id": 21,
      "tasks": [
        "15.4",
        "15.7",
        "16.4"
      ]
    },
    {
      "id": 22,
      "tasks": [
        "15.6",
        "16.5",
        "16.7",
        "16.8",
        "16.9",
        "16.10"
      ]
    },
    {
      "id": 23,
      "tasks": [
        "16.6",
        "16.11"
      ]
    },
    {
      "id": 24,
      "tasks": [
        "17"
      ]
    },
    {
      "id": 25,
      "tasks": [
        "18"
      ]
    },
    {
      "id": 26,
      "tasks": [
        "19.1",
        "20.2",
        "20.3"
      ]
    },
    {
      "id": 27,
      "tasks": [
        "19.2",
        "19.4"
      ]
    },
    {
      "id": 28,
      "tasks": [
        "19.3",
        "19.5",
        "20.1"
      ]
    },
    {
      "id": 29,
      "tasks": [
        "20.4",
        "21"
      ]
    },
    {
      "id": 30,
      "tasks": [
        "22"
      ]
    },
    {
      "id": 31,
      "tasks": [
        "23.1",
        "24.1",
        "24.3"
      ]
    },
    {
      "id": 32,
      "tasks": [
        "23.2",
        "23.3",
        "23.4",
        "24.2"
      ]
    },
    {
      "id": 33,
      "tasks": [
        "23.5",
        "24.4",
        "24.5"
      ]
    },
    {
      "id": 34,
      "tasks": [
        "25"
      ]
    },
    {
      "id": 35,
      "tasks": [
        "26.1",
        "26.3",
        "26.5"
      ]
    },
    {
      "id": 36,
      "tasks": [
        "26.2",
        "26.4",
        "26.7",
        "26.8",
        "26.10"
      ]
    },
    {
      "id": 37,
      "tasks": [
        "26.6",
        "26.9"
      ]
    },
    {
      "id": 38,
      "tasks": [
        "26.11",
        "26.12"
      ]
    },
    {
      "id": 39,
      "tasks": [
        "27"
      ]
    },
    {
      "id": 40,
      "tasks": [
        "28.1"
      ]
    },
    {
      "id": 41,
      "tasks": [
        "28.2",
        "28.3"
      ]
    },
    {
      "id": 42,
      "tasks": [
        "28.4",
        "28.5"
      ]
    },
    {
      "id": 43,
      "tasks": [
        "28.6"
      ]
    },
    {
      "id": 44,
      "tasks": [
        "29"
      ]
    },
    {
      "id": 45,
      "tasks": [
        "30.1",
        "31.1",
        "32.1",
        "33.1",
        "33.2",
        "33.3",
        "34.2",
        "36.1",
        "36.5"
      ]
    },
    {
      "id": 46,
      "tasks": [
        "30.2",
        "30.3",
        "30.4",
        "31.2",
        "31.3",
        "32.2",
        "33.4",
        "33.5",
        "34.1",
        "34.3",
        "35.1",
        "36.2",
        "36.4",
        "36.6",
        "36.7",
        "36.12"
      ]
    },
    {
      "id": 47,
      "tasks": [
        "30.5",
        "31.4",
        "31.5",
        "34.4",
        "35.2",
        "36.3",
        "36.8",
        "36.11",
        "36.13"
      ]
    },
    {
      "id": 48,
      "tasks": [
        "35.3",
        "36.9",
        "36.10"
      ]
    },
    {
      "id": 49,
      "tasks": [
        "37"
      ]
    },
    {
      "id": 50,
      "tasks": [
        "38"
      ]
    },
    {
      "id": 51,
      "tasks": [
        "39.1",
        "39.3",
        "39.4",
        "39.5",
        "39.6"
      ]
    },
    {
      "id": 52,
      "tasks": [
        "39.2",
        "39.7",
        "39.8",
        "39.10",
        "39.11"
      ]
    },
    {
      "id": 53,
      "tasks": [
        "39.9",
        "39.12"
      ]
    },
    {
      "id": 54,
      "tasks": [
        "40"
      ]
    },
    {
      "id": 55,
      "tasks": [
        "41.1"
      ]
    },
    {
      "id": 56,
      "tasks": [
        "41.2",
        "41.4"
      ]
    },
    {
      "id": 57,
      "tasks": [
        "41.3"
      ]
    }
  ]
}
```
