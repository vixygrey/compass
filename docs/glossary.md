<!-- markdownlint-disable MD013 -->

# Compass Glossary

One-line definitions of the coined and load-bearing terms used across [VISION.md](../VISION.md) and [compass-overview.md](compass-overview.md). Where a term has an owning section, it is linked so definitions stay consistent as the docs grow. Section references are to `compass-overview.md`.

## Core structure

- **Spinal loop** — the orchestration engine of the harness: takes an objective, calls the reasoning model, dispatches the returned tool call, feeds the observation back, and repeats until the turn completes or a gate stops it. Deliberately unnumbered; delivered first in Milestone 0. (§2, §6 M0)
- **The three layers** — Compass's canonical architecture: **Reflex** (fast, local triage and guardrails), **Reasoning** (deep model thinking), and **Rigor** (deterministic Rust execution). All other metaphors are illustrative shorthand for this model. (§1, §2)
- **Reflex layer (System 1)** — fast, cheap decisions (routing, gating, risk scoring), local model by default, cloud provider optional. (§2)
- **Reasoning layer (System 2)** — the frontier or local model that handles complex logic, fed only pruned context. (§2)
- **Rigor engine / Rigor layer** — the deterministic Rust core: transactional writes, compile gating, and the structural source of truth. (§2)
- **Architectural Fidelity** — the guiding philosophy: catch technical debt and symbol-existence hallucination before code is committed, rather than cleaning up after. (§1)
- **First-Run Onboarding** — the bounded `compass init` sequence (pre-flight checks, `.compass/` creation and gitignore, default config, initial full index build) that produces the configured, indexed state the rest of the design assumes. (§3 #72)
- **Initial Index Build** — the one-time cold parse-and-hash of the whole repo at onboarding, explicitly outside the steady-state latency targets and resumable if interrupted. (§3 #72)
- **Layered Configuration** — config resolution with precedence built-in < user-global < project < environment, nearest layer winning per key. (§3 #73)
- **Provider/Model Configuration** — selecting each capability tier (reasoning, reflex, embedder) by adapter + model id + optional `base_url` in config, with credentials referenced by key name and stored in the keychain, never committed. (§3 #74)

## Provider traits (swappable roles, not vendors)

- **`ReasoningProvider`** — trait the spinal loop uses to reach a reasoning model; per-provider adapters normalize to one internal schema. (§2)
- **`ReflexProvider`** — trait every reflex implementation satisfies, exposing the three reflex primitives below. (§2)
- **`SandboxProvider`** — trait abstracting sandbox execution backends (Docker default, microsandbox target, cloud SDKs). (§3 #35)
- **`Embedder`** — trait for turning code/text into vectors; local Candle default, cloud embedder optional. Distinct from the generation-inference trait. (§3 #12, §6 M2)
- **Generation-inference trait** — trait for local autoregressive generation (FIM, local reasoning/reflex); shares the Candle backend but differs in shape from `Embedder`. (§3 #49, §6 M6)
- **`LspClient`** — trait for the thin LSP host that drives external language servers to gate edits on diagnostics. (§3 #52)

## Reflex primitives

- **Choice (`choose`)** — routing/classification: return the selected label from options and context. (§2)
- **Noul (`check`)** — boolean guardrail: pass/fail plus confidence for a named rule (e.g. `uses_unsafe_rust`). (§2)
- **Score (`score`)** — calibrated numeric risk or relevance assessment. (§2)

## Structural index

- **Structural Store** — SQLite tables for AST symbols, call-graph relationships, imports, and history. (§2, §3 #7)
- **Semantic Store** — the vector store (`sqlite-vec` default, LanceDB at scale) for concept-based search. (§2, §3 #12)
- **AST Folding** — returning signatures/imports/types with bodies hidden behind placeholders to save tokens and extend reach. (§3 #8)
- **Source-of-Truth Symbol Grounding** — `query_symbols` grounds the agent against the real repo, correcting invented symbol names; answers over the fully-indexed tier and points to grep for content-indexed files rather than falsely denying a symbol. (§3 #10)
- **Index tiers** — every file is fully indexed (grammar exists: symbols + hashes + vector), content-indexed (text, no grammar: hashed, grep-able, embeddable, no structural rows), or tracked-but-opaque (binary/generated/oversized: path-only). No file is invisible for lacking a grammar. (§8 resolved; §3 #7, #10, #12, #14, #44)

## Hashline editing

- **Hashline** — tracking every line by its full BLAKE3 content hash (not line number) so edits are validated against real content. (§2, §3 #44)
- **Content-Hash Ledger** — the SQLite store of per-line hashes. (§3 #44)
- **Targeted Edit Packet** — a YAML edit referencing a `target_hash` plus new content, instead of rewriting a file. (§3 #45)
- **Change Set** — a group of targeted edits across one or more files that make up one logical change, applied all-or-nothing through the single writer under one enclosing SQLite transaction. (§8 resolved; §3 #45, #47, #51)
- **Stale-Context Validation** — re-hashing the target line before applying an edit; a mismatch rejects the edit (optimistic concurrency, not a lock). (§3 #46)

## Context and safety

- **Context Firewall** — the reasoning-rot prevention subsystem: treats agent life as discrete missions and resets context between them. (§3 #27–31)
- **State Hand-off File** — the structured `state_handoff.md` that carries objective, progress, and next steps across a context reset. (§3 #28)
- **Drift-Triggered Reset** — reflex-scored, reasoning-confirmed context wipe when the session is stuck. (§3 #31)
- **Semantic Circuit Breaker** — periodic goal-alignment check that escalates to the reasoning model before halting runaway loops. (§3 #3)
- **Memory Triage** — reflex-model relevance scoring that strips or summarizes low-value context, biased toward keeping when uncertain. (§3 #2)
- **Codebase Immune System** — the detect/validate/reject change-review pipeline that runs before any write. (§3 #24–26)
- **Authority-Based Context Firewall** — source-to-sink trust tagging that blocks untrusted content from authorizing sensitive sinks. (§3 #37)
- **Reflex-Undo** (subtitle "Snapshot Time-Travel"; the `reflex_undo` command) — near-instant restore of a Snapshot Trio to a prior safe state, bounded to the retained snapshot window. (§3 #51)
- **Snapshot Trio** — the paired SQLite state, sandbox delta, and Hashline version restored by Reflex-Undo. (§3 #51)
- **Sink** — a sensitive action (sandbox execution, `git push`, `rm`) gated by the security model. (§3 #37, #64)
- **Capability-Based Permissions** — the per-session JSON capability token (Read-Only, Network-Enabled, and so on) the firewall can dynamically downgrade as goal-alignment drifts; also governs user skills. (§3 #55, #70)
- **Cross-Project Learning** — proposed (not yet designed) store of repo-agnostic generalized knowledge reused across projects; gated on a project-local → generalize/redact → global privacy boundary, and kept distinct from multi-repo indexing. Distinct from user-global preferences (§3 #73), which are config, not learned facts. (§8 open)

## Greenfield and enforcement

- **ADR Index** — Architecture Decision Records loaded into the index as a constitutional source of truth to catch stack drift. (§3 #18)
- **Rigor Rules / Rigor Constraints** — project-specific rules (naming, dependency, `unsafe` policy) the immune system validates against. (§3 #11, #25)
- **Project Verification Commands** — the project's own linter/formatter/test commands declared in `rigor.yaml`, run in the sandbox as blocking or advisory gates alongside the compile gate. (§8 resolved; §3 #23, #52, #61, #64)
- **Pre-Commit Intent Audit** — reasoning-model check that the final diff satisfies the original objective before commit. (§3 #71)
- **Semantic Commit Log** — reasoning-generated `LOG.md` recording intent vs. outcome, indexed for queryable rationale. (§3 #54)

## Tooling and external references

- **TrueNorth MCP** — a separate Rust MCP server providing spec-driven and test-driven methodology tools, consumed through `Tool` dispatch (not the reasoning path). (§1, §2)
- **Skill Injection** — reflex-triaged loading of only the tools a request needs, via the spinal loop's `Tool` interface. (§3 #5, #70)
- **Reflex Provider tiers** — Default (Local), Accelerated (Jev), and Cloud reflex; only the Local tier preserves the full privacy guarantee. (§4)
- **Jev** — a candidate opt-in cloud reflex provider (with possible clones); named only as a candidate, never a requirement. (§4)

## Onboarding, lifecycle, and observability

- **Cost and Token Accounting** — per-turn/per-task/per-session token and cost rollup read from the spinal stream, attributed by call type; local calls counted but unpriced. Surfaced live in the TUI and via `compass cost`. (§3 #75)
- **Headless Mode** — non-interactive frontend that drives the same spinal loop without a TUI, emitting structured (JSONL) events and a final summary; required approvals fail closed unless pre-authorized. (§3 #76)
- **Session Persistence and Resume** — continuing a prior run across a process exit by re-bootstrapping from the persisted hand-off and `.compass/` stores (`compass sessions`, `compass resume`); not a new store, just the firewall's clean bootstrap pointed at a saved session. (§3 #77)
