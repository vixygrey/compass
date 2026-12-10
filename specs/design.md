<!-- markdownlint-disable MD013 -->

# Design Document

## Overview

This design implements the requirements in [requirements.md](requirements.md) for the whole of Compass. The source of truth for intent and rationale is [compass-overview.md](compass-overview.md), especially its section 8 resolved decisions, along with [VISION.md](../VISION.md) and [glossary.md](glossary.md). This document turns that intent into a buildable structure: crates, interfaces, data models, error handling, and tests. Capability numbers (#7, #44, and so on) refer to section 3 of the overview.

Compass is a single Rust binary built from a Cargo workspace. The Spinal_Loop is the engine. The three layers are capabilities it invokes: Reflex (fast, advisory, local by default), Reasoning (a swappable model behind a trait), and Rigor (deterministic storage, editing, and execution). Every subsystem plugs into the loop through one `Tool` interface or one of a small set of loop hooks.

Implementation language is Rust (2021 edition or later) on the Tokio runtime. Property tests use `proptest`; benchmarks use `criterion`.

### Key decisions

These are the decisions from the overview's section 8 that shape the code most. Each is cited where it applies.

1. **One engine, one file per scope.** All per-repo state lives in `.compass/state.db` (SQLite, WAL, `rusqlite`, `sqlite-vec`). A user-level `global.db` holds only authored global skills and rules. One Writer_Task per repo owns all writes; reads use a pool. A cross-process Repo_Lock guards the writer role, and a separate Global_Writer_Lock guards `global.db`, which sessions only read.
2. **Served-line ledger.** The Content_Hash_Ledger stores a file-level hash per indexed file and full BLAKE3 hashes only for lines a Tool has returned to the Agent. Every tool that returns lines attaches hashes. An unserved line cannot be edited. Every edit returns new hashes.
3. **Verify on read.** Startup and resume re-validate by size, mtime, then hash. Git ref changes trigger a scoped re-scan. Every query re-checks the files it is about to return.
4. **Reflex is advisory.** No deterministic gate depends on a Reflex_Output. Semantic judgments escalate to the reasoning model. Every reflex caller has a defined fallback.
5. **Pruning is visible.** Memory Triage and recall triage never delete silently: they leave Prune_Stubs with a retrieval tool.
6. **Skill guardrails are deterministic.** They never call a model. Fuzzy rules belong to the Immune_System.
7. **Provider usage for spend, one Reference_Tokenizer for estimates.** No tokenizer trait until a second implementation is scheduled.
8. **Seams only where a second implementation is scheduled.** Traits: `ReasoningProvider`, `ReflexProvider`, `Embedder`, `LocalInference`, `VectorStore`, `SearchEngine`, `SandboxProvider`, `LspClient`, `Tool`. Everything else is a concrete type.
9. **Privacy by default.** No egress on the default local path. Every egress path passes the Redaction_Filter and is recorded in the Egress_Audit. No telemetry. No cross-project learning. No multi-repo index. No hosted service.
10. **All nine milestones are committed.** The MLP is M0 to M3. Each crate below lists the milestone that introduces it.
11. **TrueNorth MCP is not a dependency.** It is a development tool for building Compass and is never linked or integrated (Requirement 62.5).

## Architecture

### Workspace layout

| Crate                 | Responsibility                                                                                                  | First milestone              |
| :-------------------- | :-------------------------------------------------------------------------------------------------------------- | :--------------------------- |
| `compass-cli`         | Binary entry point, command parsing, wiring                                                                     | M0                           |
| `compass-core`        | Spinal_Loop, `Tool` trait, loop hooks, events, Spinal_Stream                                                    | M0                           |
| `compass-store`       | Writer_Task, Read_Pool, locks, migrations, schema                                                               | M0                           |
| `compass-index`       | Indexer, tiers, Tree-Sitter grammars, Folder, Grounding_Service, Index_Validator, History                       | M0                           |
| `compass-hashline`    | Content_Hash_Ledger, Edit_Engine, Change_Sets                                                                   | M0                           |
| `compass-search`      | Grep_Engine, `SearchEngine`, `VectorStore`, Fusion, Search_Router                                               | M0 (grep), M2                |
| `compass-providers`   | `ReasoningProvider` adapters, `ReflexProvider`, `Embedder`, `LocalInference`, Reference_Tokenizer, Token_Ledger | M0, M1, M2, M6               |
| `compass-config`      | Config_Loader, layered config, Credential_Store, Preflight                                                      | M0, M3                       |
| `compass-tui`         | TUI event loop, panels, themes                                                                                  | M0, M8                       |
| `compass-headless`    | Headless_Frontend                                                                                               | M0 (frontend), M8 (contract) |
| `compass-reflex`      | Prefetcher, Memory_Triage, Circuit_Breaker, Triage_Service, Skill_Injector, Sparklines data                     | M1                           |
| `compass-skills`      | Skill_Compiler, Check_Registry, Recall_Engine, Memory_Store, guardrails, Skill_Loader                           | M2, M7                       |
| `compass-sandbox`     | `SandboxProvider`, Docker backend, Sandbox_Manager, Verification_Gate                                           | M3                           |
| `compass-session`     | Context_Firewall, Handoff_File, Snapshot_Manager, Session_Manager                                               | M4                           |
| `compass-security`    | Authority_Firewall, Redaction_Filter, Egress_Audit, Web_Access, Capability_Manager, HITL_Gate                   | M5, M7                       |
| `compass-rigor`       | Rigor_Engine, Immune_System, ADR_Index, LSP_Gate, Commit_Logger, Intent_Auditor                                 | M7                           |
| `compass-vcs`         | VCS_Integration (gitoxide reads, git CLI writes, forge clients)                                                 | M0 (history reads), M7       |
| `compass-ops`         | Budget_Guard, Dedup_Cache, Flight_Recorder, Hygiene                                                             | M8                           |
| `compass-consolidate` | Consolidator, behind the `consolidate` feature                                                                  | after the MLP                |
| `compass-bench`       | Benchmark_Harness, fixture corpus, eval sets, Task_Suite                                                        | M0                           |

Crates depend downward: `compass-core` and `compass-store` have no dependency on feature crates. Feature crates register with the loop at startup. A crate for a later milestone can exist as a stub so that earlier crates compile against its interface without implementing it.

### Layer view

```mermaid
flowchart TD
    DEV[Developer] --> FE[TUI or Headless_Frontend]
    FE --> LOOP[Spinal_Loop]

    subgraph Reasoning
        RP[ReasoningProvider adapters]
    end

    subgraph Reflex
        RX[ReflexProvider: choose, check, score]
        PF[Prefetcher] --> RX
        MT[Memory_Triage] --> RX
        CB[Circuit_Breaker] --> RX
        TS[Triage_Service] --> RX
        RC[Recall_Engine triage] --> RX
    end

    subgraph Rigor
        IDX[Indexer and Index_Validator]
        HL[Content_Hash_Ledger and Edit_Engine]
        SR[Search: grep, vector, fusion]
        SB[Sandbox_Manager and Verification_Gate]
        IM[Immune_System, Rigor_Engine, LSP_Gate]
        GR[Skill guardrails]
    end

    subgraph Security
        AF[Authority_Firewall]
        RF[Redaction_Filter]
        EA[Egress_Audit]
        CM[Capability_Manager]
        HG[HITL_Gate]
    end

    LOOP --> RP
    LOOP --> Reflex
    LOOP --> Rigor
    LOOP --> Security
    RP -->|egress| RF --> EA
    IDX --> ST[(state.db)]
    HL --> ST
    SR --> ST
    GS[(global.db)] -.read-only in sessions.-> LOOP
    LOOP --> SS[Spinal_Stream JSONL]
```

### Turn sequence

```mermaid
sequenceDiagram
    participant D as Developer
    participant L as Spinal_Loop
    participant T as Triage and Recall
    participant R as ReasoningProvider
    participant G as Gates
    participant X as Tool

    D->>L: objective
    L->>T: triage, recall, prune (advisory)
    T-->>L: tool registry, injected skills, stubs
    L->>G: budget pre-check, redaction
    L->>R: model call (stream)
    R-->>L: tool call
    L->>G: authority, capability, guardrails, HITL
    G-->>L: allow or deny
    L->>X: dispatch
    X-->>L: observation with served-line hashes
    L->>L: append Spinal_Stream, update ledger
    L->>R: observation
    R-->>L: turn complete
    L->>G: verification, immune system, intent audit (as configured)
    L-->>D: result
```

### Loop hooks

The loop exposes a fixed set of hook points. Each subsystem registers for the hooks it needs. Hooks run in registration order within a priority band, and any hook can short-circuit with a typed decision.

| Hook                | Typical users                                                                                |
| :------------------ | :------------------------------------------------------------------------------------------- |
| `on_session_start`  | Index_Validator, Session_Manager, always-on skills, Preflight report                         |
| `before_model_call` | Triage_Service, Recall_Engine, Skill_Injector, Memory_Triage, Budget_Guard, Redaction_Filter |
| `on_stream_tokens`  | Prefetcher                                                                                   |
| `before_tool_call`  | Authority_Firewall, Capability_Manager, guardrails, HITL_Gate, Dedup_Cache                   |
| `after_tool_call`   | Memory_Triage, Content_Hash_Ledger, Flight_Recorder, Token_Ledger                            |
| `on_change_set`     | Immune_System, Rigor_Engine, LSP_Gate, Verification_Gate, Indexer                            |
| `on_turn_end`       | Circuit_Breaker, Context_Firewall, Memory_Store write gate, injection stripping              |
| `before_commit`     | Intent_Auditor, commit-time Verification_Gate                                                |
| `on_session_end`    | Hygiene, Session_Manager                                                                     |

## Components and Interfaces

Interfaces are Rust sketches, not final signatures. Each section names the requirements it implements.

### Spinal loop and tools (`compass-core`, Requirements 1, 3.6 to 3.8)

```rust
#[async_trait]
pub trait Tool: Send + Sync {
    fn id(&self) -> ToolId;
    fn schema(&self) -> &ToolSchema;           // schemars-generated
    fn class(&self) -> ToolClass;              // ReadOnly | Mutating | Sink
    async fn call(&self, args: Value, cx: &ToolCx) -> Result<Observation, ToolError>;
}

pub struct SpinalLoop {
    reasoning: Arc<dyn ReasoningProvider>,
    tools: ToolRegistry,
    hooks: HookRegistry,
    stream: SpinalStream,
    state: SessionState,
}

impl SpinalLoop {
    pub async fn run_turn(&mut self, objective: Objective) -> TurnOutcome;
}
```

- A `ToolError` becomes a typed observation returned to the model; the turn continues (Requirement 1.4).
- Every model call, tool call, observation, and hook decision is appended to the Spinal_Stream before the next step (Requirement 1.5).
- `Observation` carries any file lines as `ServedLine { text, hash }`, so the ledger hook can record them (Requirements 6.3, 8.2, 9.2).
- An `echo` tool is registered in M0 to prove the loop independently of any capability (Requirement 1.6).
- `ToolClass` drives Sink handling everywhere: Prefetcher never stages a `Sink`, Dedup_Cache never caches one, guardrail defaults withhold one.

### Spinal_Stream (`compass-core`, Requirements 1.5, 58)

- One JSONL file per session under `.compass/sessions/<id>/stream.jsonl`, append-only.
- Events are a single `enum SpinalEvent` with variants for model calls, tool calls, observations (by hash, not full text, above a size threshold), gate decisions, reflex outputs, prune and misprune events, recall events, and usage.
- Events carry ids, counts, and hashes; source code above a short excerpt length is never written, so the stream is safe to keep.
- The TUI, Flight_Recorder, Token_Ledger, Headless_Frontend, and Consolidator are all readers of this stream.

### Reasoning provider (`compass-providers`, Requirement 2)

```rust
#[async_trait]
pub trait ReasoningProvider: Send + Sync {
    async fn stream(&self, req: ModelRequest) -> Result<ModelStream, ProviderError>;
}

pub struct ModelRequest { pub messages: Vec<Message>, pub tools: Vec<ToolSchema>, pub settings: GenSettings }
pub enum StreamItem { Token(String), ToolCall(ToolCall), Usage(Usage), Done }
```

- Each adapter maps its vendor schema to `Message`, `ToolCall`, and `Usage` and back. The Anthropic adapter ships in M0 as the Reference_Adapter; others follow with no loop change.
- A response that fails to parse yields `ProviderError::Malformed` and no `ToolCall` items (Requirement 2.6). Partial tool calls are buffered until complete and discarded on error.
- Egress passes through `compass-security`'s redaction and audit middleware before the HTTP request is built (Requirements 17.6, 39).

### Reflex provider (`compass-providers`, Requirement 3)

```rust
#[async_trait]
pub trait ReflexProvider: Send + Sync {
    async fn choose(&self, q: ChooseRequest) -> Result<Choice, ReflexError>;   // label ∈ options
    async fn check(&self, q: CheckRequest) -> Result<Verdict, ReflexError>;    // pass/fail + confidence ∈ [0,1]
    async fn score(&self, q: ScoreRequest) -> Result<Score, ReflexError>;      // value ∈ [lo, hi], uncertainty flag
}
```

- Default implementation: a small quantized model via Candle, in process, no network.
- Cloud implementations share the `reqwest` transport and the redaction middleware.
- Every call has a deadline. `ReflexError::Unavailable` or `Timeout` triggers the caller's fallback, which is documented per caller below and recorded as an event.
- Outputs are validated: a `Choice` outside its options, or a score outside its bounds, is treated as `Unavailable`.

### Storage (`compass-store`, Requirement 4)

```rust
pub struct Store { writer: WriterHandle, readers: ReadPool, lock: RepoLock }

pub struct WriterHandle { tx: mpsc::Sender<WriteRequest> }
impl WriterHandle {
    pub async fn submit<T>(&self, op: WriteOp<T>) -> Result<T, StoreError>;   // applied in order
}
```

- The Writer_Task runs on a dedicated thread with one `rusqlite::Connection`. It drains the queue in FIFO order and runs each `WriteOp` in its own transaction unless the op is a batch (a Change_Set, a sync plan, or a migration), which runs as one transaction.
- The Read_Pool holds read-only connections; WAL lets them run during writes. All SQLite calls are off the async runtime.
- `RepoLock` is a lock file in `.compass/` with OS advisory locking and the holder's PID and start time. A second process gets `LockState::HeldBy(pid)` and opens read-only or declines. A dead holder (PID not running, or PID reused with a different start time) is reclaimed.
- `GlobalWriterLock` is the same mechanism beside `global.db`, taken only by authoring commands (`compass skill sync`, `compass init`, global hygiene).
- Migrations are numbered SQL files embedded in the binary. Each runs in one transaction, and `schema_meta.version` is updated in that transaction. A newer on-disk version opens read-only with an error naming both versions.

### Indexer and tiers (`compass-index`, Requirements 5, 15.5 to 15.7, 45)

```rust
pub enum Tier { Full { lang: LangId }, Content, Opaque }

pub struct Indexer { grammars: GrammarSet, writer: WriterHandle, cfg: IndexConfig }
impl Indexer {
    pub fn classify(&self, path: &Path, head: &[u8], size: u64) -> Tier;
    pub async fn index_file(&self, path: &Path) -> Result<FileIndexed, IndexError>;  // one transaction per file
    pub async fn build(&self, root: &Path, progress: ProgressSink) -> Result<BuildReport, IndexError>;
}
```

- `classify` uses extension, content sniffing (NUL bytes, known generated markers), and the size cap. Ignored paths never reach it (the `ignore` walker filters first).
- `GrammarSet` is the statically linked core set plus any runtime-loaded libraries listed in config; loading a runtime grammar logs the single-binary warning.
- `index_file` parses with Tree-Sitter, extracts symbols, relationships, and imports, computes each symbol's `body_hash` (BLAKE3 of the body byte span), computes the file-level hash, and submits one write op that replaces the file's rows. This per-file unit makes an interrupted build a valid partial index (Requirement 15.6).
- `build` skips files whose stored file hash matches disk, so re-running after interruption continues where it stopped (Requirement 15.7).
- After every Change_Set the Edit_Engine calls `index_file` for touched files inside the same transaction (real-time bootstrapping, Requirement 45.1).
- N-hop traversal is a recursive CTE over `relationships` with a depth bound.
- The History table is filled from `compass-vcs` reads: recent commits per file and a churn score.

### Folder and Grounding_Service (`compass-index`, Requirements 6, 7)

- `fold(file) -> FoldedView` returns signature, import, and type lines as `ServedLine`s and replaces each body with a placeholder naming the symbol. `body(symbol) -> Vec<ServedLine>` returns one body.
- Fold mode is config: `folded` (default) or `folded_eager_unfold`, chosen by the M0 benchmark gate outcome.
- `query_symbols(name)` searches the `symbols` table (exact, then case-insensitive, then edit-distance ranked). A miss returns `NotInIndex { suggestions }` with suggestions drawn only from existing rows. When content-indexed files exist that a grep could match, the response includes a `try_grep` hint instead of an assertion that the symbol cannot exist.
- Every path in a result passes through `IndexValidator::verify(path)` first (Requirement 7.4).

### Grep engine (`compass-search`, Requirement 8)

- `grep(query) -> Vec<Match>` uses `grep-searcher`, `grep-regex`, and the `ignore` walker. Opaque files are skipped by tier. Each match line is returned as a `ServedLine`.
- An invalid pattern returns `SearchError::BadPattern { pattern, reason }`.
- Grep implements `SearchEngine` so the router and fusion treat it like any other engine.

### Content-Hash Ledger (`compass-hashline`, Requirement 9)

```rust
pub struct Ledger { readers: ReadPool, writer: WriterHandle }
impl Ledger {
    pub async fn record_served(&self, file: FileId, lines: &[(LineNo, Hash)]) -> Result<(), StoreError>;
    pub fn resolve(&self, file: FileId, prefix: &str) -> Result<Hash, ResolveError>;   // Unknown | Ambiguous
    pub async fn drop_served(&self, file: FileId) -> Result<(), StoreError>;
}
```

- Served hashes are stored per file as a packed BLOB of 32-byte hashes keyed by session, with the line number each was served at. Identity is always the full hash.
- `resolve` looks only at hashes served for that file. More than one match is `Ambiguous`; none is `Unknown`. The Display_Prefix length grows automatically for a file when served hashes would otherwise collide.
- `drop_served` runs when the Index_Validator sees a file-level hash change from outside Compass.
- Hygiene evicts served sets whose sessions have ended and are past retention.

### Edit engine and change sets (`compass-hashline`, Requirements 10 to 12)

```rust
pub enum EditOp {
    Replace { targets: Vec<Prefix>, content: Vec<String> },
    Remove  { targets: Vec<Prefix> },
    Insert  { anchor: Prefix, position: Before | After, content: Vec<String> },
}
pub enum FileOp { Create { path, content }, Delete { path }, Move { from, to } }

pub struct ChangeSet { pub edits: Vec<(PathBuf, EditOp)>, pub files: Vec<FileOp> }
pub struct Applied { pub new_hashes: Vec<(PathBuf, Vec<(LineNo, Hash)>)> }

impl EditEngine {
    pub async fn apply(&self, cs: ChangeSet, cx: &EditCx) -> Result<Applied, EditError>;
}
```

Apply algorithm, all inside one Writer_Task batch:

1. Resolve every prefix to a full Served_Line_Hash; any `Unknown` or `Ambiguous` fails the set (Requirements 9.4, 9.5, 10.2).
2. Read each target file from disk and re-hash target and anchor lines; any mismatch fails with `StaleContext` and notifies the Context_Firewall (Requirement 11).
3. Reject a `Replace` whose targets are every line of an existing file (Requirement 10.4), a `Create` on an existing path (12.4), and a `Delete` whose file-level hash differs from the ledger (12.5).
4. Route any `Delete` to the authorization chain as a Sink before writing.
5. Compute new contents with `similar`, write each file to a temp file and record the original bytes in a restore journal.
6. Rename temp files into place, update the index (`index_file`), ledger, and `History` (for moves), then commit the transaction. Commit is the commit point.
7. On any failure after step 5, restore originals from the journal and roll back (Requirement 12.2).
8. Return the hashes of every new or changed line and record them as served (Requirement 10.3).

`Move` updates `path` on existing rows and served sets without re-hashing (Requirement 12.6).

### Index validator (`compass-index`, Requirement 13)

```rust
pub struct IndexValidator { indexer: Arc<Indexer>, ledger: Arc<Ledger>, pending: PendingSet }
impl IndexValidator {
    pub async fn startup_scan(&self) -> ScanReport;                 // size+mtime, then hash, then re-parse
    pub async fn on_git_change(&self, old: ObjectId, new: ObjectId);
    pub async fn verify(&self, path: &Path) -> Result<(), IndexError>;   // called before any query result
    pub async fn on_fs_event(&self, ev: notify::Event);
}
```

- `verify` stats the file; a size or mtime difference (or any difference on an always-hash path) triggers hash comparison, and a hash difference triggers `index_file` and `drop_served`. Results are returned only after verify completes (Requirement 13.4).
- During a bulk scan, files are placed in `PendingSet`; `verify` on a pending file awaits that file's completion (13.5).
- `on_git_change` asks `compass-vcs` for the diff between commits; if unavailable it falls back to the full stat scan (13.2, 13.3).
- `on_fs_event` handles watchdog events for single files and notifies the Context_Firewall in M4 (13.7).

### Configuration, onboarding, and credentials (`compass-config`, Requirements 14 to 18)

```rust
pub struct ResolvedConfig { values: BTreeMap<KeyPath, (Value, Source)> }
pub enum Source { Default, UserGlobal(PathBuf), Project(PathBuf), Env(String) }

impl ConfigLoader {
    pub fn load(&self) -> Result<ResolvedConfig, ConfigError>;  // all or nothing
    pub fn explain(&self, key: &KeyPath) -> Option<&Source>;
}
pub enum CredentialRef { Env(String), Keychain(String) }
```

- Layers merge per key in order Default, UserGlobal, Project, Env (Requirement 16). `explain` reports the winning source.
- Parse and schema validation happen for every file before merging; any error returns `ConfigError { file, field, reason }` and nothing is applied (14.6).
- Credential fields accept only `env:NAME` or `keychain:NAME`. A value that is neither, or that matches a secret pattern, is refused (17.3, 17.4).
- `CredentialStore` wraps `keyring`; when no platform store is reachable it uses an encrypted file in the platform data directory and emits a one-time degraded notice (18.2). Secrets are never written in plaintext (18.4).
- YAML from untrusted sources is parsed with `serde-yaml-bw` limits; developer YAML with `serde_yaml_ng` (14.3, 14.4).
- `compass init` runs Preflight, creates `.compass/` and its `.gitignore` entry (idempotently), writes the commented minimal project config, creates `global.db` under the Global_Writer_Lock if missing, and runs `Indexer::build` (Requirement 15).
- Preflight (M3 for the full set) probes the container engine, C toolchain (only if runtime grammars are configured), language servers, OS credential store, and verification-command binaries, and returns a capability report shown before the first turn (Requirement 34.2 to 34.4).

### Token counting and accounting (`compass-providers`, `compass-ops`, Requirements 20, 56, 57)

```rust
pub struct ReferenceTokenizer { bpe: tiktoken_rs::CoreBPE }   // cl100k_base, pinned crate version
pub enum Tokens { Reported(u32), Estimated(u32) }
pub struct LedgerEntry { call: CallId, kind: CallKind, input: Tokens, output: Tokens, cost: Cost }
pub enum Cost { Priced(Money), Zero, Unknown }
```

- Usage from the provider is `Reported`; otherwise the ReferenceTokenizer produces `Estimated` (20.1, 20.2). No remote counting endpoint exists in the code (20.5).
- Budget_Guard pre-check: `estimate(request) * (1 + margin) <= remaining`, else `BudgetError::WouldExceed`. Settlement subtracts reported usage (56.2, 56.3).
- Rollups are computed by folding ledger entries; `CallKind` is one of `Reasoning`, `ReflexEscalation`, `CompileRetry`, `CommitGate`, `RecallInjection`, `LocalModel` (57.2).

### TUI and headless frontends (`compass-tui`, `compass-headless`, Requirements 19, 24, 60)

```rust
pub enum UiEvent { Input(crossterm::event::Event), Tick, Domain(SpinalEvent) }
pub fn reduce(state: UiState, ev: UiEvent) -> UiState;   // pure
```

- One `mpsc::Receiver<UiEvent>` fed by `crossterm::EventStream`, a Tokio interval at the frame cap, and a subscription to domain events. The UI task `select!`s, calls `reduce`, and renders. Domain code never touches `UiState` (19.2, 19.3).
- Panels: conversation, diff, approvals, trace, cost meter, Sparklines (signals shown as unavailable when no reflex provider is active).
- Themes: `theme.toml` or `[theme]`, `NO_COLOR`, and capability detection select a palette; built-in themes and import arrive in M8.
- The Headless_Frontend subscribes to the same domain events and writes them as JSONL to stdout. It resolves HITL holds by policy: deny unless the Sink class is pre-authorized by config or flag, and records each decision (60.2, 60.3). It exits non-zero on an unmet gate, a denied required approval, or a budget cap, after printing the summary event (60.4, 60.5).

### Reflex features (`compass-reflex`, Requirements 21 to 26)

**Prefetcher.** On `on_stream_tokens`, after 50 to 100 tokens, call `choose` over the registered tool ids. Stage a pre-warm only if confidence is above threshold, the tool's `ToolClass` is `ReadOnly`, and its declared pre-warm cost is `Low`. Staged work runs in a scratch context whose results are either adopted by the real call or dropped with no observable effect. A semaphore caps in-flight speculations. Every prediction records hit or miss.

**Memory_Triage.** On `after_tool_call`, outputs above a size threshold are chunked and scored. A chunk is pruned only if its score is confident and below threshold. Pruned chunks go to a `TurnSideStore` keyed by chunk id, and a `PruneStub` replaces them in the observation. `show_pruned(ids)` returns them. Each retrieval is a `Misprune` event. With no reflex provider, nothing is pruned. The side store is dropped on context reset.

**Circuit_Breaker.** Every N turns (configured, 3 to 5), `score` goal alignment and append it to a window. If the window trend is non-increasing, ask the Reasoning_Provider a fixed confirmation question. Only a confirming answer halts the turn and requests a Developer check-in.

**Triage_Service.** On `before_model_call` for a new objective, `choose` an intent class and candidate files, and `choose` between symbol lookup and text search. A deterministic high-risk command list (with the reflex `check` as a second layer) blocks dangerous requests before the model call. With no reflex provider, the objective passes through.

**Skill_Injector.** Maps intent classes to skill sets. The loaded set for a turn is `core ∪ skills_for(class)`; with no triage, the configured default set. From M2, skills come from Compiled_Skills via the Recall_Engine.

### Search (`compass-search`, `compass-providers`, Requirements 27 to 29)

```rust
#[async_trait] pub trait SearchEngine { fn id(&self) -> EngineId; async fn search(&self, q: &Query, k: usize) -> Result<Vec<Hit>, SearchError>; }
#[async_trait] pub trait VectorStore { async fn upsert(&self, items: Vec<VecItem>) -> Result<(), StoreError>; async fn knn(&self, v: &[f32], k: usize, filter: Filter) -> Result<Vec<Hit>, StoreError>; }
#[async_trait] pub trait Embedder { fn model_id(&self) -> &str; fn dim(&self) -> usize; async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError>; }

pub fn rrf(lists: &[Vec<Hit>], k: usize, c: f32) -> Vec<Hit>;   // pure
```

- Defaults: grep and FTS5 as `SearchEngine`s, `sqlite-vec` as `VectorStore`, a Candle code embedder as `Embedder`.
- Router present: route by intent; router absent: fan out to all engines and fuse (28.3).
- Embeddings are keyed by `(item, embedder_model_id)`. A model change marks all vectors for re-embedding and queries filter by the current model id, so vectors from different models are never compared (27.5).
- The Indexer enqueues embedding only for files whose file-level hash changed since their last embedding (29.2).
- BM25 (Tantivy) and LanceDB are later implementations of the same traits.

### Compiled skills, recall, and memory (`compass-skills`, Requirements 30, 54)

```rust
pub struct SkillCompiler { parsers: Vec<Box<dyn SkillSourceParser>>, checks: &'static CheckRegistry, tools: ToolIdResolver }
impl SkillCompiler { pub async fn sync(&self, repo: Option<&Repo>) -> SyncReport; }   // per-scope transactions

pub enum CheckKind { Deterministic, Reflex }
pub static CHECK_REGISTRY: CheckRegistry;   // compiled-in ids and kinds

pub struct RecallEngine { engines: Vec<Arc<dyn SearchEngine>>, vectors: Arc<dyn VectorStore>, embedder: Arc<dyn Embedder>, reflex: Option<Arc<dyn ReflexProvider>> }
impl RecallEngine { pub async fn recall(&self, objective: &str) -> RecallSet; }   // never errors

pub trait GuardrailCheck { fn id(&self) -> CheckId; fn evaluate(&self, call: &ToolCall, index: &StructuralReader) -> CheckOutcome; }
pub enum CheckOutcome { Pass, Fail, NotEvaluable }
pub fn guard(call: &ToolCall, active: &[CompiledSkill], checks: &CheckImpls, index: &StructuralReader) -> GuardDecision;
```

- **Sources and scope.** Repo sources in `compass/skills/` (configurable), global sources in the user config directory. Directory decides scope; a mismatched `scope` field, a non-deterministic check, unknown ids, global `linked_symbols`, and Markdown without front matter are rejected. Global sources naming repo paths produce a warning. `.compass/` is never read.
- **Sync.** Builds a plan per scope (insert, update, retire, unchanged) keyed by id and a BLAKE3 hash of the normalized source. Global plan first under the Global_Writer_Lock, then the repo plan through the Writer_Task. One scope failing leaves its file unchanged, the other still applies, and the command exits non-zero. Re-running applies only what is missing.
- **Sessions.** Attach `global.db` read-only on every pooled connection. No session code path holds a write connection to it.
- **Recall (slice A).** Embed objective, query FTS5 and vectors through the traits, `rrf`, top K. Keyword-only on embedder failure. Record `embed`, `query`, and `total` latency separately.
- **Slice B.** Triage with `score` and `choose`, keep uncertain, untriaged fallback, dropped-skill stub plus `load_skill` tool, one-hop `requires_rule` expansion, registry `core ∪ required_tools`, injection capped by `select_within_budget` (a ranked prefix), stripped at turn end by turn id, always-on skills loaded within budget with repo precedence.
- **Guardrails.** `guard` is synchronous and deterministic. Any `Fail` denies; a `NotEvaluable` check applies the skill's `withhold` or `escalate` policy, defaulting to withhold for `Sink` and allow for `ReadOnly`. Final authorization is `authority_allows && capability_allows && guard == Allow`.
- **Memory.** `memory_triple` rows with optional `symbol_id`; staleness set in the same transaction as a symbol deletion or `body_hash` change. Write gate order: redact, secret re-scan, reflex `check` and `score`, duplicate merge, contradiction hold, write. Reflex unavailable means reject. No path writes repo-derived data to `global.db`.

### Sandbox and verification (`compass-sandbox`, Requirements 31 to 33)

```rust
#[async_trait]
pub trait SandboxProvider: Send + Sync {
    async fn ensure_image(&self, def: &ImageDef) -> Result<ImageRef, SandboxError>;
    async fn create(&self, spec: SandboxSpec) -> Result<SandboxHandle, SandboxError>;
    async fn exec(&self, h: &SandboxHandle, cmd: Command) -> Result<ExecStream, SandboxError>;
    async fn snapshot(&self, h: &SandboxHandle) -> Result<SnapshotRef, SandboxError>;
    async fn restore(&self, h: &SandboxHandle, s: &SnapshotRef) -> Result<(), SandboxError>;
    async fn dispose(&self, h: SandboxHandle, mode: DisposeMode) -> Result<(), SandboxError>;  // Destroy | Revert | Freeze
}
pub struct SandboxSpec { pub limits: Limits, pub network: NetworkPolicy, pub mounts: Overlay, pub trust: TrustLevel }
```

- Docker via `bollard` is the default; microsandbox and user-owned E2B or Modal are opt-in implementations. Cloud backends route all transfers through redaction and audit.
- The image definition is versioned in the binary; `ensure_image` builds or pulls once and rebuilds on version change.
- `Limits` covers CPU, memory, wall clock (`tokio::time::timeout`), and storage. `NetworkPolicy::Default` blocks local subnets and metadata endpoints; `NetworkPolicy::None` is used for low-trust code (38.3).
- The workspace is mounted through a copy-on-write overlay, so host files change only when a Change_Set is applied by the Edit_Engine.
- Output streams to the loop over `mpsc` without blocking.
- **Verification_Gate.** On `on_change_set`, runs the compile check and each `rigor.yaml` command in a sandbox. A failing `blocking` command returns the error log plus grep hits for paths and symbols the log names; `advisory` failures are reported; `scope: commit` commands run only in `before_commit`. A missing tool skips with a HITL prompt.
- **Interruption.** A signal handler cancels the loop, disposes sandboxes, checkpoints the WAL, and writes a partial-work snapshot before exit (34.1).

### Context firewall, snapshots, sessions (`compass-session`, Requirements 35 to 37)

- **Triggers.** Milestone events from the loop (successful compile, write, module switch), a watchdog timer, stale-context and external-edit notices, and reflex drift. A drift trigger that would discard significant work asks the Reasoning_Provider to confirm first.
- **Reset.** Ask the Agent for a Handoff_File (objective, completed actions, roadblocks, next steps), persist it under the session directory, drop the conversation, and start a new context of system prompt plus Handoff_File plus validated facts. Durable state is untouched.
- **Snapshot_Trio.** `{ store: SavepointRef, sandbox: SnapshotRef, files: ChangeSetJournalRef }`, taken at safe states, delta-based, in a ring buffer of configurable size. `reflex_undo` reverts the most recent Change_Set to the nearest trio. Before restoring, each file is checked against its expected hash; a mismatch raises a HITL prompt (keep, apply, abort).
- **Sessions.** `sessions` table with id, objective, timestamps, outcome, latest handoff path, and stream path. `resume` runs `IndexValidator::startup_scan`, then seeds a new context from the stored Handoff_File. No model context is serialized.

### Security (`compass-security`, Requirements 38 to 40, 48, 50)

```rust
pub enum TrustLevel { High, Medium, Low }
pub struct Provenance { pub level: TrustLevel, pub sources: Vec<SourceRef> }

pub struct Redactor { patterns: PatternSet, slm: Option<Arc<dyn ReflexProvider>> }
impl Redactor { pub fn redact(&self, text: &str) -> Redacted; }   // runs before every egress

pub struct EgressAudit { log: AppendOnlyLog }
pub struct CapabilityToken { pub caps: BTreeSet<Capability>, pub issued: Instant }
```

- Every context item carries `Provenance`. Developer input is High, repository content is Medium, web content is Low. Derived content takes the lowest level of its inputs. A Sink is authorized only if no Low item is in its authorizing provenance.
- Low-trust-influenced code runs only with `NetworkPolicy::None` and no host write mounts.
- Egress middleware wraps every HTTP client: `redact`, then send, then `EgressAudit::record { dest, bytes, redactions }`. Air-gap tags make the middleware refuse any request carrying content from a `privacy: local` file.
- `CapabilityToken` is issued per sandbox session; `downgrade` removes capabilities on drift; there is no upgrade path except a HITL approval.
- `HitlGate::hold(sink) -> Approval` blocks the call until the TUI answers, or applies headless policy.
- **Web_Access.** Disabled unless enabled per project and never in air-gap mode. Requests go through the sandbox network path and egress middleware. Responses are size- and time-bounded, HTML is converted to text with scripts and active content removed, and everything returned is tagged Low.

### Local models and shadow routing (`compass-providers`, Requirement 41)

```rust
#[async_trait]
pub trait LocalInference: Send + Sync {
    async fn generate(&self, req: GenRequest) -> Result<GenStream, InferError>;
    async fn fill_in_middle(&self, prefix: &str, suffix: &str) -> Result<String, InferError>;
}
```

- Candle by default; `llama-cpp-rs` behind a Cargo feature; Ollama or LocalAI as an HTTP backend. A local `ReasoningProvider` adapter wraps `LocalInference`.
- Shadow_Router `score`s complexity and picks the local or cloud tier by threshold; a Developer escalation forces the cloud tier. With every tier local, no network client is constructed.

### Rigor, greenfield, and enforcement (`compass-rigor`, Requirements 42 to 47, 49, 53)

- **Rigor_Engine.** Computes cyclomatic complexity from the Tree-Sitter AST per changed function, and detects dependency drift by comparing new manifest entries against existing ones through a known-equivalents table. Records metrics per commit in a `health` table. Shadow validation runs configured reflex `check`s in parallel; a critical failure intercepts the write.
- **Immune_System.** On `on_change_set`, three stages run concurrently: reflex detection (advisory), deterministic Rigor Constraint matching over the diff, and escalation to the Reasoning_Provider for semantic flags. A deterministic violation rejects immediately, reverts the Change_Set, and returns a typed error. A reflex flag alone never blocks.
- **ADR_Index.** `adr.yaml` loads into `adr` rows and vectors. Proposals are checked against stack decisions; a conflict names the ADR. Stack selection writes a Rigor Rule. Scaffolding review flags known-insecure dependencies from a local advisory list deterministically and redundant ones as advisory.
- **LSP_Gate.** `LspClient` trait over `lsp-types` and a JSON-RPC stdio transport. Spawns servers, runs `initialize`, syncs documents, collects `publishDiagnostics`, waits for a quiescence window or timeout off the loop task, and returns errors in changed files. A missing server raises a HITL prompt; the answer is written to user config.
- **Commit_Logger.** On reset, asks the Reasoning_Provider for an intent-versus-outcome entry, appends it to `LOG.md`, and indexes it as a vector. Failures are recorded and never block.
- **Schema-validated output.** Structured outputs are validated against `schemars` schemas; failures return the errors to the Agent for a corrected output.
- **Intent_Auditor.** On `before_commit`, asks the Reasoning_Provider to score the diff against the objective. Below threshold keeps the task open with the gaps; a Developer override proceeds and is recorded.

### Version control (`compass-vcs`, Requirement 51)

- Reads with `gitoxide`: branches, status, blame, log, and commit diffs (also used by the Index_Validator).
- Writes through the `git` CLI, one wrapper per operation, so each can move to `gitoxide` independently when it meets the watch-list bar.
- Forge access through `gh` and `glab` (or their APIs) for PRs, MRs, issues, review comments, and CI status. `git push`, `gh pr create`, and `glab mr create` are `ToolClass::Sink`. Tokens come from the Credential_Store; requests pass the egress middleware.

### User skills (`compass-skills`, Requirement 52)

- Scaffold writes a Skill_Source, a tool schema, and a stub into the repo skills directory.
- `compass reload` and file-watch mode run `SkillCompiler::sync` and swap the live registry atomically between turns.
- Declarative and WASM or script skills reload in process; compiled Rust skills rebuild and reload.
- Every user skill declares capabilities in its manifest; the Capability_Manager enforces them, code runs in a sandbox, and calls pass the Authority_Firewall and HITL rules like built-in tools.

### Consolidation (`compass-consolidate`, Requirement 55)

- Present only with `--features consolidate`, which adds the optional `duckdb` dependency.
- Refuses to run while another process holds the Repo_Lock. Reads `state.db` through DuckDB's SQLite attachment, read-only, and reads Spinal_Stream files.
- Computes per-repo `skill_stats` and confidence decay in memory, then submits one Writer_Task batch. Writes proposals to `.compass/proposals/` only. Never opens `global.db`.

### Operations (`compass-ops`, Requirements 56 to 59)

- **Budget_Guard** as described under token counting.
- **Dedup_Cache.** Keyed by `(tool_id, args_hash, input_fingerprint)`, where the fingerprint covers the file-level hashes of the files the call reads. Only `ReadOnly` tools are cached; entries expire after the TTL.
- **Flight_Recorder.** Pretty-prints a session's Spinal_Stream, including recall, triage, prune, guardrail, and misprune events.
- **Hygiene.** Runs at startup and session end: prunes snapshots outside the window, caps logs and streams by size and age, collects orphaned sandbox deltas and image layers, evicts served-line sets, and prunes retired repo skills and orphaned stats. Global pruning runs only from an authoring command holding the Global_Writer_Lock.

### Benchmark harness (`compass-bench`, Requirement 61)

- `proptest` suites live beside each crate; `compass-bench` holds the `criterion` benches, the versioned fixture corpus, the labeled evaluation sets (routing, retrieval, recall relevance), and the Task_Suite.
- Task_Suite tasks are directories with a starting repo state, an objective, and a check script. A runner executes each task through Compass and through a plain-wrapper baseline with folding, triage, recall, and gates disabled, on the configured frontier model, and records completion, tokens (Reference_Tokenizer), and wall-clock time.
- Each milestone's benchmark gate is a named bench target whose output is written to a results file and copied into the overview's headline-figures table when a milestone exits.

## Data Models

### Files on disk

| Path                                                          | Contents                               | Tracked by git     |
| :------------------------------------------------------------ | :------------------------------------- | :----------------- |
| `<repo>/.compass/state.db`                                    | Repo_Store                             | no (gitignored)    |
| `<repo>/.compass/repo.lock`                                   | Repo_Lock                              | no                 |
| `<repo>/.compass/sessions/<id>/`                              | `stream.jsonl`, `state_handoff.md`     | no                 |
| `<repo>/.compass/proposals/`                                  | consolidation proposals                | no                 |
| `<repo>/.compass/snapshots/`                                  | sandbox deltas and change-set journals | no                 |
| `<repo>/Compass.toml`, `rigor.yaml`, `adr.yaml`, `theme.toml` | project config                         | yes                |
| `<repo>/compass/skills/`                                      | repo Skill_Sources                     | yes                |
| `<repo>/LOG.md`, `COMPASS.md`                                 | Semantic Commit Log, generated summary | developer's choice |
| `<config dir>/compass/`                                       | user-global config, `skills/`          | no                 |
| `<data dir>/compass/global.db`, `global.lock`                 | Global_Store, Global_Writer_Lock       | no                 |
| `<data dir>/compass/secrets.enc`                              | encrypted credential fallback          | no                 |

`<config dir>` and `<data dir>` are the platform directories (for example `~/.config` and `~/.local/share` on Linux, `~/Library/Application Support` on macOS, `%APPDATA%` on Windows), overridable in config.

### Repo_Store schema (core tables)

```sql
CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);   -- version, embedder_model_id

CREATE TABLE files (
  id INTEGER PRIMARY KEY, path TEXT NOT NULL UNIQUE,
  tier TEXT NOT NULL CHECK (tier IN ('full','content','opaque')),
  lang TEXT, size INTEGER, mtime_ns INTEGER,
  file_hash BLOB,                         -- NULL for opaque
  always_hash INTEGER NOT NULL DEFAULT 0,
  embedded_hash BLOB                      -- file_hash at last embedding
);

CREATE TABLE symbols (
  id INTEGER PRIMARY KEY, file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  name TEXT NOT NULL, kind TEXT NOT NULL, signature TEXT,
  start_byte INTEGER, end_byte INTEGER, start_line INTEGER, end_line INTEGER,
  body_hash BLOB NOT NULL
);
CREATE INDEX symbols_name ON symbols(name);

CREATE TABLE relationships (from_symbol INTEGER, to_symbol INTEGER, kind TEXT, PRIMARY KEY (from_symbol, to_symbol, kind));
CREATE TABLE imports (file_id INTEGER, target TEXT, PRIMARY KEY (file_id, target));
CREATE TABLE history (file_id INTEGER, commit_id TEXT, at INTEGER, churn REAL, PRIMARY KEY (file_id, commit_id));

CREATE TABLE served_lines (
  file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  session_id TEXT NOT NULL,
  entries BLOB NOT NULL,                  -- packed (line_no u32, hash [u8;32])
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (file_id, session_id)
);

CREATE TABLE sessions (id TEXT PRIMARY KEY, objective TEXT, started_at INTEGER, last_at INTEGER, outcome TEXT, handoff_path TEXT, stream_path TEXT);
CREATE TABLE snapshots (id INTEGER PRIMARY KEY, session_id TEXT, at INTEGER, savepoint TEXT, sandbox_ref TEXT, journal_ref TEXT);
CREATE TABLE health (commit_id TEXT, file_id INTEGER, complexity REAL, at INTEGER);
CREATE TABLE adr (id TEXT PRIMARY KEY, kind TEXT, body TEXT, source_hash BLOB);

-- compiled skills and memory (Requirements 30, 54, 55)
CREATE TABLE compiled_skill (id TEXT, scope TEXT CHECK (scope IN ('global','repo')), source_hash BLOB, trigger_summary TEXT, required_tools TEXT, guardrail_checks TEXT, steps TEXT, on_unavailable TEXT CHECK (on_unavailable IN ('withhold','escalate')), always_on INTEGER, priority INTEGER, retired INTEGER, updated_at INTEGER, PRIMARY KEY (id, scope));
CREATE TABLE skill_edge (from_id TEXT, to_id TEXT, kind TEXT CHECK (kind IN ('requires_rule','related')), PRIMARY KEY (from_id, to_id, kind));
CREATE TABLE skill_symbol (skill_id TEXT, scope TEXT, symbol_id INTEGER REFERENCES symbols(id) ON DELETE CASCADE, PRIMARY KEY (skill_id, scope, symbol_id));
CREATE TABLE skill_stats (skill_id TEXT, scope TEXT, attempts INTEGER, successes INTEGER, success_rate REAL, updated_at INTEGER, PRIMARY KEY (skill_id, scope));
CREATE TABLE memory_triple (id INTEGER PRIMARY KEY, subject TEXT, predicate TEXT, object TEXT, confidence REAL CHECK (confidence BETWEEN 0.0 AND 1.0), symbol_id INTEGER REFERENCES symbols(id) ON DELETE SET NULL, anchor_state TEXT CHECK (anchor_state IN ('anchored','unanchored','stale')), privacy_local INTEGER, updated_at INTEGER);

-- search
CREATE VIRTUAL TABLE skill_fts USING fts5(trigger_summary, content='compiled_skill');
CREATE VIRTUAL TABLE triple_fts USING fts5(subject, predicate, object, content='memory_triple');
CREATE VIRTUAL TABLE vectors USING vec0(embedding float[N]);   -- plus a side table mapping rowid to (kind, item_id, model_id)
```

The Global_Store uses the same `schema_meta`, `compiled_skill`, `skill_edge`, and `skill_fts` tables and nothing repo-derived.

### Config shapes (illustrative)

```toml
# Compass.toml
[reasoning]
adapter = "anthropic"
model = "frontier-model-id"
api_key = "keychain:compass-anthropic"

[reflex]
adapter = "local"            # default when unset

[embedder]
adapter = "local"

[budget]
session_tokens = 2_000_000
safety_margin = 0.2

[skills]
repo_dir = "compass/skills"
```

```yaml
# rigor.yaml
privacy:
  local: ["secrets/**", "internal/billing/**"]
requires_approval: [git_push, publish, delete_file]
verification:
  - { name: clippy, run: "cargo clippy -- -D warnings", mode: blocking }
  - { name: tests, run: "cargo test", mode: blocking, scope: commit }
constraints:
  - { id: no-unsafe-in-network, path: "src/network/**", forbid: unsafe }
```

### Key event types

```rust
pub enum SpinalEvent {
    ModelCall { call: CallId, tier: Tier, request_hash: Hash, estimate: Tokens },
    ModelUsage { call: CallId, input: Tokens, output: Tokens, cost: Cost },
    ToolCall { call: CallId, tool: ToolId, args_hash: Hash, class: ToolClass },
    Observation { call: CallId, ok: bool, served: Vec<(FileId, u32)> },
    Gate { gate: GateId, decision: Decision, reason: String },
    Reflex { op: ReflexOp, outcome: ReflexOutcome, latency_us: u32 },
    Pruned { turn: TurnId, chunks: Vec<ChunkId> },
    Misprune { turn: TurnId, chunk_or_skill: String },
    Recall { turn: TurnId, skills: Vec<SkillId>, flags: RecallFlags, latency: RecallLatency },
    Egress { dest: String, bytes: u64, redactions: u32 },
    Reset { reason: ResetReason },
    Summary { outcome: Outcome, files: Vec<PathBuf>, tokens: Totals },
}
```

## Error Handling

Principles:

- **Typed errors at every boundary.** Each crate exposes an error enum. The loop turns tool errors into observations so the Agent can recover; it turns gate denials into typed denials with the gate's name.
- **Fail closed on safety, open on convenience.** Gates that protect files, secrets, or Sinks deny when they cannot decide. Accelerators (prefetch, triage, routing, recall triage) fall back to doing more work, never less checking.
- **Announce every degraded mode once.** Missing keychain, missing container engine, missing language server, missing embedder, missing reflex model.
- **No partial writes.** Every write is a transaction; Change_Sets also restore files from a journal.

| Condition                               | Behavior                                             | Requirements   |
| :-------------------------------------- | :--------------------------------------------------- | :------------- |
| Provider response malformed             | Typed error, no tool calls passed on                 | 2.6            |
| Provider failure or timeout             | Typed error naming provider                          | 2.7            |
| Reflex unavailable                      | Caller fallback (see each component), event recorded | 3.8            |
| Repo_Lock held                          | Read-only attach or decline, holder named            | 4.6            |
| Stale lock                              | Reclaim after liveness check                         | 4.7            |
| Migration failure                       | Roll back, stay on previous version                  | 4.9            |
| Newer schema                            | Refuse write-open, report versions                   | 4.10           |
| Bad regex                               | Typed error with pattern                             | 8.4            |
| Unknown or ambiguous prefix             | Reject edit                                          | 9.4, 9.5, 10.2 |
| Stale context                           | Reject, notify Context_Firewall                      | 11.2, 11.3     |
| Change_Set failure                      | Roll back and restore files                          | 12.2           |
| Create on existing path                 | Reject                                               | 12.4           |
| Invalid config                          | Report file, field, reason; load nothing             | 14.6           |
| Literal secret in config                | Refuse to load, name field                           | 17.4           |
| No OS credential store                  | Encrypted file store, announced                      | 18.2           |
| Embedder unavailable                    | Keyword-only recall, flagged                         | 30.15          |
| Skill source invalid                    | Reject that source, keep row                         | 30.4 to 30.7   |
| One sync scope fails                    | Other scope applies, non-zero exit                   | 30.12          |
| No container engine                     | Refuse execution, read and edit continue             | 31.9           |
| Sandbox timeout                         | Terminate, typed timeout                             | 32.3           |
| Verification tool missing               | Skip with HITL prompt                                | 33.6           |
| Ctrl+C                                  | Dispose sandboxes, checkpoint WAL, snapshot          | 34.1           |
| Undo beyond window                      | Report unavailable                                   | 36.6           |
| Undo over human edits                   | HITL prompt                                          | 36.5           |
| Low-trust authorizer for Sink           | Deny                                                 | 38.2           |
| `privacy: local` content on cloud path  | Refuse request                                       | 39.4           |
| No language server                      | Skip with HITL prompt, remember choice               | 46.5, 46.6     |
| Commit log failure                      | Record, do not block                                 | 47.3           |
| Missing capability                      | Deny                                                 | 48.3           |
| Schema-invalid agent output             | Return errors for correction                         | 49.2           |
| Guardrail fail                          | Withhold, name check                                 | 54.10          |
| Guardrail not evaluable                 | Skill policy, default withhold for Sinks             | 54.11          |
| Memory write with reflex unavailable    | Reject                                               | 54.17          |
| Consolidation failure                   | Store unchanged                                      | 55.7           |
| Budget would be exceeded                | Stop calls in scope, report                          | 56.4           |
| Headless Sink without pre-authorization | Deny, audit, non-zero exit                           | 60.2, 60.5     |

## Testing Strategy

- **Property tests** (`proptest`, at least 256 cases each, shrinking on) cover every correctness property below. Each property has exactly one test, tagged with its number. Fakes stand in for models: a scripted `ReasoningProvider`, a configurable `ReflexProvider` (fixed, random, failing, slow), and a deterministic `Embedder`.
- **Generators** live in a shared test-support crate: random source trees in several languages with ignore rules, edit and change-set sequences with injected external modifications and failure points, layered configs, provenance graphs, event logs, and secret-bearing text.
- **Example and edge tests** cover wiring, commands, UI snapshots, and single fault conditions listed as EXAMPLE or EDGE_CASE in the prework.
- **Integration tests** run against real SQLite files, real git repositories, real language servers where installed, and a real Docker daemon where available. Docker- and network-dependent tests are skipped with a visible marker when their dependency is missing.
- **Smoke tests** check the build: platform targets, dependency tree (no DuckDB without `consolidate`, no `llama-cpp` without its feature, no TrueNorth), statically linked grammars, and that the core runs in a clean container with nothing else installed.
- **Benchmark gates** run per milestone on a reference machine with the fixture corpus, eval sets, and Task_Suite, and write results that replace the targets in the overview's headline-figures table.
- **CI matrix**: unit and property tests on macOS, Linux, and Windows; integration tiers where dependencies exist; benchmarks on the reference machine.

## Correctness Properties

_A property is a characteristic that should hold across all valid executions of a system. It is a formal statement of what the system should do, linking requirements to machine-checkable guarantees._

### Property 1: Every tool call is dispatched and every error becomes an observation

_For any_ scripted sequence of model responses containing tool calls, some of which fail, the loop dispatches each call in order, returns each result or typed error to the model as an observation, and ends only when the model completes the turn or a gate stops it.

**Validates: Requirements 1.1, 1.4**

### Property 2: The Spinal_Stream is complete and append-only

_For any_ turn, the stream contains one event per model call, tool call, observation, and gate decision in execution order, and appending never changes earlier bytes.

**Validates: Requirements 1.5**

### Property 3: Provider normalization round trip

_For any_ internal message and tool-call list, converting to an adapter's vendor schema and back yields the original.

**Validates: Requirements 2.1**

### Property 4: Malformed responses yield no tool calls

_For any_ truncated or corrupted provider response, the adapter returns a typed error and emits no tool call.

**Validates: Requirements 2.6**

### Property 5: Reflex outputs are well formed

_For any_ request, a `choose` result is one of the given options, a `check` confidence is in [0, 1], a `score` is within its bounds, and every request and result round-trips through its generated schema; any out-of-contract result is treated as unavailable.

**Validates: Requirements 3.1, 3.2**

### Property 6: Reflex outputs never change a deterministic gate

_For any_ deterministic gate input and any reflex outputs, the gate's decision is identical to its decision with no reflex provider, and no halt, block, or rejection happens on a reflex output alone.

**Validates: Requirements 3.6, 23.4, 43.5**

### Property 7: The writer applies requests in submission order

_For any_ interleaving of concurrent submitters, the Writer_Task applies requests in the global queue order, preserving each submitter's order.

**Validates: Requirements 4.2**

### Property 8: Migrations are atomic

_For any_ store at version V and any failure point during migration, the store remains at version V with unchanged data.

**Validates: Requirements 4.9**

### Property 9: Tier classification is total, exclusive, and respects ignore rules

_For any_ generated tree with ignore rules, every non-ignored file is in exactly one tier, content-indexed files have a file hash and no structural rows, opaque files have a path only, and no ignored file is recorded.

**Validates: Requirements 5.2, 5.3, 5.4, 5.5**

### Property 10: Symbol rows match the source

_For any_ generated source file in a bundled language, every definition the grammar yields has a symbol row whose span matches the source and whose body hash equals the BLAKE3 hash of that span.

**Validates: Requirements 5.1**

### Property 11: Graph traversal equals the reference model

_For any_ generated relationship graph and depth N, the recursive-CTE traversal returns the same set as a breadth-first search to depth N.

**Validates: Requirements 5.9**

### Property 12: Folding round trip

_For any_ fully indexed file, the folded view contains every signature, import, and type line and no body line, and replacing each placeholder with that symbol's body reconstructs the original file.

**Validates: Requirements 6.1, 6.2**

### Property 13: Every returned line carries a recorded hash

_For any_ tool output containing file lines, every line carries a Display_Prefix of the BLAKE3 hash of its text, and the ledger records that full hash for the file.

**Validates: Requirements 6.3, 8.2, 9.2**

### Property 14: Grounding never invents or denies indexed symbols

_For any_ index and query, an indexed name returns its location, and a name not in the index returns not-in-index with every suggestion drawn from existing symbols.

**Validates: Requirements 7.1, 7.2**

### Property 15: Grep equals a reference scan

_For any_ generated tree and pattern, grep returns exactly the matching lines of non-ignored, non-opaque files that a naive regex scan returns.

**Validates: Requirements 8.1, 8.3**

### Property 16: File-level hashes track content

_For any_ sequence of Compass edits and external modifications followed by validation, every indexed file's stored hash equals the BLAKE3 hash of its content on disk.

**Validates: Requirements 9.1**

### Property 17: Prefix resolution is exact and served-only

_For any_ served set, a prefix resolves only to a hash served for that file, a prefix matching several served hashes is rejected as ambiguous, and two lines sharing a prefix but not a full hash are never treated as equal.

**Validates: Requirements 9.4, 9.5, 9.8**

### Property 18: External changes invalidate served hashes

_For any_ external modification of a file, validation drops every served hash for that file.

**Validates: Requirements 9.6**

### Property 19: Edits match the line model and return usable hashes

_For any_ file and valid replace, remove, or insert packet, the resulting file equals applying the same operation to its list of lines, and every returned hash equals the hash of a new line and is accepted as a target by a follow-up edit.

**Validates: Requirements 10.1, 10.3**

### Property 20: Unserved lines and whole-file rewrites are rejected

_For any_ packet naming an unserved line, or replacing every line of an existing file, the edit is rejected and the file is unchanged.

**Validates: Requirements 10.2, 10.4**

### Property 21: Stale context is always rejected

_For any_ edit and any external change to a target or anchor line after it was served, the edit is rejected and the file equals the externally changed content.

**Validates: Requirements 11.1, 11.2**

### Property 22: Change sets are all or nothing

_For any_ change set and any injected failure point, either every file and index row reflects the whole set or every file and index row equals its prior state.

**Validates: Requirements 12.1, 12.2**

### Property 23: The index equals a fresh index of the tree

_For any_ starting tree, sequence of committed change sets, and offline modifications, the index after commit and after startup or resume validation equals the index produced by building from scratch on the current tree.

**Validates: Requirements 12.3, 13.1, 15.5, 37.4**

### Property 24: Create and delete keep the index one to one

_For any_ existing path, a create is rejected; for any validated delete, the file's rows, ledger entries, and vectors are gone after commit.

**Validates: Requirements 12.4, 12.5**

### Property 25: Moves preserve identity

_For any_ rename, symbol rows, body hashes, and served hashes are unchanged apart from the path, and the History table records the rename.

**Validates: Requirements 12.6**

### Property 26: Queries reflect disk

_For any_ external change made before a query, the query result for that file reflects the current disk content.

**Validates: Requirements 7.4, 13.4**

### Property 27: Typed config and validated output round trip

_For any_ valid config or structured agent output, serializing and parsing yields the original and it validates against its generated schema; for any invalid file or output, loading returns an error naming the file and field and applies nothing.

**Validates: Requirements 14.2, 14.5, 14.6, 49.1**

### Property 28: Hardened YAML parsing is bounded

_For any_ untrusted YAML with alias expansion, deep nesting, or duplicate keys beyond the limits, parsing fails within the resource budget.

**Validates: Requirements 14.4**

### Property 29: Interrupted builds converge

_For any_ interruption point during the initial build, the partial index contains only complete per-file units, and resuming produces the same index as an uninterrupted build.

**Validates: Requirements 15.6, 15.7**

### Property 30: Config precedence per key

_For any_ set of layers, every resolved key equals the value from the highest layer that sets it, keys not set above keep lower values, and the reported source is that layer.

**Validates: Requirements 16.1, 16.2, 16.3**

### Property 31: Secrets never appear in config or on disk in plaintext

_For any_ config with a literal secret-shaped value in a credential field, loading is refused naming the field; for any stored secret, no file Compass writes contains the secret bytes.

**Validates: Requirements 17.3, 17.4, 18.4**

### Property 32: UI state is a pure fold of events

_For any_ event sequence, the UI state equals folding the reducer over the events from the initial state.

**Validates: Requirements 19.3**

### Property 33: Reported usage wins, estimates are flagged

_For any_ response, the ledger records reported usage when present, and otherwise a Reference_Tokenizer estimate marked as an estimate.

**Validates: Requirements 20.1, 20.2**

### Property 34: Speculation is bounded and invisible on a miss

_For any_ stream of predictions, the staged set is exactly the confident, low-cost, read-only predictions, never a Sink, in-flight speculations never exceed the cap, and on a miss the observable state equals the state with no speculation.

**Validates: Requirements 21.2, 21.3, 21.4, 21.5**

### Property 35: Pruning is reversible

_For any_ tool output and reflex scores, kept chunks plus pruned chunks equal the original, uncertain chunks are always kept, the stub names every pruned chunk, `show_pruned` returns them exactly, and with no reflex provider nothing is pruned.

**Validates: Requirements 22.2, 22.3, 22.4, 22.6**

### Property 36: The circuit breaker halts only on confirmation

_For any_ alignment series and confirmation answers, the breaker asks for confirmation exactly when the window trend is non-increasing and halts exactly when the reasoning model confirms.

**Validates: Requirements 23.2, 23.3, 23.4**

### Property 37: Injected skills are the class set plus core

_For any_ intent class and skill map, the loaded set equals the core tools plus that class's skills, and the core tools are always present.

**Validates: Requirements 26.2, 26.3**

### Property 38: Fusion equals the reference RRF

_For any_ engine result lists and K, fused output equals a reference Reciprocal Rank Fusion, has at most K items, no duplicates, and non-increasing score; with no router, it is the fusion of every engine's results.

**Validates: Requirements 28.3, 28.4**

### Property 39: Embeddings are lazy and never mixed

_For any_ sequence of file changes and embedder model changes, the embedder is called only for files whose hash changed since their last embedding, and no query compares vectors from different model ids.

**Validates: Requirements 27.4, 27.5, 29.2**

### Property 40: Skill compilation round trips and is idempotent

_For any_ valid TOML, YAML, or Markdown-with-front-matter source, the compiled row equals the normalized source, a Markdown body becomes one directive step, and a second sync with unchanged sources produces identical rows and no changes.

**Validates: Requirements 30.1, 30.6, 30.9**

### Property 41: Invalid or misplaced sources never change the store

_For any_ store and any source that fails validation, names an unknown id, binds a non-deterministic check, is global with linked symbols, declares a scope other than its directory's, or lives under `.compass/`, the store is unchanged for that source.

**Validates: Requirements 30.2, 30.3, 30.4, 30.5, 30.7**

### Property 42: Removed sources retire

_For any_ removed subset of sources, exactly the matching rows are retired and none are deleted.

**Validates: Requirements 30.10**

### Property 43: Sync is atomic per scope and converges

_For any_ sources across both scopes and any failure in one scope, the failed scope's store is unchanged, the other equals a solo sync of that scope, and a re-run with no failure equals a sync that never failed.

**Validates: Requirements 30.11, 30.12**

### Property 44: The global store holds only authored content

_For any_ sequence of session operations, memory writes, and consolidation runs, `global.db` is byte-identical before and after, and no repo-derived row appears in it or in another repo's store.

**Validates: Requirements 30.13, 54.18**

### Property 45: Verification outcomes follow the command mode

_For any_ set of command results with modes and scopes, a blocking failure holds the change and returns the log to the Agent, an advisory failure is reported only, and commit-scoped commands run only before commit.

**Validates: Requirements 33.3, 33.4, 33.5**

### Property 46: Resets reseed context and keep durable state

_For any_ conversation history, the context after a reset equals the system prompt plus the Handoff_File plus validated facts, and the Repo_Store, Spinal_Stream, and Semantic Commit Log are unchanged by the reset.

**Validates: Requirements 35.2, 35.7**

### Property 47: Drift resets need confirmation

_For any_ drift scores and confirmation answers, a reset that would discard significant work happens only after the reasoning model confirms.

**Validates: Requirements 35.4**

### Property 48: Undo is bounded, exact, and never clobbers human edits

_For any_ snapshot sequence, the retained count never exceeds the window; applying a change set then undoing it restores the prior files and index; and if a restore-set file changed externally, no file is overwritten without approval.

**Validates: Requirements 36.2, 36.4, 36.5, 59.1**

### Property 49: Low-trust content never authorizes a Sink

_For any_ provenance graph, derived content carries the lowest trust of its inputs, sanitized output keeps its tag, web content is low trust, and a Sink is authorized only when no low-trust item is in its authorizing provenance.

**Validates: Requirements 38.1, 38.2, 38.4, 40.3**

### Property 50: Nothing leaves unredacted

_For any_ outbound payload on any egress path (reasoning, cloud reflex, cloud embedder, self-hosted endpoint, cloud sandbox, web), the bytes sent contain no match for the generated secret, PII, or internal IP patterns, including under latency pressure.

**Validates: Requirements 3.4, 17.6, 27.2, 31.8, 39.2, 39.3, 40.5**

### Property 51: Local-only files stay local

_For any_ mix of files with and without `privacy: local`, no cloud-bound payload contains content from a tagged file.

**Validates: Requirements 39.4**

### Property 52: The egress audit is complete

_For any_ run, the audit contains exactly one entry per outbound request and one per approval decision, with destination, size, and redaction count.

**Validates: Requirements 39.5, 40.6, 50.4, 60.3**

### Property 53: Fetched HTML is inert and bounded

_For any_ generated HTML, the text returned contains no script, style, or event-handler content and respects the size bound.

**Validates: Requirements 40.4**

### Property 54: Shadow routing follows the threshold

_For any_ complexity score and threshold, the task goes to the local tier below the threshold and the cloud tier at or above it, unless the Developer escalates.

**Validates: Requirements 41.5**

### Property 55: Complexity equals the reference computation

_For any_ generated function, the computed cyclomatic complexity equals a reference count of decision points plus one.

**Validates: Requirements 42.1**

### Property 56: Rule violations always reject and revert

_For any_ diff and rule set, the reported violations equal a reference matcher's, any deterministic or critical violation intercepts the change and leaves files and index unchanged, low rigor alignment blocks the commit, and a flagged change escalates.

**Validates: Requirements 42.2, 42.5, 43.2, 43.3, 43.4**

### Property 57: ADR loading round trips and manifest review is deterministic

_For any_ valid `adr.yaml`, the stored rows equal its decisions; for any manifest, the insecure-dependency flags equal a lookup against the advisory list.

**Validates: Requirements 44.1, 44.4**

### Property 58: New definitions are queryable after a write

_For any_ write that defines symbols, a subsequent `query_symbols` returns them.

**Validates: Requirements 45.1, 45.3**

### Property 59: Capabilities only shrink without approval

_For any_ event sequence without an approval, a token's capabilities never grow, drift below threshold removes capabilities, and any call needing a missing capability is denied, including calls from user skills.

**Validates: Requirements 48.2, 48.3, 48.4, 52.5**

### Property 60: Approval-required Sinks never run unapproved

_For any_ Sink marked `requires_approval`, including mutating forge actions and user-skill Sinks, no execution happens before an approval.

**Validates: Requirements 50.1, 51.5, 52.6**

### Property 61: The intent audit follows its threshold

_For any_ audit score and threshold, a score below the threshold keeps the task open unless the Developer overrides.

**Validates: Requirements 53.2**

### Property 62: Budgeted loading keeps a ranked prefix with repo precedence

_For any_ ranked entries with sizes and a cap, the kept entries are a prefix of the ranking within the cap, and when repo and global entries share an id only the repo entry is kept.

**Validates: Requirements 54.1, 54.2, 54.8**

### Property 63: Recall triage is advisory and visible

_For any_ fused candidates and reflex scores, dropped candidates had confident low scores, uncertain ones are kept, an unavailable provider yields the fused order flagged untriaged, and the stub names exactly the dropped skills.

**Validates: Requirements 54.3, 54.4, 54.5**

### Property 64: Expansion and registry composition

_For any_ skill edge graph and recall set, expansion adds exactly the one-hop `requires_rule` neighbors, and the registry equals the core tools plus the recalled skills' registered required tools.

**Validates: Requirements 54.6**

### Property 65: Recalled content leaves no trace in history

_For any_ history and injection, the history after the turn equals the history before plus the turn's own messages.

**Validates: Requirements 54.7**

### Property 66: Guardrails are deterministic and never widen authorization

_For any_ active skills, tool call, and check outcomes, any fail denies with the check's name, a not-evaluable check applies the skill policy or the default (withhold Sinks, allow read-only), no model is called, and a call denied by the Authority_Firewall or Capability_Manager stays denied.

**Validates: Requirements 54.9, 54.10, 54.11, 54.12**

### Property 67: Memory triples are exact about staleness

_For any_ symbol graph and anchored triples, round-tripping preserves fields, deleting a symbol or changing its body hash marks exactly its dependents stale in the same transaction, and default recall returns no stale triple.

**Validates: Requirements 54.13, 54.14, 54.15**

### Property 68: The memory write gate is idempotent and fails closed

_For any_ proposed triple, stored text contains no secret pattern, a duplicate leaves one row, a contradiction leaves the existing row unchanged, a low score is discarded, and with no reflex provider nothing is written.

**Validates: Requirements 54.16, 54.17**

### Property 69: Consolidation is exact, proposal-only, and atomic

_For any_ store and event log, per-repo success rates equal successes over attempts, exactly the triples below the floor are pruned, no skill row is inserted, proposals appear only under `.compass/proposals/`, and a failed run leaves the store unchanged.

**Validates: Requirements 55.3, 55.4, 55.5, 55.7**

### Property 70: Budgets are never exceeded by an allowed call

_For any_ sequence of calls with estimates and reported usage, no call is sent when its estimate plus margin exceeds the remaining budget, remaining budget equals the cap minus reported usage, and once the cap is reached no further call in scope is sent.

**Validates: Requirements 56.1, 56.2, 56.3, 56.4**

### Property 71: Cost rollups add up

_For any_ ledger, turn, task, and session totals equal the sums of their calls, each call has exactly one kind, local calls cost zero, and unpriced tiers report unknown cost.

**Validates: Requirements 57.1, 57.2, 57.3, 57.4**

### Property 72: The dedup cache never returns stale or side-effecting results

_For any_ call sequence and file changes, a cached result equals the result a fresh call would return, and no Sink or mutating call is ever served from cache.

**Validates: Requirements 58.1, 58.2**

### Property 73: Logs stay within caps

_For any_ write sequence, after Hygiene runs the logs and streams are within their size and age caps.

**Validates: Requirements 59.2**

### Property 74: Headless approvals and exit codes follow policy

_For any_ Sink and pre-authorization set, a headless run denies an approval-required Sink unless its class is pre-authorized, and the exit code is non-zero exactly when the run ended on an unmet gate, a denied required approval, or a budget cap.

**Validates: Requirements 60.2, 60.5**

## Requirement Coverage

Every requirement maps to a component above. Criteria not covered by a property are covered by example, edge, integration, or smoke tests as classified in the prework.

| Requirement         | Component                              | Milestone     |
| :------------------ | :------------------------------------- | :------------ |
| 1                   | Spinal loop and tools                  | M0            |
| 2                   | Reasoning provider                     | M0            |
| 3                   | Reflex provider                        | M1            |
| 4                   | Storage                                | M0            |
| 5, 15.5 to 15.7, 45 | Indexer and tiers                      | M0, M7        |
| 6, 7                | Folder and Grounding_Service           | M0            |
| 8                   | Grep engine                            | M0            |
| 9                   | Content-Hash Ledger                    | M0            |
| 10 to 12            | Edit engine and change sets            | M0            |
| 13                  | Index validator                        | M0, M4        |
| 14 to 18            | Configuration, onboarding, credentials | M0, M2, M5    |
| 19, 24, 60          | TUI and headless frontends             | M0, M1, M8    |
| 20, 56, 57          | Token counting and accounting          | M0, M8        |
| 21 to 26            | Reflex features                        | M1            |
| 27 to 29            | Search                                 | M2            |
| 30, 54              | Compiled skills, recall, and memory    | M2, M7        |
| 31 to 34            | Sandbox and verification, Preflight    | M3            |
| 35 to 37            | Context firewall, snapshots, sessions  | M4            |
| 38 to 40, 48, 50    | Security                               | M5, M7        |
| 41                  | Local models and shadow routing        | M6            |
| 42 to 47, 49, 53    | Rigor, greenfield, and enforcement     | M7            |
| 51                  | Version control                        | M7            |
| 52                  | User skills                            | M7            |
| 55                  | Consolidation                          | after the MLP |
| 58, 59              | Operations                             | M8            |
| 61                  | Benchmark harness and testing strategy | all           |
| 62                  | Workspace layout and smoke tests       | all           |
