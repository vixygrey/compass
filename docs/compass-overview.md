<!-- markdownlint-disable MD013 MD029 -->

# Compass

**Category:** The Reflex Agent Harness
**Tagline:** Give your agent its bearings.
**Built in:** Rust (single self-contained binary)
**Target audience:** Solo developers, small teams, and developers of any language.

---

> **Status: design vision, not shipped software.** Nothing described here is implemented yet. This document is a synthesis of design notes meant to define the target product and guide the work toward it. Treat every feature as intended behavior, not current behavior. All latency and performance figures (for example roughly-100ms triage, sub-second sandbox startup, 80 to 85 percent token reduction) are design targets or figures repeated from source notes, not measured results. Named external dependencies (Jev, microsandbox, specific models) are current candidates and may change. See section 8, Design Decisions and Open Questions, for resolved design decisions and the conflicts that are still open.

---

## 1. What Compass Is

Compass is a high-performance agent harness that acts as the spinal cord for an AI coding agent. If the frontier LLM (Claude, GPT, Gemini) is the cerebral cortex that does the deep thinking, Compass is the spinal cord that reacts: instant triage, structural indexing, and safety guardrails that keep the agent grounded in the real state of a codebase.

The core insight is that the model is merely the CPU, while the harness is the operating system. A standard chat wrapper treats a codebase as a bag of text and reads files one at a time, getting lost in boilerplate. Compass treats code as a queryable, typed graph. This shift, from unstructured text to structured data, turns a chatbot that codes into a high-speed architectural engine.

Compass is designed around three layers working together:

- **Reflex Layer (local by default, Jev optional):** Fast triage, context pruning, speculative execution, and guardrails. Runs a local small model by default so no code-derived data leaves the machine; Jev (or another cloud reflex provider) is an opt-in accelerator. When a local model provides the reflex, the target is roughly 100ms on-device; when Jev is opted in, that figure is server-side and end-to-end latency includes a cloud round-trip.
- **Reasoning Layer (frontier LLMs):** Deep thinking and complex logic, accessed via TrueNorth MCP so the reasoning model is swappable (Claude, GPT, Gemini, or a local coding model). Note this model-agnosticism applies to the reasoning tier; the reflex tier is shaped around a specific provider interface (the local default, or Jev when opted in). Latency of roughly 5 to 20 seconds.
- **Rigor Layer (Rust / MCP):** Deterministic execution, compilation, and file I/O with strong isolation and transactional writes.

The guiding philosophy is Architectural Fidelity: catching technical debt and likely hallucinations before code is committed, rather than cleaning them up afterward.

---

## 2. Core Architecture

### Reflex Layer (System 1 — local model by default, Jev optional)

Handles fast, cheap decisions: routing user intent to the right tool, binary safety gates, and calibrated risk scoring. Its primitives are Choice (routing), Noul (boolean guardrails), and Score (risk assessment). By default this layer runs a local small model so that no code-derived data leaves the machine; Jev (or another cloud provider) can be opted in for higher-quality, calibrated scoring at the cost of egress to that provider. Every reflex feature is designed to work on the local default and simply improve when a cloud provider is enabled.

The reflex layer's authority is bounded by decision type. It owns classification, routing, and gating decisions where fast and calibrated is sufficient (intent classification, search routing, risk gating, boolean guardrails). Subtler semantic judgments (goal alignment, whether a diff satisfies intent, commit auditing) default to the reasoning model; when the reflex model produces such a judgment it is an advisory first-pass signal that can escalate to the reasoning model, not an authoritative verdict.

### Reasoning Layer (System 2 — Frontier LLMs)

Handles refactoring, creative problem solving, and complex logic. It receives only pruned context to minimize token bloat and AI drift.

### Rigor Engine (Rust Core)

The deterministic execution and storage layer. Includes Hashline Logic (inherited from Oh My Pi), which assigns a persistent hash to every line of code to guard against stale-file edits, plus transactional file writes and `cargo check` gating. Note that some decisions this layer enforces (risk scores, rigor-alignment scores) originate as probabilistic reflex-model outputs; the layer is deterministic in how it stores and applies results, not in how every input is derived.

### Data Infrastructure: The Structural Index

Compass treats the codebase as a database rather than a pile of files. All stores are file-based and embedded, so the whole system ships as a single binary.

| Component        | Technology                                    | Responsibility                                                                  |
| :--------------- | :-------------------------------------------- | :------------------------------------------------------------------------------ |
| Structural Store | SQLite (WAL)                                  | AST symbols, call graphs, Hashline metadata                                     |
| Semantic Store   | sqlite-vec (default); LanceDB (scale-up)      | Vector storage for concept-based search, embedded in SQLite by default          |
| Discovery Logic  | SQLite recursive CTEs                         | N-hop dependency and call-graph traversal over the Relationships table          |
| Keyword Index    | Tantivy (BM25), scale-up only                 | Full-text statistical keyword search; deferred past MVP in favor of live grep   |
| Pattern Search   | grep-searcher / ripgrep crates                | Exact literal and regex matching                                                |
| Parsing          | Tree-Sitter                                   | Language-agnostic AST parsing for the structural index                          |
| Sandbox Runtime  | Docker (bollard) default; microsandbox target | Isolated ephemeral execution behind a provider trait (target: sub-second start) |
| Diff Engine      | similar + BLAKE3                              | Minimal atomic Hashline edits and stale-context checks                          |
| Key Storage      | OS Keychain (keyring crate)                   | Secret storage for API keys, keyed to the OS credential store                   |
| Interface        | Rust TUI (for example ratatui)                | Themeable terminal dashboard: sparklines, diffs, prompts, trace                 |
| Version Control  | gitoxide (+ `git` CLI fallback), gh / glab    | Native git plus GitHub/GitLab PRs, issues, and CI awareness                     |

**Store count is kept deliberately low.** At MVP and single-project scale the persistent state is effectively one engine: SQLite holds the structural index and, via `sqlite-vec`, the vectors too, in one file and one transactional store, so there is no separate database to keep in sync with the file tree (reinforcing the single-binary, lean goal). Keyword search leans on live grep (#14) at that scale rather than a persistent index. Two components are therefore explicitly deferred to scale-up, each behind an abstraction so it can be added without reworking search logic:

- **LanceDB** replaces `sqlite-vec` for much larger or multi-repo corpora, where its columnar Lance format and continuous ingestion earn their operational cost.
- **Tantivy (BM25)** is added alongside grep once a corpus grows large enough that live grep is too slow for keyword search.

Dependency and call-graph traversal (finding dependents within N hops) runs as recursive CTEs over the Relationships table in SQLite, so there is no separate in-memory graph to build and keep consistent. A dedicated graph library (for example Petgraph) is held in reserve only if heavier graph algorithms (strongly-connected components, centrality, shortest-path over very large graphs) are ever needed; recursive CTEs cover the traversal the harness actually does today.

### The Four Body Parts

The full architecture maps to a simple anatomy that every feature reinforces:

- **The Database (SQLite, including the vector store)** is the long-term memory.
- **The Sandbox** is the hands and the place actions happen.
- **The Context Firewall** is the short-term memory filter.
- **The reflex model** is the reflexes and central nervous system.

---

## 3. Full Feature List

The following features are grouped by the theme they belong to. Features 1 through 66 are drawn from the design notes in `agent-harness-2.md`; features 67 through 71 (TUI, web access, version control, user skills, pre-commit intent audit) were added directly to this document.

### Reflex and Performance Features

1. **Speculative Tool Pre-fetching.** While the main LLM is still streaming its reasoning, the reflex model reads the first 50 to 100 tokens and predicts the likely tool call (for example `read_file` or `cargo_check`). The harness pre-warms the file buffer or initializes the Rust compiler in parallel, so results are staged by the time the LLM formally requests the tool. With the default local reflex model, this prediction happens on-device and no tokens leave the machine. If a cloud reflex provider is opted in, the reasoning-token snippet passes through the egress redaction filter (#40) first; redaction always takes priority over the latency target.
2. **Multi-Tiered "Memory Triage" (Context Hygiene).** A reflex-model context filter scores each chunk of incoming data (such as a 200-line compiler error) for relevance before it enters the agent's context. Low-relevance boilerplate is stripped or summarized, keeping focus sharp and token costs lean.
3. **The Semantic Circuit Breaker.** An automatic halt mechanism based on probability decay. Every 3 to 5 turns, the reflex model produces a first-pass "closer to the goal?" signal. Because goal-alignment is a subtler semantic judgment, a downward or stagnant trend escalates to the reasoning model to confirm before the harness trips the breaker and forces a human check-in. This keeps a cheap reflex signal from halting work on its own while still catching expensive runaway loops early.
4. **Interactive "Intent Sparklines."** A real-time panel in the TUI (#67) showing the reflex model's confidence vectors as the agent works, for example Rigor, Goal Alignment, and Hallucination Risk. It gives the developer an intuitive read on agent performance so they can step in early.

### Extensibility and Rigor Features

5. **Trait-Based "Skill Injection" (Hot-Swappable Rigor).** The harness is a skeleton that implements Rust traits for different skills. Based on the reflex model's triage of a request, only the necessary TrueNorth MCP tools are loaded (for example, a borrow-checker request loads the BorrowChecker skill but leaves Documentation and Database skills unloaded). This keeps the tool-map small and reduces distraction and hallucination risk. This is the built-in skill mechanism; user-authored skills with hot reload build on it in #70.
6. **"Shadow Validation" (Parallel Rigor Checks).** While the main agent proposes a change, a background shadow reflex-model process validates the draft against a local rules engine using boolean Noul checks such as `uses_unsafe_rust`, `matches_naming_convention`, and `introduces_new_dependencies`. Critical-rule violations trigger the harness to intercept the write and ask the agent to try again before the developer sees the code.

### Coding Workflow (Structural Index)

7. **Repository Mapping.** Pointing the harness at a repo runs a language-specific AST parser on every file and stores the project's structure: a Symbols table (functions, classes, structs), a Relationships table (call graphs), an Imports table (dependencies and usage), and a History table (recent git changes and break-prone hotspots).
8. **AST Folding (Anti-Bloat).** Instead of returning full files, the harness returns an AST-folded view: signatures, imports, and types are visible while implementation bodies are hidden behind placeholders until the agent asks to edit them. This can substantially reduce tokens spent per file and let the agent survey more of a codebase per context window. (The source notes cite 80 to 85 percent reduction and roughly 10x reach; those figures are unverified and depend heavily on language and code density.)
9. **Reflex-Model System 1 Triage.** Before the large model spends time thinking, the reflex model performs fast triage (target: roughly 100ms on-device with the local default, or server-side if Jev is opted in): intent classification (predicting relevant files such as `auth.rs`), search routing (choosing `find_symbol` over recursive `ls`/`grep`), and a safety gate that blocks high-risk commands (for example "delete the whole src folder") before they reach the LLM's decision loop.
10. **Source-of-Truth Symbol Grounding.** A `query_symbols` tool grounds the agent in the actual repository. If the agent guesses `validate_user()`, the database responds that it does not exist and suggests `check_user_auth()`, reducing symbol-existence hallucinations (references to functions, types, or variables that are not in the repo). It does not address logic errors or plausible-but-wrong behavior.
11. **Rigor Check for Technical Debt.** On every proposed change, the harness queries the database for a complexity score (cyclomatic complexity impact) and dependency drift (adding a library that duplicates an existing one). Low Rigor Alignment forces a refactor before commit. This includes tracking code health metrics over time.

### Hybrid Search (grep + vector at MVP, BM25 added at scale)

At MVP scale the search stack is a duo: exact/pattern matching via live grep and semantic matching via the vector store. BM25 completes the "trifecta" as a scale-up addition once live grep is no longer fast enough on a large corpus.

12. **Vector Search (sqlite-vec, LanceDB at scale).** Semantic and conceptual matching, for example "show me how we handle errors in the API." Embeddings live in the SQLite vector store by default; the LanceDB backend is available for large or multi-repo corpora.
13. **BM25 Keyword Search (Tantivy), scale-up.** Statistical, frequency-based keyword matching that ranks exact identifier matches highly, for example finding a `Config` struct definition. Deferred past the MVP: at single-repo scale live grep (#14) plus SQLite symbol lookup cover keyword needs, so the persistent Tantivy index is added only when grep gets too slow.
14. **Grep Pattern Search (ripgrep crates).** Exact literal and regex matching using `grep-searcher`, `grep-regex`, and the `ignore` crate, which respects `.gitignore` so the agent skips `node_modules` and `target/`. This is the MVP keyword-and-pattern workhorse.
15. **Reflex Search Router.** Rather than running every engine on every query, the reflex model dispatches: identifier or constant lookups route to grep (and BM25 when present), conceptual questions route to vector search.
16. **Hybrid Reranking (Reciprocal Rank Fusion).** Results from the active engines are merged with RRF; files appearing in multiple result lists are boosted to the top. At MVP this fuses grep and vector; BM25 joins the fusion once added.
17. **Lean Search Strategy.** Local file-based indexing keeps Compass a single binary, Grep runs just-in-time and live (target: tens of milliseconds on a standard project), and embeddings are computed lazily only when a file changes (detected via Hashline logic).

### Greenfield / Enforcement Features

18. **Architecture Decision Record (ADR) Index.** On a new project there is no code, only intent. Requirements, stack preferences, and constraints are loaded into the SQLite index (structured rows plus vectors) as a constitutional source of truth. The reflex model checks proposals against it and intercepts stack drift (for example, proposing Actix when Axum was agreed).
19. **Reflex-Assisted Stack Selection.** High-speed trade-off analysis on early decisions (for example `anyhow` vs `thiserror`), scored against project values, with the chosen rule written back into the database's Rigor Rules.
20. **Scaffolding Dependency Review.** During initial scaffold generation the change-review pipeline (#24-26) applies extra scrutiny to the proposed `Cargo.toml`, flagging redundant or known-insecure dependencies so the agent is steered toward a lean foundation. Known-insecure matches are deterministic; redundancy judgments are model-scored and advisory.
21. **Bootstrapping the Structural Index in Real Time.** Using Tree-Sitter, the harness watches the agent's `write_file` stream and indexes new structs the moment they are defined, so later files can look them up via symbol query and grep (and BM25 once present) instead of guessing.
22. **Semantic Annotations.** When a file is created, the harness summarizes its architectural purpose in one or two sentences and stores it as a vector in the semantic store, so the agent can recover the intent behind the foundation even as the project grows quickly.
23. **Compile-Gated Edit Loop.** The agent proposes a module, the harness checks intent against the ADR, writes the code, immediately runs `cargo check`, and on failure uses search (grep at MVP, BM25 once present) to locate the relevant code from the error logs and send the agent back to fix it before the change surfaces to the developer. The compile gate itself is deterministic, but the fix is model-mediated, so the loop may take several iterations. It catches type and compile errors, not logic errors or plausible-but-wrong code that still compiles.

### Codebase Immune System

A three-stage change-review pipeline (detect, validate, reject) that runs before any proposed change is written.

24. **Detection.** The reflex model performs parallel first-pass scoring of every proposed change before it is written to disk. This score is advisory: a flagged change escalates to the deterministic rule check (#25) and, for semantic concerns, to the reasoning model, rather than being blocked on the reflex score alone.
25. **Validation.** Diffs are checked against project-specific Rigor Constraints (for example, no `unsafe` blocks in the `network` module). These are deterministic rule matches, so a clear violation is reliably caught.
26. **Rejection.** On a rule violation, the harness intercepts the tool call, reverts the change, and returns a typed error to the agent.

### Context Firewall (Reasoning Rot Prevention)

27. **Stateless Execution Loops.** The agent's life is treated as a series of discrete, high-fidelity missions rather than one continuous conversation, preventing a mistake in an early turn from infecting every later turn (context poisoning).
28. **State Hand-off File.** On a trigger, the active agent compiles its progress into a structured `state_handoff.md` (objective, completed actions, roadblocks, next steps) before its context is destroyed.
29. **Hard Session Destruction and Clean Bootstrapping.** The harness wipes the LLM context entirely, then spins up a fresh session seeded only with the system prompt and the hand-off file, restoring a 0 percent token-noise profile.
30. **Event-Based and Temporal Resets.** Purges fire on TrueNorth milestones (a successful `cargo check`, a file write, a module switch) and on a watchdog timer every N minutes to prevent long-history drift.
31. **Reflex-Driven Reset.** The reflex model scores each turn for reasoning rot or looping. A high score is an advisory trigger; a purge that would discard significant work escalates to the reasoning model to confirm the session is genuinely stuck before wiping context and re-injecting only validated facts from the structural and semantic stores.

### Sandbox-as-a-Tool (Secure Execution)

32. **Ephemeral Isolated Execution.** Tool calls run inside a disposable sandbox spun up from a cached image (target: sub-second start), so untrusted generated code runs off the host in the normal case. Isolation reduces attack surface rather than guaranteeing against escape, so it is one layer of defense-in-depth, not an absolute boundary. The isolation strength depends on the backend (#35): a MicroVM backend (kernel-per-sandbox) is meaningfully stronger than a shared-kernel container, which is why microsandbox is the target primary once it stabilizes.
33. **Just-In-Time Provisioning with Copy-on-Write.** The workspace attaches via a fast Copy-on-Write overlay; the sandbox is destroyed, reverted, or frozen after each execution.
34. **Snapshot and Reflex-Revert.** On a safe state (for example a successful build) the sandbox is snapshotted, allowing a rollback if the next step fails. Snapshot fidelity depends on the backend (a MicroVM backend can capture full VM state; a container backend captures filesystem/overlay state). To keep the footprint lean, snapshots are delta/copy-on-write against a base image rather than full dumps, retention is a bounded rolling window (small configurable default), and full-state snapshotting is opt-in for heavy sessions. See #66 for the cleanup policy.
35. **Pluggable Sandbox Backends.** An async `SandboxProvider` Rust trait abstracts execution behind a stable interface so the backend can change without touching the rest of the harness. Backends, in order of current reliability: **Docker via `bollard`** (the MVP default: stable, works on any host with Docker, though it needs a daemon and gives shared-kernel isolation); **microsandbox / libkrun MicroVM** (the target primary for stronger kernel-per-sandbox isolation and a daemonless single-binary story, but currently pre-1.0 beta with breaking changes and platform gaps, so it is opt-in until it stabilizes); **cloud SDKs** like E2B or Modal for a managed tier; and a possible future **WASM/WASI backend** (`wasmtime`) for untrusted pure-compute skills that need microsecond starts and no native toolchain. Because the trait is the contract, Compass can ship on Docker today and promote microsandbox to default later without a rewrite.
36. **Resource Governance and Parallelism.** The harness enforces CPU and memory caps, network isolation (blocking local subnets and cloud metadata endpoints), execution wall-clock timeouts via `tokio::time::timeout`, and storage quotas. It also runs sandboxes in parallel: independent tasks (for example linting in one sandbox while tests run in another) execute concurrently, sharing a base image via Copy-on-Write branching so writes stay isolated, with each sandbox's output multiplexed back to the orchestrator over Tokio streams (`tokio::sync::mpsc`) without blocking the event loop.

### Zero-Trust Security

37. **Authority-Based Context Firewall.** A source-to-sink model tags data by trust (user prompt high, RAG medium, web scrape low) and blocks untrusted content from authorizing sensitive sinks such as sandbox execution, git commits, or `rm`, regardless of what the LLM decides.
38. **Quarantine Policies and Egress Filtering.** Code influenced by untrusted sources runs only in a locked-down sandbox (no network, no host writes), and the firewall sanitizes output before it re-enters the LLM context.

### Privacy

39. **Local-First Structural Indexing.** The SQLite index (structural rows and vectors), and the Tantivy keyword index if enabled at scale, never leave the machine; only minimal relevant snippets are sent to a cloud model.
40. **Egress PII/Secret Redaction.** A fast reflex filter scans for API keys, secrets, PII, and internal IPs and redacts them before text reaches a cloud provider. The filter's _placement_ is a hard guarantee: it sits on every egress path, including the speculative pre-fetch snippet (#1) when a cloud reflex provider is opted in, and runs before egress unconditionally (if it ever conflicts with a latency target, latency loses). Its _detection_ is best-effort pattern and SLM matching, so it reduces but cannot guarantee elimination of leaked secrets, and it is not a substitute for good secret hygiene. With the default local reflex model there is no cloud egress on the reflex path, so the filter only applies to the reasoning-model call.
41. **Encrypted State and Key Management.** API keys are stored in the OS keychain rather than plaintext config, which is a firm v1 commitment. The `.compass` index directory relies on the host's full-disk or OS-level encryption for at-rest protection; transparent application-level encryption of the SQLite store is a later, optional feature rather than a v1 guarantee.
42. **Air-Gap Reasoning.** Files tagged `privacy: local` in `rigor.yaml` are never sent to the cloud; tasks touching them route to a local model.
43. **Transparent Egress Audit and Zero Telemetry.** A `compass privacy-report` command shows exactly what left the machine, and the tool sends no telemetry by default.

### Hashline Editing

44. **Content-Hash Ledger.** Every line is tracked internally by its full BLAKE3 content hash (not line number) stored in SQLite. The agent sees a short prefix of that hash as a display and reference token, but identity is always resolved against the full hash server-side, so the truncated prefix is never used to decide equality.
45. **Targeted Edit Packets.** The agent sends a YAML edit packet referencing a `target_hash` (the display prefix, resolved to the full hash by the harness) and new content instead of rewriting a whole file.
46. **Stale-Context Validation.** Before applying an edit, the harness re-hashes the target line on disk; a mismatch (the human or another process changed the file) rejects the edit and triggers a firewall reset instead of overwriting.
47. **Atomic Diffs and SQLite Rollbacks.** Edits swap only specific lines via the `similar` crate and are wrapped in SQL transactions so the index and physical files stay 1:1. The display prefix keeps the prompt lean. Note that stale-context validation (#46) is optimistic concurrency, detect-and-reject on a content mismatch, not a lock: it prevents an edit from silently overwriting a changed file, but it is not a multi-agent locking primitive. Coordinated multi-agent editing, if pursued, is a separate later mechanism.

### Local Model Strategy

48. **Two-Tier Local Models.** A mid-size local coding model serves as the local reasoning brain (with Fill-In-The-Middle for Hashline editing), while a small local model serves as the fast reflex tier. (See the model-candidates note below section 8 for current specific models.)
49. **Provider-Agnostic Localism.** Local inference sits behind a trait so the engine can change without touching the rest of the harness. The default is **Candle**, a pure-Rust framework that runs models in-process with zero non-Rust dependencies, keeping the single-binary story intact. For users who want maximum inference speed and the broadest model and quantization support, an optional **`llama-cpp-rs`** backend (bindings to llama.cpp) can be selected, accepting a C++ dependency in exchange; an Ollama/LocalAI server is also supported for hosting a heavier coding model out of process. Candle is slower and supports fewer formats than llama.cpp today, which is the tradeoff for the pure-Rust default.
50. **Fill-In-The-Middle Ghost Writing.** Local models complete code in place from the surrounding hashlines with no cloud lag and matching style.

### Force-Multiplier Features

51. **Reflex-Undo (Snapshot Time-Travel).** A `reflex_undo` command restores a Snapshot Trio (SQLite state, sandbox state delta, Hashline code version) near-instantly (target: well under a second). Trios use the same delta and bounded-retention policy as #34, so undo depth is limited to the retained window rather than unbounded history.
52. **LSP Diagnostics Gate.** Proposed changes are piped through the local language server (`rust-analyzer`, `pyright`, `tsserver`); the reflex model watches the diagnostic stream and triggers immediate correction on a red error, supporting any language via the standard LSP protocol.
53. **Shadow Routing (Cost/Performance Balancer).** The reflex model prices each task by complexity and routes trivial work to a small local model and architectural work to a frontier model. Complexity scoring is a classification/routing decision the reflex layer owns; the routing threshold is user-configurable so a misclassified task can still be escalated.
54. **Semantic Commit Log.** On each firewall reset, the harness summarizes intent versus outcome into a `LOG.md` and indexes it in the semantic store, giving queryable rationale history beyond git diffs. Because this is a semantic summary, the reasoning model generates it (the reflex model may draft a cheap first pass); the summary is a record, not a gate, so an imperfect summary never blocks work.
55. **Capability-Based Permissions.** Each sandbox session starts with a JSON capability token (Read-Only, Network-Enabled, and so on) that the firewall can dynamically downgrade as goal-alignment drifts.

### Structured Config Formats

56. **YAML/JSON over Markdown.** Rules and config use YAML (`adr.yaml`, `rigor.yaml`), internal state and history use JSON/JSONL (`.compass/history.jsonl`), tool capabilities use TOML (`Compass.toml`), and Markdown is reserved for a generated human-facing `COMPASS.md`.
57. **Schema-Validated Agent Output.** JSON schemas generated from Rust structs (via `schemars`) force agent logs and thoughts to match a contract, and structured formats stay fast to query.

### Quality-of-Life Utility Belt

58. **Budget Guardrails.** Hard per-session or per-task cost and token caps, enforced deterministically. Ahead of the cap, the reflex model can predict when a step is likely to be expensive and pause to confirm; that prediction is advisory, but the ceiling itself is a hard stop.
59. **Graceful Interruption.** A Rust signal handler cleanly terminates the sandbox, checkpoints the SQLite WAL, and saves a partial-work snapshot on Ctrl+C.
60. **Minimal Patching.** A strict diff tool blocks full-file rewrites and enforces minimal line changes.
61. **Pre-Flight Environment Checks.** On startup Compass verifies required tools and versions (for example detecting a missing `pip`) quickly, before the agent begins work.
62. **Result Deduplication Cache.** A short TTL cache returns repeated tool outputs (like a directory listing) from SQLite instead of re-hitting disk.
63. **Dirty File Watchdog.** The `notify` crate detects when a human edits a file mid-task and triggers a firewall reset to avoid overwriting manual work.
64. **Human-in-the-Loop Triggers.** A `requires_approval` flag in `rigor.yaml` gates sensitive sinks (`git push`, `npm publish`, `rm`) behind a CLI confirmation.
65. **Structured Flight Recorder.** A `compass trace` command pretty-prints the JSONL "spinal stream" of the last session for debugging, viewable as a scrollable panel in the TUI (#67) or as plain text output.
66. **Metadata Hygiene.** An explicit retention policy governs the `.compass` directory: snapshots are pruned to the bounded rolling window from #34, logs are size- and age-capped, and orphaned sandbox snapshot deltas are garbage-collected on startup and after each session. Compass also registers `.compass` in `.gitignore` on first run.

### Interface and Presentation

67. **Themeable Rust TUI.** Compass presents as a polished terminal UI built in Rust (for example on `ratatui`), not a bare command line. It is the home for the Intent Sparklines (#4), the flight-recorder trace (#65), search results, diffs, and approval prompts (#64), rendered as a coherent live dashboard rather than scrolling log output. The full color palette and styling are user-themeable through a `theme.toml` (or a `[theme]` block in `Compass.toml`, see #56), so users can define their own palettes and ship or import theme files. A small set of built-in themes plus respect for `NO_COLOR` and terminal-capability detection (truecolor vs. 256-color vs. monochrome) keep it readable across environments.

### Web Access

68. **Built-in Web Search and Fetch.** Compass ships a first-party ability to search the web and fetch page content, so the agent can pull current documentation or examples without a third-party plugin. It is designed to be safe and privacy-respecting by construction:
    - **Provenance-tagged as untrusted.** Every search result and fetched page enters the context tagged low-trust by the Context Firewall (#37), so retrieved content can never authorize a sensitive sink (sandbox execution, `git push`, `rm`). This is the primary defense against prompt-injection from web content.
    - **Sanitized and bounded.** Fetched HTML is reduced to text, scripts and active content are stripped, and responses are size- and time-bounded. Fetches route through the sandbox network path (#36) so they cannot reach local subnets or cloud metadata endpoints.
    - **Privacy-respecting by default.** Queries go to a configurable search backend; the default favors a privacy-preserving engine, sends no telemetry, and attaches no identity or project data to requests. The outbound request is subject to the egress redaction filter (#40), so secrets and PII cannot leak into a search query or fetch URL.
    - **Off by default and auditable.** Network access is opt-in per project, every query and fetched URL is recorded in the egress audit (#43), and web access can be disabled entirely for air-gapped work (#42).

### Version Control Integration

69. **Built-in Git, GitHub, and GitLab Understanding.** Compass treats version control as first-class context, not an afterthought shelled out to blindly.
    - **Native git.** Compass reads the local repository directly via `gitoxide` (pure Rust, keeping the static-binary story intact) to understand branches, staged and unstaged changes, blame, and history. For the rare operation `gitoxide` does not yet cover, the harness shells out to the installed `git` binary rather than pulling in the libgit2 C dependency. This feeds the History table (#7) so the agent knows recent changes and break-prone hotspots, and it grounds diffs and commits in real repo state rather than guesses.
    - **Commit and review awareness.** The agent can stage precise changes, draft semantically meaningful commit messages (informed by the Semantic Commit Log #54), and read diffs the way a reviewer would, working with the minimal-patch discipline of #60 rather than rewriting whole files.
    - **GitHub and GitLab.** Compass understands the hosted-forge layer through the official CLIs (`gh`, `glab`) or their APIs: opening and reading pull/merge requests, issues, review comments, and CI status, so the agent can act on a PR or an issue with real context instead of a pasted snippet.
    - **Safe by the existing rules.** All mutating VCS actions are sinks governed by the security model: `git push`, `gh pr create`, and `glab mr create` are gated behind Human-in-the-Loop approval (#64), forge tokens live in the OS keychain (#41), and network calls to a forge go through the audited egress path (#43). Read-only operations need no approval.

### Extensibility

70. **User Skills with Hot Reload.** Beyond the built-in Trait-Based Skill Injection (#5), users can author their own skills and load them without restarting the session.
    - **Author with Compass itself.** Because Compass is a capable coding harness, the natural way to write a new skill is to ask Compass to build it. A skill scaffold command generates the skill definition, its tool schema, and a stub implementation into a `.compass/skills/` directory, and the agent fills it in like any other coding task.
    - **Hot reload.** A `compass reload` command (and an optional file-watch mode) re-scans the skills directory and makes new or changed skills available to the agent immediately, so the author's loop is edit, reload, use, with no session restart.
    - **Reload mechanism, stated honestly.** Native Rust trait skills (#5) require a recompile, so true in-process hot reload targets a declarative or scripted skill format (a manifest plus a sandboxed script or WASM module) that can be swapped at runtime. Compiled Rust skills are supported via a rebuild-and-reload path rather than live swap. Which formats ship first is a design choice for the extensibility milestone.
    - **Governed like everything else.** A user skill is subject to the same rules as built-in tools: its capabilities are declared in a manifest and enforced by the Keycard permissions (#55), any code it runs executes in the sandbox (#32), and its tool calls pass the Context Firewall (#37). A skill cannot quietly grant itself a sink the security model would otherwise gate.

### Commit Rigor

71. **Pre-Commit Intent Audit.** Before a change is committed, the harness compares the original objective with the final diff and scores whether the change actually satisfies the stated intent. This is a semantic judgment, so the reasoning model performs it (the reflex model may draft a cheap first pass); a low score keeps the task open, holding the agent in the loop (and the sandbox) until the change matches intent or the developer overrides. It complements the Compile-Gated Edit Loop (#23), which checks that code compiles, and the Semantic Commit Log (#54), which records rationale after the fact: this gate asks the distinct question of whether the diff does what was asked. Because it is model-mediated, the audit is advisory and can be overridden, not a hard block.

---

## 4. Reflex Providers: Local Default and Optional Cloud

The reflex layer runs a local model by default; Jev is an opt-in accelerator, not a requirement. Compass's edge comes from the structural index and Rust rigor, not from any single model, so the product is fully functional with no cloud reflex provider at all.

- **Structural Index is the differentiator.** With or without Jev, the agent uses `query_symbols` and AST folding and sees a far larger codebase than a standard wrapper. With a cloud reflex provider, routing decisions are faster and better calibrated; on the local default they take a bit longer but keep all data on-device.
- **Local reflex is the default, not a fallback.** The Rust core runs a small quantized model locally (via Candle by default, or the optional `llama-cpp-rs` backend) fine-tuned for tool routing and intent classification. This is the baseline experience and the reason the privacy guarantees in section 3 hold: no code-derived data leaves the machine unless a cloud provider is explicitly enabled.
- **Optional cloud reflex (Jev or clones).** The Reflex Provider is a configurable setting. Users who want higher-quality calibrated scoring can opt into Jev, or point the harness at a drop-in replacement (for example OpenJev, Von, or Laya). Opting in means reflex-path data egresses to that provider, subject to the redaction filter (#40).
- **Structured Outputs path.** The same tool-calling logic can also wrap a small fast cloud model for the reflex role. Quality stays high; velocity drops with a 3 to 5 second thinking lag.
- **Hard-coded Rust rigor.** Hashline validation, AST-aware folding, and transactional file writes live in Rust, not in a prompt, so they work whether the agent is backed by Jev, a cloud model, or a local model.

### Product Tiering

| Tier              | Reflex Layer           | Main LLM         | Experience                                                |
| :---------------- | :--------------------- | :--------------- | :-------------------------------------------------------- |
| Default (Local)   | small local model      | any frontier LLM | Fast reflex; privacy-focused; no extra API cost           |
| Accelerated (Jev) | Jev                    | top frontier LLM | Near-instant routing; low intent-misrouting rate          |
| Cloud reflex      | small fast cloud model | mid frontier LLM | Reliable, with a 3 to 5s reflex lag; reflex data egresses |

---

## 5. Why "Written in Rust, Built for Everyone"

- **Zero-Runtime Advantage.** A single self-contained binary. No virtual environments or dependency hell. A JavaScript, Go, or Ruby developer can drop `compass` in their path and it works instantly.
- **Language Agnosticism via Tree-Sitter.** Compass builds its structural index for nearly any language (TypeScript, Python, C++, PHP, Java) using the same parser that powers GitHub and Neovim.
- **The Agentic Spinal Cord.** The LLM thinks; Compass reacts. It provides the muscle memory a senior engineer has: knowing where the config lives, which regex is dangerous, and how modules relate.
- **Universal value props.** Near-zero latency for routing and safety, structural grounding so the agent stops guessing, universal safety across any language, and a lean footprint that stays quiet until needed.

---

## 6. Milestone Roadmap

Compass is built MVP-first and then advanced through sequenced milestones. Each milestone below lists the features it delivers (by their number in section 3), its hard dependencies, and an exit criterion that must hold before the next milestone starts. The ordering follows the real dependency spine: the deterministic structural index and edit loop come first, the reflex layer is added as an accelerator on top of a working core (per section 4, the local reflex is the default and every reflex feature works without a cloud provider), and hardening layers (sandbox, privacy, polish) come last.

Milestones are cumulative. A feature is only scheduled once its dependencies are in place, which is why several reflex-flavored features appear later than the deterministic mechanism they accelerate.

### Milestone 0 — MVP: The Grounded Edit Loop

The smallest system that is already more grounded than a plain chat wrapper. No reflex layer, no sandbox, no vectors. Pure deterministic Rust core.

- **Delivers:** #7 Repository Mapping, #8 AST Folding, #10 Source-of-Truth Symbol Grounding, #14 Grep Pattern Search, #44 Content-Hash Ledger, #45 Targeted Edit Packets, #46 Stale-Context Validation, #47 Atomic Diffs and SQLite Rollbacks, #60 Minimal Patching, #56 Structured Config Formats, and the TUI shell of #67 Themeable Rust TUI (basic dashboard and theme loading; sparklines and trace views land with their features in later milestones).
- **Depends on:** nothing prior. Tree-Sitter, SQLite, ripgrep crates, BLAKE3, `similar`, a Rust TUI framework (for example `ratatui`).
- **Exit criterion:** the agent can map a repo, view AST-folded files, query symbols, and apply a hash-validated single-line edit that is rejected if the file changed on disk, all through a themeable TUI. A frontier model drives the loop directly through structured tool calls.

### Milestone 1 — The Reflex Layer

Add the reflex layer (local model by default, Jev optional) as a speed-and-safety accelerator over the working core. Each feature here works on the local reflex and simply improves if a cloud provider is opted in.

- **Delivers:** #1 Speculative Tool Pre-fetching, #2 Memory Triage, #3 Semantic Circuit Breaker, #4 Intent Sparklines, #9 Reflex-Model System 1 Triage, #5 Trait-Based Skill Injection.
- **Depends on:** Milestone 0. A reflex provider (the default local SLM, or an opt-in cloud provider such as Jev or a clone).
- **Exit criterion:** intent routing, context filtering, and the circuit breaker run on the reflex layer with a measured fallback path when the provider is unavailable.

### Milestone 2 — Full Hybrid Search

Extend search beyond grep to the full trifecta and routing.

- **Delivers:** #12 Vector Search, #15 Reflex Search Router, #16 Hybrid Reranking (RRF), #17 Lean Search Strategy. (#13 BM25 Keyword Search is deferred to scale-up; the router and RRF are built to accept it as a third engine when added.)
- **Depends on:** Milestone 0 (index, grep) and Milestone 1 (router). sqlite-vec (default vector store); LanceDB and Tantivy are optional scale-up backends, not MVP dependencies.
- **Exit criterion:** a query is routed between grep and vector search and merged via RRF, with vector embeddings computed lazily on file change.

### Milestone 3 — Sandbox and Execution Safety

Introduce isolated execution and the deterministic parts of the firewall.

- **Delivers:** #32 Ephemeral Isolated Execution, #33 Just-In-Time Provisioning, #35 Pluggable Sandbox Backends, #36 Resource Governance, #23 Compile-Gated Edit Loop, #59 Graceful Interruption, #61 Pre-Flight Environment Checks.
- **Depends on:** Milestone 0. Docker via `bollard` as the default backend, Tokio, cgroups; microsandbox is wired behind the same trait but stays opt-in until it stabilizes.
- **Exit criterion:** every tool call that runs code executes in a governed, disposable sandbox behind the `SandboxProvider` trait, with a clean shutdown path, on the Docker default.

### Milestone 4 — Context Firewall and Snapshots

The reasoning-rot prevention subsystem and time-travel, which depend on both the reflex layer and the sandbox.

- **Delivers:** #27 Stateless Execution Loops, #28 State Hand-off File, #29 Hard Session Destruction, #30 Event-Based and Temporal Resets, #31 Reflex-Driven Reset, #34 Snapshot and Reflex-Revert, #51 Reflex-Undo, #63 Dirty File Watchdog.
- **Depends on:** Milestone 1 (drift scoring) and Milestone 3 (sandbox snapshots).
- **Exit criterion:** the agent can be reset from a hand-off file on a milestone trigger and rolled back to a prior Snapshot Trio, with resolution of the snapshot-cost tension in section 8.

### Milestone 5 — Zero-Trust and Privacy

The security and privacy hardening layer.

- **Delivers:** #37 Authority-Based Context Firewall, #38 Quarantine Policies and Egress Filtering, #39 Local-First Structural Indexing, #40 Egress PII/Secret Redaction, #41 Encrypted State and Key Management, #42 Air-Gap Reasoning, #43 Transparent Egress Audit and Zero Telemetry, #68 Built-in Web Search and Fetch.
- **Depends on:** Milestone 3 (sandbox network path) and Milestone 4 (firewall). Requires resolving the privacy-vs-cloud-reflex and redaction-hot-path tensions in section 8 first. #68 depends on the firewall provenance tagging, sandbox network isolation, and redaction/audit all being in place, which is why it lands here rather than earlier.
- **Exit criterion:** data provenance gates sensitive sinks, egress is redacted and auditable, air-gap mode routes tagged files to a local model, and web search/fetch runs sandboxed with all retrieved content tagged untrusted.

### Milestone 6 — Local Model Strategy

Reduce cloud dependence with a two-tier local stack.

- **Delivers:** #48 Two-Tier Local Models, #49 Provider-Agnostic Localism, #50 Fill-In-The-Middle Ghost Writing, #53 Shadow Routing.
- **Depends on:** Milestone 1 (reflex abstraction) and Milestone 5 (air-gap routing). Candle (pure-Rust default) behind an inference trait, with `llama-cpp-rs` as an optional high-performance backend and Ollama/LocalAI for out-of-process hosting.
- **Exit criterion:** a task can run end to end on local models, with Shadow Routing choosing local vs. cloud by complexity.

### Milestone 7 — Rigor, Greenfield, and Enforcement

The higher-order rigor features that assume the full core, search, and firewall exist.

- **Delivers:** #11 Rigor Check for Technical Debt, #6 Shadow Validation, #24-26 Codebase Immune System, #18 ADR Index, #19 Reflex-Assisted Stack Selection, #20 Scaffolding Dependency Review, #21 Real-Time Index Bootstrapping, #22 Semantic Annotations, #52 LSP Diagnostics Gate, #54 Semantic Commit Log, #55 Capability-Based Permissions, #57 Schema-Validated Agent Output, #64 Human-in-the-Loop Triggers, #69 Built-in Git, GitHub, and GitLab Understanding, #70 User Skills with Hot Reload, #71 Pre-Commit Intent Audit.
- **Depends on:** Milestones 0-5. #69's native-git read grounding builds on the History table from Milestone 0, but its full mutating flow (safe push, PR/MR creation) needs HITL approval (#64) and the audited egress path (#43). #70 builds on the skill mechanism (#5) but needs the full governance stack (Keycard #55, sandbox #32, firewall #37) before user skills can be loaded safely, which is why both land here.
- **Exit criterion:** proposed changes are scored against project rigor rules and ADRs, LSP diagnostics gate edits, sensitive sinks require approval, commits are audited for intent-satisfaction before they land, the agent can read and act on local git plus GitHub/GitLab PRs and issues with mutating actions gated, and a user can scaffold a skill with Compass and load it via `compass reload` under the same permission model as built-in tools.

### Milestone 8 — Quality-of-Life Polish

The utility belt that makes it a daily-use production tool.

- **Delivers:** #58 Budget Guardrails, #62 Result Deduplication Cache, #65 Structured Flight Recorder, and the theming polish of #67 Themeable Rust TUI (built-in theme set, custom-theme import, capability detection, `NO_COLOR`), #66 Metadata Hygiene.
- **Depends on:** the milestones that produce the data each polishes (cost tracking, tool outputs, logs, snapshots). #67 builds on the TUI shell from Milestone 0.
- **Exit criterion:** budgets are enforced, repeated tool calls are cached, sessions are traceable and self-cleaning, and the TUI ships with themes users can customize and swap.

### Scale-Up (post-MVP, demand-driven)

Not a fixed milestone but a set of additions triggered by corpus size or workload, each already abstracted behind an interface so it slots in without reworking search:

- **#13 BM25 Keyword Search (Tantivy)** added alongside grep once live grep is too slow for keyword search on a large corpus.
- **LanceDB vector backend** swapped in for `sqlite-vec` for very large or multi-repo corpora.
- **Cloud sandbox backends** (E2B, Modal) via the `SandboxProvider` trait for a managed multi-tenant tier.

---

## 7. Positioning Summary

Compass moves from a niche Rust library to essential developer infrastructure by being the reflex, rigor, and safety layer any agent can plug into:

- **Reflex:** reflex-speed triage, routing, speculative pre-fetching, and drift detection (local by default, cloud-accelerated when opted in).
- **Rigor:** a queryable structural index, Hashline transactional edits, hard-coded validation, and first-class git plus GitHub/GitLab understanding.
- **Security:** ephemeral isolated sandboxes (Docker today, MicroVM as it matures) plus an authority-based context firewall, layered as defense-in-depth for AI rather than a single guaranteed boundary, including built-in web search and fetch that treats all retrieved content as untrusted.
- **Privacy:** local-first indexing, egress redaction, encrypted state, and air-gap mode for the most sensitive files.
- **Experience:** a polished, themeable Rust TUI that surfaces confidence, diffs, and approvals as a live dashboard instead of scrolling logs.
- **Extensibility:** users author their own skills (with Compass's help) and hot-reload them under the same permission model as built-in tools.

Where a standard harness lets the model overwrite files and hope for the best, Compass aims to give the agent the muscle memory of a senior engineer: grounding it in where the code actually is, enforcing the rules the developer set, gating changes through compile and rule checks before they surface, and clearing stale conversational context between missions while preserving project state in the database and logs.

---

## 8. Design Decisions and Open Questions

This section tracks design conflicts surfaced during review. Resolved items are recorded as decisions the rest of the document now reflects; the remaining open questions still need a decision before or during implementation.

### Resolved decisions

- **Privacy-first vs. cloud reflex layer (resolved).** The reflex layer runs a local small model by default; Jev and other cloud reflex providers are opt-in accelerators. This keeps the privacy guarantee honest: by default no code-derived data leaves the machine. Opting into a cloud reflex provider is an explicit choice that egresses reflex-path data to that provider, subject to the redaction filter. Reflected in sections 1, 2, 4, and features #1 and #9.
- **Redaction on the hot path (resolved).** Egress redaction is a correctness gate that runs before any cloud egress unconditionally, including the speculative pre-fetch snippet when a cloud reflex provider is enabled. If redaction ever conflicts with a latency target, latency loses. With the local reflex default there is no reflex-path egress at all, so the conflict does not arise in the common case. Reflected in features #1 and #40.
- **Snapshot cost vs. lean footprint (resolved).** Snapshots are delta/copy-on-write against a base image rather than full-memory dumps, retention is a bounded rolling window (small configurable default), full-memory snapshotting is opt-in, and cleanup is an explicit garbage-collection policy. Reflected in features #34, #51, and #66.
- **Reflex-model judgment load (resolved).** The reflex layer's authority is bounded by decision type: it owns classification, routing, and gating, while subtler semantic judgments (goal alignment, whether a diff satisfies intent, commit summaries) default to the reasoning model, with any reflex-produced judgment treated as an advisory first-pass that escalates rather than an authoritative verdict. Reflected in section 2 and features #3, #24, #31, #53, and #54.
- **Hash-prefix identity and locking (resolved).** Identity is always resolved against the full BLAKE3 hash; the short prefix the agent sees is a display/reference token only, never used to decide equality. The multi-agent "lock" claim is dropped: Hashline stale-context validation is optimistic concurrency (detect-and-reject), not a locking primitive, and coordinated multi-agent editing is deferred to a separate later mechanism. Reflected in features #44, #45, #46, and #47.
- **Data-analyst workflow scope (resolved).** The conversational data-analyst use case (hot-folder CSV/JSON, natural-language-to-SQL, insights over rows) is removed. Compass is a coding harness; the name, tagline, vision, and milestones are all coding-focused. DuckDB and the four data-analyst features are dropped from the document rather than carried as future scope.
- **"Encrypted at rest" scope (resolved).** Keys live in the OS keychain, a firm v1 commitment. At-rest protection of the `.compass` index directory relies on host full-disk or OS-level encryption; transparent application-level encryption of the SQLite store is an optional later feature, not a v1 guarantee. Reflected in feature #41 and the architecture table.
- **Model naming (resolved).** The prose refers to model tiers by capability (frontier reasoning model, mid-size local coding model, small local reflex model). Specific product names are confined to the candidates note below so they age in one place.
- **Reflex-provider independence (resolved).** The "Reflex" layer is a role, not a vendor. It runs a local model by default and treats Jev as one interchangeable implementation of the reflex-provider interface, on equal footing with local SLMs and open clones (OpenJev, Von, Laya). Nothing in the architecture depends on Jev specifically; if it never opens up or changes terms, Compass is unaffected beyond swapping the optional provider. Jev is named in the document only as a candidate, never as a requirement.
- **Tech-stack backends (resolved).** Several stack choices were made deliberately to favor a lean, pure-Rust, single-binary default while keeping heavier or less-mature options behind abstractions: Docker (`bollard`) is the default sandbox with microsandbox as the target primary once it stabilizes (#32, #35); `sqlite-vec` is the default vector store with LanceDB as the scale-up path; BM25/Tantivy is deferred past MVP in favor of live grep; N-hop traversal uses SQLite recursive CTEs rather than a separate graph library; git access uses `gitoxide` with a `git` CLI fallback rather than libgit2; and local inference defaults to Candle with `llama-cpp-rs` as an optional high-performance backend. See the architecture table, the store-count note, and the Scale-Up section.

### Open questions

- **Latency figures are unmeasured targets.** Triage, sandbox startup, undo, redaction, grep, and config-query latencies are now phrased as targets rather than facts, but none are benchmarked. The roughly-100ms reflex triage target refers to on-device or server-side compute; when a cloud provider is used, end-to-end latency includes a round-trip and will be higher. Every target needs validation against real measurements as its milestone ships (including the microsandbox start figure, to be pinned in Milestone 3).
- **How much judgment a small reflex model can bear.** The advisory-first-pass split (resolved decision above) sets the intended division of labor, but whether a small local reflex model is actually reliable enough at its assigned classification and routing tasks, and cheap enough to escalate the rest without adding latency, still needs validation against real models during Milestones 1 and 6.

### Model candidates (current, will age)

These are the specific models the source notes proposed, recorded in one place so the capability-tier language in the rest of the document does not need updating as models change:

- **Reasoning (cloud):** Claude 3.5 Opus / Sonnet, GPT-4o, Gemini Flash.
- **Local coding (reasoning tier):** Codestral 22B.
- **Local reflex (small):** Mistral Nemo 12B, Qwen 2.5-Coder 3B/7B, Qwen-2-0.5B, Llama-3-8B.
- **Cloud reflex candidates:** Jev (early access), or clones such as OpenJev, Von, Laya.

---

## Conclusion

On an existing project, Compass is designed to act as an auditor. On a greenfield project, it is designed to act as a foundry. By treating code as structured data, layering a fast reflex system over a deep reasoning model, isolating execution in disposable sandboxes, resetting the agent's context between missions to limit drift, and building safety and privacy into a Rust core, Compass aims to turn an AI agent from a chatbot that codes into a precision instrument that stays grounded in the codebase, regardless of language.
