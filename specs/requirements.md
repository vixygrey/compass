<!-- markdownlint-disable MD013 -->

# Requirements Document

## Introduction

This spec covers the whole of Compass as described in [VISION.md](../VISION.md), [compass-overview.md](compass-overview.md), and [glossary.md](glossary.md). It replaces the earlier spec that covered only compiled skills and graph-backed memory (#78), whose requirements are folded in here as Requirements 30, 54, and 55.

Compass is a Rust agent harness that sits between an AI coding agent's reasoning model and a developer's code. It has three layers: Reflex (fast local triage and guardrails), Reasoning (a swappable model fed pruned context), and Rigor (a deterministic Rust core for indexing, editing, and execution). The spinal loop drives all three.

Capability numbers such as #7 or #44 refer to section 3 of the overview. Every requirement is tagged with the milestone that delivers it. Milestones 0 to 3 form the Minimum Lovable Product (MLP). Milestones 4 to 8 are committed and follow the MLP in dependency order.

All behavior here is intended behavior. Nothing is implemented yet. Latency and size figures are design targets, recorded by benchmark gates, not acceptance thresholds, unless a criterion states otherwise.

**Coverage map**

| Area                                   | Requirements | Milestones        |
| :------------------------------------- | :----------- | :---------------- |
| Orchestration and providers            | 1 to 3       | M0, M1            |
| Storage and concurrency                | 4            | M0                |
| Structural index and grounding         | 5 to 8       | M0                |
| Hashline editing                       | 9 to 12      | M0                |
| Index consistency                      | 13           | M0, M4            |
| Configuration, onboarding, credentials | 14 to 18     | M0, M5            |
| Interface                              | 19           | M0, M8            |
| Token counting                         | 20           | M0                |
| Reflex features                        | 21 to 26     | M1                |
| Search                                 | 27 to 29     | M2                |
| Compiled skills, slice A               | 30           | M2                |
| Execution safety                       | 31 to 34     | M3                |
| Context firewall, snapshots, sessions  | 35 to 37     | M4                |
| Zero-trust and privacy                 | 38 to 40     | M5                |
| Local models                           | 41           | M6                |
| Rigor, greenfield, enforcement         | 42 to 53     | M7                |
| Compiled skills, slices B and C        | 54, 55       | M7, after the MLP |
| Quality of life                        | 56 to 60     | M8                |
| Testing, benchmarks, packaging         | 61, 62       | all               |

## Glossary

- **Compass**: the agent harness this spec describes, shipped as one Rust binary.
- **Developer**: the person running Compass on a repository.
- **Agent**: the reasoning model acting through Compass's tools.
- **Spinal_Loop**: the orchestration core that takes an objective, calls the Reasoning_Provider, dispatches tool calls through the Tool interface, feeds observations back, and repeats until the turn completes or a gate stops it.
- **Tool**: the single interface through which every built-in function, skill, and user skill is dispatched.
- **Spinal_Stream**: the local JSONL event stream the Spinal_Loop writes for each session.
- **Reasoning_Provider**: the trait through which the Spinal_Loop reaches a reasoning model; each adapter normalizes one vendor's schema to one internal representation.
- **Reference_Adapter**: the frontier-tier Anthropic adapter that Milestone 0 is built and tested against.
- **Reflex_Provider**: the trait exposing `choose`, `check`, and `score`; local small model by default, cloud provider opt-in.
- **Reflex_Output**: any result of `choose`, `check`, or `score`; always advisory.
- **Writer_Task**: the single task that owns all SQLite writes for one repository.
- **Read_Pool**: the pool of read-only SQLite connections.
- **Repo_Lock**: the cross-process advisory lock in `.compass/` that grants the writer role for one repository.
- **Repo_Store**: the per-repository SQLite file `.compass/state.db` holding the Structural_Store, Content_Hash_Ledger, vectors, and repo memory.
- **Global_Store**: the user-level SQLite file `global.db` in the platform data directory holding authored global skills and core rules.
- **Global_Writer_Lock**: the user-level advisory lock that a process must hold to write the Global_Store.
- **Structural_Store**: the Symbols, Relationships, Imports, and History tables in the Repo_Store.
- **Indexer**: the component that walks the tree, parses files with Tree-Sitter, and writes Structural_Store rows.
- **Index_Tier**: the classification of a file as fully indexed, content-indexed, or tracked-but-opaque.
- **Symbol_Body_Hash**: a per-symbol hash of the symbol's body, stored in the Symbols table.
- **Folder**: the component that produces AST-folded views.
- **Grounding_Service**: the component behind `query_symbols`.
- **Grep_Engine**: the live pattern search built on the ripgrep crates.
- **Content_Hash_Ledger**: the store of a file-level hash for every indexed file and the Served_Line_Hashes for lines returned to the Agent.
- **Served_Line_Hash**: the full BLAKE3 hash of a line that a Tool returned to the Agent.
- **Display_Prefix**: the short prefix of a Served_Line_Hash shown to the Agent.
- **Edit_Packet**: a YAML request naming target lines by Display_Prefix and giving new content, for a replace, removal, or insertion.
- **Change_Set**: a group of Edit_Packets and file operations applied all or nothing.
- **Edit_Engine**: the component that validates and applies Change_Sets.
- **Index_Validator**: the component that keeps the Structural_Store consistent with files on disk.
- **Config_Loader**: the component that resolves layered configuration.
- **Onboarding**: the `compass init` sequence.
- **Credential_Store**: the OS keychain, or the announced encrypted-file fallback.
- **TUI**: the terminal interface built on `ratatui` and `crossterm`.
- **Reference_Tokenizer**: the pinned `cl100k_base` tokenizer from `tiktoken-rs`, used for every estimate and benchmark.
- **Token_Ledger**: the per-call record of tokens and cost.
- **Prefetcher**: the speculative tool pre-fetch component.
- **Memory_Triage**: the reflex relevance filter for incoming context.
- **Prune_Stub**: the one-line note left in context in place of pruned content.
- **Circuit_Breaker**: the semantic circuit breaker.
- **Sparklines**: the TUI panel of reflex confidence signals.
- **Triage_Service**: the reflex System 1 triage before reasoning.
- **Skill_Injector**: the component that loads only the skills a request needs into the Tool registry.
- **Embedder**: the trait that turns text into vectors.
- **Vector_Store**: the trait over vector storage; `sqlite-vec` by default.
- **Search_Engine**: the trait over a search backend such as grep, FTS5, vector, or BM25.
- **Search_Router**: the reflex router that picks Search_Engines.
- **Fusion**: Reciprocal Rank Fusion over Search_Engine results.
- **Memory_Store**: the Global_Store and Repo_Store as attached for one session.
- **Skill_Source**: a human-authored TOML, YAML, or Markdown file defining a skill.
- **Skill_Compiler**: the component behind `compass skill sync`.
- **Compiled_Skill**: the typed row produced from a Skill_Source.
- **Recall_Engine**: the component that retrieves Compiled_Skills and Memory_Triples for a turn.
- **Check_Registry**: the compiled-in list of guardrail check ids and kinds.
- **Sandbox_Provider**: the trait over sandbox backends.
- **Sandbox_Manager**: the component that provisions, governs, and disposes sandboxes.
- **Verification_Gate**: the compile gate and the project verification commands declared in `rigor.yaml`.
- **Preflight**: the startup environment checks.
- **Context_Firewall**: the reasoning-rot prevention subsystem.
- **Handoff_File**: the structured `state_handoff.md`.
- **Snapshot_Trio**: the paired SQLite state, sandbox delta, and file versions restored together.
- **Snapshot_Manager**: the component that takes and restores Snapshot_Trios.
- **Session_Manager**: the component behind `compass sessions` and `compass resume`.
- **Authority_Firewall**: the source-to-sink trust model.
- **Sink**: a sensitive action such as sandbox execution, `git push`, file deletion, or publishing.
- **Redaction_Filter**: the egress secret and PII filter.
- **Egress_Audit**: the record behind `compass privacy-report`.
- **Web_Access**: the built-in web search and fetch tools.
- **Local_Inference**: the generation-inference trait and its backends.
- **Shadow_Router**: the cost and complexity router between local and cloud models.
- **Rigor_Engine**: the component that evaluates Rigor Constraints, complexity, and dependency drift.
- **Immune_System**: the detect, validate, reject pipeline for proposed changes.
- **ADR_Index**: the Architecture Decision Records loaded as structured rows and vectors.
- **LSP_Gate**: the diagnostics gate built on the LSP host.
- **Commit_Logger**: the component that writes the Semantic Commit Log.
- **Capability_Manager**: the component that issues and downgrades capability tokens.
- **HITL_Gate**: the Human-in-the-Loop approval gate.
- **VCS_Integration**: the git, GitHub, and GitLab component.
- **Skill_Loader**: the component that loads user skills and hot-reloads them.
- **Intent_Auditor**: the Pre-Commit Intent Audit.
- **Consolidator**: the optional offline component behind `compass consolidate`.
- **Budget_Guard**: the hard token and cost cap.
- **Dedup_Cache**: the short-TTL result cache.
- **Flight_Recorder**: the component behind `compass trace`.
- **Hygiene**: the Metadata Hygiene retention and cleanup policy.
- **Headless_Frontend**: the non-interactive frontend.
- **Benchmark_Harness**: the `criterion` harness, fixture corpus, labeled evaluation sets, and task suite.
- **Task_Suite**: the harness-on vs harness-off set of representative coding tasks with automatic pass/fail checks.

## Requirements

### Requirement 1: Spinal loop and tool dispatch (M0)

**User Story:** As a Developer, I want one orchestration loop that drives every model call and tool, so that every gate and feature plugs into the same place.

#### Acceptance Criteria

1. WHEN the Developer submits an objective, THE Spinal_Loop SHALL call the Reasoning_Provider, dispatch each returned tool call through the Tool interface, and return each observation to the Reasoning_Provider until the turn completes or a gate stops it.
2. THE Spinal_Loop SHALL dispatch built-in tools, injected skills, and user skills through the same Tool interface.
3. THE Spinal_Loop SHALL own turn state and session state.
4. WHEN a Tool returns an error, THE Spinal_Loop SHALL return the error to the Reasoning_Provider as a typed observation and continue the turn.
5. THE Spinal_Loop SHALL append every model call, tool call, observation, and gate decision to the Spinal_Stream.
6. WHEN a trivial round-trip Tool is registered, THE Spinal_Loop SHALL dispatch it and feed its observation back through a full turn independently of any other capability.
7. THE Spinal_Loop SHALL expose registration points that later subsystems use to reset context, cap spend, choose the model, and record the stream, without changing the loop itself.

### Requirement 2: Reasoning provider and adapters (M0)

**User Story:** As a Developer, I want to choose the reasoning model without changing Compass, so that the model stays a role and not a vendor.

#### Acceptance Criteria

1. THE Reasoning_Provider SHALL present one internal message and tool-call representation to the Spinal_Loop regardless of which adapter is active.
2. THE Reasoning_Provider SHALL stream tokens over HTTP server-sent events using `reqwest` on the Tokio runtime.
3. THE Compass binary SHALL ship the Reference_Adapter in Milestone 0.
4. WHERE an OpenAI, Gemini, Ollama, or other adapter is added, THE Reasoning_Provider SHALL accept it as another trait implementation without changes to the Spinal_Loop.
5. WHERE a tier sets `base_url`, THE Reasoning_Provider SHALL send requests to that endpoint through the selected adapter.
6. IF a provider response cannot be parsed into the internal representation, THEN THE Reasoning_Provider SHALL return a typed error and SHALL NOT pass partial tool calls to the Spinal_Loop.
7. IF a provider request fails or times out, THEN THE Reasoning_Provider SHALL return a typed error naming the provider and the failure.

### Requirement 3: Reflex provider contract (M1)

**User Story:** As a Developer, I want fast local triage with an optional cloud accelerator, so that routine decisions stay on my machine.

#### Acceptance Criteria

1. THE Reflex_Provider SHALL expose `choose` returning one label from given options, `check` returning pass or fail with a confidence, and `score` returning a bounded number.
2. THE Reflex_Provider SHALL validate its inputs and outputs against schemas generated from Rust types.
3. THE Compass binary SHALL use a local small model run in-process through Candle as the default Reflex_Provider.
4. WHERE a cloud Reflex_Provider is configured, THE Reflex_Provider SHALL pass all outgoing text through the Redaction_Filter before it leaves the machine.
5. WHILE the default local Reflex_Provider is active, THE Reflex_Provider SHALL make no network requests.
6. THE Spinal_Loop SHALL treat every Reflex_Output as advisory and SHALL NOT let a Reflex_Output bypass a deterministic gate.
7. WHERE a decision is a semantic judgment such as goal alignment or intent satisfaction, THE Spinal_Loop SHALL escalate a reflex first pass to the Reasoning_Provider before acting on it.
8. IF the Reflex_Provider is unavailable or exceeds its time budget, THEN each caller SHALL use its documented fallback and record the fallback in the Spinal_Stream.

### Requirement 4: Storage and concurrency (M0)

**User Story:** As a Developer, I want the index and edits stored safely while many parts of Compass write at once, so that the store never corrupts or deadlocks.

#### Acceptance Criteria

1. THE Compass binary SHALL keep all per-repository state in one SQLite file in WAL mode, accessed with `rusqlite`.
2. THE Writer_Task SHALL perform every write to the Repo_Store, applying queued write requests in order.
3. THE Read_Pool SHALL serve all reads through read-only connections that run concurrently with the Writer_Task.
4. THE Compass binary SHALL run blocking SQLite calls off the async runtime.
5. WHEN a Compass process starts against a repository, THE Compass binary SHALL take the Repo_Lock before taking the writer role.
6. IF the Repo_Lock is held by a live process, THEN THE Compass binary SHALL attach read-only or decline the writer role and name the holding process.
7. IF the process recorded in the Repo_Lock is no longer running, THEN THE Compass binary SHALL treat the lock as stale and reclaim it.
8. THE Compass binary SHALL apply versioned schema migrations through the Writer_Task, each in one transaction.
9. IF a migration fails, THEN THE Compass binary SHALL roll back the migration and leave the store at its previous version.
10. IF a store has a schema version newer than the running binary supports, THEN THE Compass binary SHALL refuse to open it for writing and report both versions.

### Requirement 5: Repository mapping and index tiers (M0)

**User Story:** As a Developer, I want Compass to map my repository into a queryable structure, so that the Agent works from what the code actually contains.

#### Acceptance Criteria

1. WHEN the Indexer indexes a file in a language with a bundled or runtime-loaded grammar, THE Indexer SHALL write its Symbols, Relationships, and Imports rows and a Symbol_Body_Hash for each symbol.
2. THE Indexer SHALL classify every non-ignored file as fully indexed, content-indexed, or tracked-but-opaque.
3. WHEN a text file has no applicable grammar, THE Indexer SHALL record it as content-indexed with a file-level hash and no structural rows.
4. WHEN a file is binary, generated, or above the configured size cap, THE Indexer SHALL record it as tracked-but-opaque by path only.
5. THE Indexer SHALL respect `.gitignore` using the `ignore` crate.
6. THE Indexer SHALL record recent git changes and break-prone hotspots in the History table.
7. THE Compass binary SHALL statically link the curated core grammar set.
8. WHERE the Developer configures a runtime grammar library, THE Indexer SHALL load it and SHALL warn that the language steps outside the single-binary guarantee.
9. THE Indexer SHALL compute N-hop dependency and call-graph traversal with SQLite recursive CTEs over the Relationships table.

### Requirement 6: AST folding (M0)

**User Story:** As a Developer, I want the Agent to see signatures instead of full files, so that it surveys more code per context window.

#### Acceptance Criteria

1. WHEN the Agent requests a folded view of a fully indexed file, THE Folder SHALL return signatures, imports, and types with implementation bodies replaced by placeholders.
2. WHEN the Agent requests a symbol body, THE Folder SHALL return that body only.
3. THE Folder SHALL include a Served_Line_Hash Display_Prefix with every returned line.
4. WHEN a file is content-indexed, THE Folder SHALL return the requested line range instead of a folded view.
5. WHERE the configured fold mode is folded-with-eager-unfold, THE Folder SHALL unfold a symbol's body as soon as the Agent references that symbol.

### Requirement 7: Source-of-truth symbol grounding (M0)

**User Story:** As a Developer, I want invented symbol names caught, so that the Agent stops referencing code that does not exist.

#### Acceptance Criteria

1. WHEN the Agent calls `query_symbols` with a name that exists in the fully indexed tier, THE Grounding_Service SHALL return the symbol's location and signature.
2. WHEN the Agent calls `query_symbols` with a name that does not exist in the fully indexed tier, THE Grounding_Service SHALL report that it is not in the structural index and SHALL suggest the closest existing names.
3. WHERE a content-indexed file could contain the requested name, THE Grounding_Service SHALL point the Agent to grep instead of asserting that the symbol does not exist.
4. THE Grounding_Service SHALL verify each file in a result against disk before returning it, as defined in Requirement 13.

### Requirement 8: Grep pattern search (M0)

**User Story:** As a Developer, I want fast literal and regex search, so that the Agent finds exact identifiers without reading files.

#### Acceptance Criteria

1. WHEN the Agent runs a grep query, THE Grep_Engine SHALL search live with `grep-searcher` and `grep-regex`, respecting `.gitignore`.
2. THE Grep_Engine SHALL return each matching line with its Served_Line_Hash Display_Prefix.
3. THE Grep_Engine SHALL search fully indexed and content-indexed files and SHALL skip tracked-but-opaque files.
4. IF a regex fails to compile, THEN THE Grep_Engine SHALL return a typed error naming the pattern.

### Requirement 9: Served-line Content-Hash Ledger (M0)

**User Story:** As a Developer, I want edits checked against what the Agent actually saw, so that targeted reads and edits stay safe without hashing my whole repository.

#### Acceptance Criteria

1. THE Content_Hash_Ledger SHALL store a full BLAKE3 file-level hash for every fully indexed and content-indexed file.
2. WHEN any Tool returns file lines to the Agent, THE Content_Hash_Ledger SHALL record the full BLAKE3 hash of each returned line as a Served_Line_Hash.
3. THE Content_Hash_Ledger SHALL store Served_Line_Hashes packed per file.
4. THE Content_Hash_Ledger SHALL resolve a Display_Prefix only among the Served_Line_Hashes recorded for that file.
5. IF a Display_Prefix matches more than one Served_Line_Hash in the file, THEN THE Content_Hash_Ledger SHALL reject the reference as ambiguous.
6. WHEN a file's file-level hash changes outside Compass, THE Content_Hash_Ledger SHALL drop that file's Served_Line_Hashes.
7. WHEN no live session references a file's Served_Line_Hashes, THE Hygiene component SHALL evict them.
8. THE Content_Hash_Ledger SHALL decide line identity only by full hash, never by Display_Prefix alone.

### Requirement 10: Targeted edit packets and minimal patching (M0)

**User Story:** As a Developer, I want the Agent to change only the lines it means to change, so that it never rewrites whole files.

#### Acceptance Criteria

1. THE Edit_Engine SHALL accept Edit_Packets that replace target lines, remove target lines, or insert lines before or after an anchor line.
2. IF an Edit_Packet names a line that has no Served_Line_Hash, THEN THE Edit_Engine SHALL reject the packet.
3. WHEN an Edit_Packet is applied, THE Edit_Engine SHALL return the Served_Line_Hashes of the new lines and record them in the Content_Hash_Ledger.
4. IF an Edit_Packet would rewrite an entire existing file, THEN THE Edit_Engine SHALL reject it and require targeted edits.
5. THE Edit_Engine SHALL apply line changes with the `similar` crate.

### Requirement 11: Stale-context validation (M0)

**User Story:** As a Developer, I want edits rejected when a file changed since the Agent read it, so that my own changes are never overwritten.

#### Acceptance Criteria

1. WHEN the Edit_Engine applies an Edit_Packet, THE Edit_Engine SHALL first re-hash each target line, and the anchor line for an insertion, on disk.
2. IF a re-hashed line does not equal its Served_Line_Hash, THEN THE Edit_Engine SHALL reject the edit without writing and return a typed stale-context error.
3. WHEN a stale-context error occurs, THE Edit_Engine SHALL notify the Context_Firewall.
4. THE Edit_Engine SHALL use detect-and-reject optimistic concurrency and SHALL NOT take file locks for edits.

### Requirement 12: Change sets and file operations (M0)

**User Story:** As a Developer, I want multi-file changes applied all or nothing, so that a failed refactor never leaves my tree half-changed.

#### Acceptance Criteria

1. THE Edit_Engine SHALL apply every edit and file operation in a Change_Set through the Writer_Task under one enclosing SQLite transaction.
2. IF any edit or operation in a Change_Set fails validation or writing, THEN THE Edit_Engine SHALL roll back the transaction and restore every file it already wrote in that Change_Set.
3. WHEN a Change_Set commits, THE Edit_Engine SHALL update the affected Structural_Store rows, Symbol_Body_Hashes, and Content_Hash_Ledger entries in the same transaction.
4. WHEN a Change_Set creates a file, THE Edit_Engine SHALL reject the creation if the path already exists.
5. WHEN a Change_Set deletes a file, THE Edit_Engine SHALL validate the file against its file-level hash, treat the deletion as a Sink, and remove its rows, ledger entries, and vectors in the same transaction.
6. WHEN a Change_Set moves a file, THE Edit_Engine SHALL record one rename operation, update paths on the existing rows without re-hashing unchanged content, and record the rename in the History table.

### Requirement 13: Index consistency with external changes (M0, M4)

**User Story:** As a Developer, I want the index to match my files even after branch switches or edits made outside Compass, so that grounding never answers from stale data.

#### Acceptance Criteria

1. WHEN Compass starts or resumes, THE Index_Validator SHALL compare each indexed file's size and modification time with stored values, hash only files that differ, and re-parse only files whose hash changed.
2. WHEN `.git/HEAD` or a ref it points at changes, THE Index_Validator SHALL re-validate the files git reports as changed between the old and new commits.
3. IF the git change set is unavailable, THEN THE Index_Validator SHALL fall back to the size and modification time scan.
4. WHEN a query is about to return a file's structural rows, folded view, symbol body, or lines, THE Index_Validator SHALL check that file's size and modification time and re-index it inline if they changed.
5. WHILE a bulk re-validation is running, THE Index_Validator SHALL make a query that touches a pending file wait for that file's re-index.
6. WHERE a path is configured as having unreliable timestamps, THE Index_Validator SHALL compare file-level hashes instead of size and modification time.
7. WHEN the Developer edits a file during a session, THE Index_Validator SHALL detect the change with the `notify` crate, re-index the file through the Writer_Task, and notify the Context_Firewall (M4).

### Requirement 14: Structured config formats and schema generation (M0, M2)

**User Story:** As a Developer, I want configuration and state in typed formats, so that Compass parses them safely and fast.

#### Acceptance Criteria

1. THE Config_Loader SHALL read rules from YAML (`rigor.yaml`, `adr.yaml`), tool capabilities from TOML (`Compass.toml`), and internal state and history from JSON and JSONL.
2. THE Config_Loader SHALL deserialize every format into typed Rust structs with `serde`.
3. THE Config_Loader SHALL parse developer-authored YAML with `serde_yaml_ng`.
4. WHERE YAML comes from an imported theme, shared config, or a user skill, THE Config_Loader SHALL parse it with `serde-yaml-bw` and its resource limits.
5. THE Compass binary SHALL generate JSON schemas from Rust types with `schemars` and validate input against them (M2).
6. IF a config file fails to parse or validate, THEN THE Config_Loader SHALL report the file, the field, and the reason, and SHALL NOT start with a partially applied config.
7. THE Compass binary SHALL use Markdown only for the generated `COMPASS.md`, the Handoff_File, the Semantic Commit Log, and Markdown Skill_Sources with YAML front matter.

### Requirement 15: First-run onboarding and initial index build (M0)

**User Story:** As a Developer, I want `compass init` to set up a repository in one bounded step, so that I know what works before the Agent starts.

#### Acceptance Criteria

1. WHEN the Developer runs `compass init` or runs Compass in a repository with no `.compass/` directory, THE Onboarding SHALL run Preflight first and report which capabilities are present and which are degraded.
2. WHEN Onboarding runs, THE Onboarding SHALL create `.compass/` and add it to `.gitignore`.
3. WHEN Onboarding runs, THE Onboarding SHALL write a minimal, commented project config containing only overrides.
4. WHEN Onboarding runs and the Global_Store does not exist, THE Onboarding SHALL create it with the current schema while holding the Global_Writer_Lock.
5. WHEN Onboarding runs, THE Indexer SHALL build the initial index and record a file-level hash for every indexed file through the Writer_Task.
6. THE Indexer SHALL commit each file's rows and hashes as one unit, so that an interrupted build leaves a valid partial index.
7. WHEN Onboarding is re-run after an interruption, THE Indexer SHALL continue from the files not yet committed.
8. WHILE the initial build runs, THE TUI SHALL show files parsed, symbols found, and elapsed time, and THE Headless_Frontend SHALL emit the same progress as structured events.

### Requirement 16: Layered configuration (M0)

**User Story:** As a Developer, I want one predictable order for where a setting comes from, so that I can tell which value applies.

#### Acceptance Criteria

1. THE Config_Loader SHALL resolve every setting in the order built-in defaults, then user-global config in the platform config directory, then project config, then environment variables.
2. THE Config_Loader SHALL apply precedence per key, so that a higher layer overrides only the keys it sets.
3. WHEN the Developer asks where a setting came from, THE Config_Loader SHALL report the layer and file that supplied it.

### Requirement 17: Provider, model, and credential configuration (M0)

**User Story:** As a Developer, I want to pick models by tier in config and keep keys out of files, so that switching models is a config edit and no secret is committed.

#### Acceptance Criteria

1. THE Config_Loader SHALL read `[reasoning]`, `[reflex]`, and `[embedder]` blocks, each naming an adapter, a model id, optional generation settings, and an optional `base_url`.
2. WHERE a tier is not configured, THE Config_Loader SHALL select that tier's local default.
3. THE Config_Loader SHALL accept credentials only as references to an environment variable or a Credential_Store entry name.
4. IF a config file contains a literal secret value for a credential field, THEN THE Config_Loader SHALL refuse to load it and name the field.
5. WHEN the Developer runs `compass auth`, THE Credential_Store SHALL store the secret in the OS keychain.
6. WHERE a tier points at a self-hosted `base_url`, THE Spinal_Loop SHALL apply the Redaction_Filter and Egress_Audit to that tier.

### Requirement 18: Key storage per platform (M0, M5)

**User Story:** As a Developer, I want API keys in my OS keychain with an honest fallback, so that keys are never plaintext on disk.

#### Acceptance Criteria

1. THE Credential_Store SHALL use the macOS Keychain, the Windows Credential Manager, or a Secret Service provider on Linux through the `keyring` crate.
2. IF no OS credential store is reachable, THEN THE Credential_Store SHALL use an encrypted file store and announce the lower-assurance mode once per session.
3. WHERE a credential reference names an environment variable, THE Credential_Store SHALL read the secret from that variable.
4. THE Credential_Store SHALL NOT write a secret in plaintext to disk.
5. THE Compass binary SHALL rely on host disk encryption for `.compass/` at rest and SHALL document that application-level encryption of the Repo_Store is not provided (M5).

### Requirement 19: Themeable TUI (M0, M8)

**User Story:** As a Developer, I want a live dashboard instead of scrolling logs, so that I can follow and steer the Agent.

#### Acceptance Criteria

1. THE TUI SHALL render with `ratatui` over a `crossterm` backend.
2. THE TUI SHALL receive input events, render ticks, and domain events over one Tokio channel and redraw at a capped frame rate.
3. THE TUI SHALL own all display state, and domain components SHALL change it only by sending events.
4. WHILE a slow provider call is running, THE TUI SHALL keep responding to input.
5. THE TUI SHALL load colors from `theme.toml` or a `[theme]` block in `Compass.toml`.
6. WHERE `NO_COLOR` is set, THE TUI SHALL render without color.
7. THE TUI SHALL detect truecolor, 256-color, and monochrome terminals and render within the detected capability.
8. THE TUI SHALL ship a built-in theme set and import custom theme files (M8).

### Requirement 20: Token counting (M0)

**User Story:** As a Developer, I want exact spend and consistent estimates, so that caps, reports, and benchmarks can be trusted.

#### Acceptance Criteria

1. WHEN a provider response reports token usage, THE Token_Ledger SHALL record that usage as the authoritative figure for the call.
2. IF a response reports no usage, THEN THE Token_Ledger SHALL record a Reference_Tokenizer estimate and flag it as an estimate.
3. THE Compass binary SHALL compute every pre-call estimate and every benchmark token count with the Reference_Tokenizer at a pinned version.
4. THE Compass binary SHALL label every estimated figure as an estimate in the TUI, `compass cost`, and headless output.
5. THE Compass binary SHALL NOT call a remote token-counting endpoint to produce an estimate.

### Requirement 21: Speculative tool pre-fetching (M1)

**User Story:** As a Developer, I want likely tool results staged while the model is still thinking, so that tool calls return sooner.

#### Acceptance Criteria

1. WHILE the Reasoning_Provider streams a response, THE Prefetcher SHALL read the first 50 to 100 tokens and predict the likely tool call with `ReflexProvider::choose`.
2. WHEN a prediction's confidence exceeds the configured threshold and its pre-warm is classified as low-cost, THE Prefetcher SHALL stage the pre-warm.
3. THE Prefetcher SHALL limit in-flight speculations to the configured maximum.
4. WHEN the actual tool call differs from the prediction, THE Prefetcher SHALL discard the staged work without side effects.
5. THE Prefetcher SHALL NOT pre-warm a Sink.
6. THE Prefetcher SHALL record each prediction's hit or miss in the Spinal_Stream.

### Requirement 22: Memory triage with visible pruning (M1)

**User Story:** As a Developer, I want boilerplate stripped from context without silently losing facts, so that the Agent stays focused and can recover anything pruned.

#### Acceptance Criteria

1. WHEN a Tool returns output above the configured size, THE Memory_Triage SHALL score each chunk with `ReflexProvider::score` before it enters context.
2. WHERE a chunk's relevance score is uncertain, THE Memory_Triage SHALL keep the chunk.
3. WHEN the Memory_Triage prunes a chunk, THE Memory_Triage SHALL move it to a per-turn side store and place a Prune_Stub naming it in context.
4. THE Spinal_Loop SHALL expose a `show_pruned` Tool that returns pruned chunks in full.
5. WHEN the Agent retrieves pruned content, THE Spinal_Loop SHALL record a misprune event in the Spinal_Stream.
6. IF the Reflex_Provider is unavailable, THEN THE Memory_Triage SHALL pass all chunks through unpruned.
7. WHEN the context is reset by the Context_Firewall, THE Memory_Triage SHALL discard the side store.

### Requirement 23: Semantic circuit breaker (M1)

**User Story:** As a Developer, I want runaway loops stopped early without false alarms, so that I do not pay for an agent going in circles.

#### Acceptance Criteria

1. WHEN every configured interval of 3 to 5 turns elapses, THE Circuit_Breaker SHALL score goal alignment with `ReflexProvider::score`.
2. WHEN the alignment trend is downward or flat across the configured window, THE Circuit_Breaker SHALL ask the Reasoning_Provider to confirm the session is stuck.
3. WHEN the Reasoning_Provider confirms, THE Circuit_Breaker SHALL halt the turn and request a check-in from the Developer.
4. THE Circuit_Breaker SHALL NOT halt a turn on a Reflex_Output alone.

### Requirement 24: Intent sparklines (M1)

**User Story:** As a Developer, I want to see the reflex model's confidence signals live, so that I can step in early.

#### Acceptance Criteria

1. THE Sparklines SHALL display goal alignment, rigor, and hallucination-risk signals in the TUI as the Agent works.
2. WHEN a new reflex score is produced, THE Sparklines SHALL update within one render tick.
3. WHILE no Reflex_Provider is available, THE Sparklines SHALL show the signals as unavailable.

### Requirement 25: Reflex triage before reasoning (M1)

**User Story:** As a Developer, I want cheap intent routing and a safety gate before the model thinks, so that obvious work is routed fast and dangerous requests are stopped.

#### Acceptance Criteria

1. WHEN the Developer submits an objective, THE Triage_Service SHALL classify intent and predict relevant files with `ReflexProvider::choose`.
2. WHEN a search is needed, THE Triage_Service SHALL choose between symbol lookup and text search.
3. WHEN a command matches the high-risk gate, THE Triage_Service SHALL block it before it reaches the Reasoning_Provider and tell the Developer why.
4. IF the Reflex_Provider is unavailable, THEN THE Triage_Service SHALL pass the objective to the Reasoning_Provider without predictions.

### Requirement 26: Trait-based skill injection (M1)

**User Story:** As a Developer, I want only the tools a request needs exposed to the model, so that it has fewer ways to go wrong.

#### Acceptance Criteria

1. THE Skill_Injector SHALL register every skill's tools through the Tool interface.
2. WHEN the Triage_Service classifies a request, THE Skill_Injector SHALL load the skills relevant to that class and leave the others unloaded.
3. THE Skill_Injector SHALL always keep the core tools loaded.
4. WHERE Compiled_Skills exist, THE Skill_Injector SHALL use them as its source of skills (M2).
5. IF triage is unavailable, THEN THE Skill_Injector SHALL load the configured default skill set.

### Requirement 27: Vector search and embedding (M2)

**User Story:** As a Developer, I want concept search that stays on my machine, so that the Agent can find code by meaning.

#### Acceptance Criteria

1. THE Embedder SHALL default to a small open-weight code model run locally through Candle.
2. WHERE a cloud Embedder is configured, THE Embedder SHALL pass text through the Redaction_Filter before sending it.
3. THE Vector_Store SHALL default to `sqlite-vec` inside the Repo_Store.
4. WHEN a file's file-level hash changes, THE Indexer SHALL recompute that file's embeddings lazily.
5. THE Compass binary SHALL record the Embedder model id with stored vectors, and WHEN the model id changes THE Indexer SHALL re-embed instead of mixing vectors from different models.
6. THE Embedder trait SHALL be separate from the Local_Inference trait.

### Requirement 28: Search routing, fusion, and engine seams (M2)

**User Story:** As a Developer, I want grep and vector results merged and routed sensibly, so that searches are relevant whether or not the reflex model helps.

#### Acceptance Criteria

1. THE Compass binary SHALL reach every search backend through the Search_Engine trait and every vector backend through the Vector_Store trait.
2. WHEN the Search_Router is available, THE Search_Router SHALL route identifier lookups to grep and conceptual questions to vector search.
3. WHILE the Search_Router is absent or disabled, THE Compass binary SHALL run every available Search_Engine and merge their results with Fusion.
4. THE Fusion SHALL merge result lists with Reciprocal Rank Fusion and rank items found by several engines higher.
5. WHERE BM25 through Tantivy is enabled at scale-up, THE Compass binary SHALL add it as another Search_Engine without changes to the router or Fusion.
6. WHERE LanceDB is enabled at scale-up, THE Compass binary SHALL use it as another Vector_Store without changes to callers.

### Requirement 29: Lean search strategy (M2)

**User Story:** As a Developer, I want search that adds no services or background jobs, so that Compass stays one binary.

#### Acceptance Criteria

1. THE Grep_Engine SHALL search live without a persistent keyword index at single-repository scale.
2. THE Indexer SHALL compute embeddings only for files whose hash changed since their last embedding.
3. THE Compass binary SHALL keep the structural index and vectors in the Repo_Store.

### Requirement 30: Compiled skills and recall, slice A (M2)

**User Story:** As a Developer, I want skills compiled into typed rows and recalled per request, so that the Agent gets only the skills and tools a task needs.

#### Acceptance Criteria

1. WHEN the Developer runs `compass skill sync`, THE Skill_Compiler SHALL parse every Skill_Source in the repo skills directory (`compass/skills/` by default) and the user skills directory (in the platform config directory) and write one Compiled_Skill per valid source.
2. THE Skill_Compiler SHALL assign Repo scope to sources in the repo skills directory and Global scope to sources in the user skills directory, and SHALL reject a source whose declared scope differs.
3. THE Skill_Compiler SHALL NOT read Skill_Sources from `.compass/`.
4. IF a Skill_Source fails schema validation or names an unknown tool or check id, THEN THE Skill_Compiler SHALL reject that source, report the path and field, and leave the existing row unchanged.
5. IF a Skill_Source binds a check whose kind in the Check_Registry is not deterministic, THEN THE Skill_Compiler SHALL reject it.
6. WHERE a Skill_Source is Markdown, THE Skill_Compiler SHALL read typed fields from its YAML front matter, compile the body into one directive step, and reject the file if it has no front matter.
7. IF a Global-scope Skill_Source declares linked symbols, THEN THE Skill_Compiler SHALL reject it.
8. WHEN a Global-scope Skill_Source names a path inside the repository sync runs in, THE Skill_Compiler SHALL warn and name the path.
9. WHEN `compass skill sync` runs twice on unchanged sources, THE Skill_Compiler SHALL produce identical rows and report no changes.
10. WHEN a Skill_Source is removed, THE Skill_Compiler SHALL mark its row retired instead of deleting it.
11. THE Skill_Compiler SHALL apply Global-scope and Repo-scope changes as two separate transactions, Global-scope first, while holding the Global_Writer_Lock for the Global-scope transaction.
12. IF one scope's transaction fails or the Global_Writer_Lock is held, THEN THE Skill_Compiler SHALL leave that store unchanged, still apply the other scope, report the unapplied scope, and exit non-zero.
13. WHILE a session is running, THE Memory_Store SHALL attach the Global_Store read-only, and THE Spinal_Loop SHALL NOT write to it.
14. WHEN the Spinal_Loop prepares a model call, THE Recall_Engine SHALL embed the objective locally, query FTS5 and `sqlite-vec` through the Search_Engine and Vector_Store traits, fuse the results, and return the top K candidates.
15. IF the Embedder is unavailable, THEN THE Recall_Engine SHALL return keyword-only results and flag them.
16. THE Recall_Engine SHALL record embedding, store query, and total recall latency as separate figures.
17. THE Check_Registry SHALL list every built-in check id with its declared kind without requiring any check implementation.

### Requirement 31: Ephemeral sandboxed execution (M3)

**User Story:** As a Developer, I want generated code to run off my host in a disposable sandbox, so that a bad command cannot damage my machine.

#### Acceptance Criteria

1. WHEN a Tool runs code or a shell command, THE Sandbox_Manager SHALL run it inside a sandbox created through the Sandbox_Provider.
2. THE Sandbox_Manager SHALL attach the workspace through a copy-on-write overlay.
3. WHEN an execution ends, THE Sandbox_Manager SHALL destroy, revert, or freeze the sandbox according to the call's policy.
4. THE Compass binary SHALL ship a versioned base-image definition and build or pull the image once, on first use.
5. WHEN the Compass version changes the base-image definition, THE Sandbox_Manager SHALL rebuild the image.
6. THE Compass binary SHALL use Docker through `bollard` as the default Sandbox_Provider.
7. WHERE the Developer selects microsandbox or a user-owned E2B or Modal account, THE Sandbox_Manager SHALL use that backend through the same Sandbox_Provider trait.
8. WHERE a cloud sandbox backend is selected, THE Sandbox_Manager SHALL apply the Redaction_Filter, Egress_Audit, and air-gap rules to everything it sends.
9. IF no container engine is available, THEN THE Sandbox_Manager SHALL refuse code execution with a message naming the missing engine, while all read and edit Tools keep working.

### Requirement 32: Resource governance and parallel sandboxes (M3)

**User Story:** As a Developer, I want sandboxes capped and isolated, so that runaway or hostile code cannot exhaust or escape them.

#### Acceptance Criteria

1. THE Sandbox_Manager SHALL enforce CPU, memory, wall-clock, and storage limits on every sandbox.
2. THE Sandbox_Manager SHALL block sandbox access to local subnets and cloud metadata endpoints.
3. WHEN a sandbox exceeds its wall-clock limit, THE Sandbox_Manager SHALL terminate it and return a typed timeout error.
4. THE Sandbox_Manager SHALL run independent executions in parallel sandboxes that share the base image through copy-on-write.
5. THE Sandbox_Manager SHALL stream each sandbox's output to the Spinal_Loop without blocking the event loop.

### Requirement 33: Compile-gated edit loop and project verification commands (M3)

**User Story:** As a Developer, I want every change compiled and checked by my project's own tools before I see it, so that broken changes come back to the Agent first.

#### Acceptance Criteria

1. WHEN a Change_Set commits, THE Verification_Gate SHALL run the project's compile check inside a sandbox.
2. THE Verification_Gate SHALL run each project verification command declared in `rigor.yaml` inside a sandbox.
3. WHEN a blocking command fails, THE Verification_Gate SHALL return the failure to the Agent with search results that locate the code named in the error log, before the change is surfaced to the Developer.
4. WHEN an advisory command fails, THE Verification_Gate SHALL report the failure without holding the change.
5. WHERE a command is scoped to commit time, THE Verification_Gate SHALL run it only before a commit.
6. IF a declared command's tool is not installed, THEN THE Verification_Gate SHALL skip it with a warning and raise a HITL_Gate prompt to accept the skip, install the tool, or name a binary.

### Requirement 34: Graceful interruption and pre-flight checks (M3)

**User Story:** As a Developer, I want Ctrl+C to leave everything consistent and missing tools reported up front, so that I never find a broken state or a mid-task failure.

#### Acceptance Criteria

1. WHEN the Developer presses Ctrl+C, THE Compass binary SHALL terminate running sandboxes, checkpoint the SQLite WAL, and save a partial-work snapshot before exiting.
2. WHEN Compass starts, THE Preflight SHALL detect the container engine and its backend, the C toolchain when runtime grammars are configured, language servers, the OS credential store, and the tools named by project verification commands.
3. THE Preflight SHALL report each missing or degraded item with its effect on available capabilities.
4. THE Preflight SHALL finish before the Agent's first turn.

### Requirement 35: Context firewall (M4)

**User Story:** As a Developer, I want the Agent's context reset between separable missions without losing project state, so that early mistakes do not poison later work.

#### Acceptance Criteria

1. WHEN a reset trigger fires, THE Context_Firewall SHALL have the Agent write a Handoff_File with the objective, completed actions, roadblocks, and next steps.
2. WHEN the Handoff_File is written, THE Context_Firewall SHALL destroy the conversational context and start a new context seeded only with the system prompt and the Handoff_File.
3. THE Context_Firewall SHALL fire resets on configured milestone events, such as a successful compile, a file write, or a module switch, and on a configured watchdog interval.
4. WHEN the reflex drift score exceeds its threshold and a reset would discard significant work, THE Context_Firewall SHALL ask the Reasoning_Provider to confirm the session is stuck before resetting.
5. WHEN a drift reset runs, THE Context_Firewall SHALL re-inject only validated facts from the Structural_Store and Vector_Store.
6. WHEN a stale-context error or an external edit is reported, THE Context_Firewall SHALL reset context before the next edit.
7. THE Context_Firewall SHALL preserve the Repo_Store, the Spinal_Stream, and the Semantic Commit Log across every reset.

### Requirement 36: Snapshots and Reflex-Undo (M4)

**User Story:** As a Developer, I want to undo the Agent's last change near-instantly, so that a bad step costs seconds, not a manual cleanup.

#### Acceptance Criteria

1. WHEN a safe state is reached, such as a successful build, THE Snapshot_Manager SHALL take a Snapshot_Trio using deltas against the base image.
2. THE Snapshot_Manager SHALL retain Snapshot_Trios in a bounded rolling window whose size is configurable.
3. WHERE full-state snapshotting is enabled, THE Snapshot_Manager SHALL capture full sandbox state.
4. WHEN the Developer runs `reflex_undo`, THE Snapshot_Manager SHALL revert the most recent Change_Set to the nearest Snapshot_Trio boundary.
5. IF a file in the restore set changed outside Compass since the snapshot, THEN THE Snapshot_Manager SHALL raise a HITL_Gate prompt to keep the human change, apply the undo anyway, or abort.
6. IF the requested undo is older than the retained window, THEN THE Snapshot_Manager SHALL report that it is unavailable.

### Requirement 37: Session persistence and resume (M4)

**User Story:** As a Developer, I want to quit and later continue where I left off, so that long work survives a restart.

#### Acceptance Criteria

1. THE Session_Manager SHALL assign each run a session id and record its objective, latest Handoff_File, and a reference to its slice of the Spinal_Stream.
2. WHEN the Developer runs `compass sessions`, THE Session_Manager SHALL list recent sessions with id, objective, last activity, and outcome.
3. WHEN the Developer runs `compass resume`, THE Session_Manager SHALL resume the named session, or the most recent one when no id is given.
4. WHEN a session resumes, THE Index_Validator SHALL re-validate the repository before control returns to the Agent.
5. WHEN a session resumes, THE Session_Manager SHALL seed the new context from the stored Handoff_File and SHALL NOT restore serialized model context.
6. THE Session_Manager SHALL resume headless and interactive sessions with the same commands.

### Requirement 38: Authority-based context firewall and quarantine (M5)

**User Story:** As a Developer, I want untrusted content barred from triggering sensitive actions, so that prompt injection cannot run commands or push code.

#### Acceptance Criteria

1. THE Authority_Firewall SHALL tag every context item with a trust level: high for Developer input, medium for retrieved repository content, and low for web content.
2. IF a Sink is requested and its authorizing content is low trust, THEN THE Authority_Firewall SHALL deny the Sink regardless of the Reasoning_Provider's decision.
3. WHEN code is influenced by low-trust content, THE Sandbox_Manager SHALL run it only in a sandbox with no network and no host writes.
4. WHEN sandbox output re-enters context, THE Authority_Firewall SHALL sanitize it and keep its trust tag.

### Requirement 39: Local-first privacy, redaction, air-gap, and audit (M5)

**User Story:** As a Developer, I want my code to stay on my machine unless I opt in, and to see exactly what left it, so that I can use Compass on proprietary code.

#### Acceptance Criteria

1. THE Compass binary SHALL keep the Repo_Store and Global_Store on the local machine.
2. WHEN any text is about to leave the machine, THE Redaction_Filter SHALL scan it for API keys, secrets, PII, and internal IP addresses and redact matches before it is sent.
3. THE Redaction_Filter SHALL run before egress unconditionally, including when it delays a call.
4. WHERE a file is tagged `privacy: local` in `rigor.yaml`, THE Spinal_Loop SHALL route tasks touching it to a local model and SHALL NOT send its content to a cloud provider.
5. THE Egress_Audit SHALL record every outbound request with its destination, size, and redaction count.
6. WHEN the Developer runs `compass privacy-report`, THE Egress_Audit SHALL show what left the machine.
7. THE Compass binary SHALL send no telemetry by default.

### Requirement 40: Built-in web search and fetch (M5)

**User Story:** As a Developer, I want the Agent to look up current documentation safely, so that it can use web content without that content controlling it.

#### Acceptance Criteria

1. WHERE web access is enabled for the project, THE Web_Access SHALL provide search and fetch Tools.
2. THE Web_Access SHALL be disabled by default and when air-gap mode is active.
3. THE Authority_Firewall SHALL tag all search results and fetched pages as low trust.
4. THE Web_Access SHALL reduce fetched HTML to text, strip scripts and active content, and bound response size and time.
5. THE Web_Access SHALL send requests through the sandbox network path and the Redaction_Filter.
6. THE Egress_Audit SHALL record every web query and fetched URL.
7. THE Web_Access SHALL use the configured search backend, defaulting to a privacy-preserving engine, and SHALL attach no identity or project data to requests.

### Requirement 41: Local model strategy and shadow routing (M6)

**User Story:** As a Developer, I want tasks to run on local models when they can, so that I depend less on cloud models and keep sensitive work offline.

#### Acceptance Criteria

1. THE Local_Inference SHALL default to Candle running in-process.
2. WHERE the Developer selects `llama-cpp-rs` or an Ollama or LocalAI server, THE Local_Inference SHALL use it through the same trait.
3. THE Compass binary SHALL support a mid-size local coding model as a reasoning tier and a small local model as the reflex tier.
4. WHEN the Agent requests a fill-in-the-middle completion, THE Local_Inference SHALL complete code in place from the surrounding lines.
5. WHEN a task is submitted, THE Shadow_Router SHALL score its complexity and route it to a local or cloud model according to the configured threshold.
6. WHEN the Developer escalates a task, THE Shadow_Router SHALL send it to the cloud reasoning tier.
7. WHEN all configured tiers are local, THE Compass binary SHALL complete a task end to end without network access.

### Requirement 42: Rigor check and shadow validation (M7)

**User Story:** As a Developer, I want each change measured for complexity and dependency drift, so that technical debt is caught before it lands.

#### Acceptance Criteria

1. WHEN a change is proposed, THE Rigor_Engine SHALL compute its cyclomatic complexity impact and detect any new dependency that duplicates an existing one.
2. WHEN rigor alignment falls below the configured threshold, THE Rigor_Engine SHALL require a refactor before the change can be committed.
3. THE Rigor_Engine SHALL record code health metrics over time in the Repo_Store.
4. WHILE the Agent drafts a change, THE Rigor_Engine SHALL run reflex `check` validations for configured rules such as `uses_unsafe_rust`, `matches_naming_convention`, and `introduces_new_dependencies` in parallel.
5. WHEN a critical rule fails, THE Rigor_Engine SHALL intercept the write and return the violation to the Agent before the Developer sees the change.

### Requirement 43: Codebase Immune System (M7)

**User Story:** As a Developer, I want every proposed change detected, validated, and rejected on violation, so that the project's rules hold no matter which model is driving.

#### Acceptance Criteria

1. WHEN a change is proposed, THE Immune_System SHALL score it with the Reflex_Provider before it is written.
2. WHEN the detection score flags a change, THE Immune_System SHALL escalate it to deterministic rule validation and, for semantic concerns, to the Reasoning_Provider.
3. THE Immune_System SHALL validate every proposed diff against the project's Rigor Constraints.
4. IF a diff violates a Rigor Constraint, THEN THE Immune_System SHALL intercept the tool call, revert the change, and return a typed error to the Agent.
5. THE Immune_System SHALL NOT block a change on a Reflex_Output alone.
6. THE Immune_System SHALL run its deterministic and reflex stages concurrently and SHALL reject immediately on a deterministic violation.

### Requirement 44: ADR index and greenfield support (M7)

**User Story:** As a Developer starting a new project, I want my agreed decisions enforced, so that the Agent does not drift from the stack we chose.

#### Acceptance Criteria

1. WHEN `adr.yaml` changes, THE ADR_Index SHALL load its requirements, stack choices, and constraints as structured rows and vectors.
2. WHEN a proposal conflicts with a recorded decision, THE ADR_Index SHALL intercept it and name the decision it conflicts with.
3. WHEN the Developer asks for a stack decision, THE Rigor_Engine SHALL score the options against project values and write the chosen rule into the Rigor Rules.
4. WHEN initial scaffolding proposes a dependency manifest, THE Immune_System SHALL flag known-insecure dependencies deterministically and redundant ones as advisory.

### Requirement 45: Real-time index bootstrapping and semantic annotations (M7)

**User Story:** As a Developer, I want new code indexed as the Agent writes it, so that later files can look up what earlier files defined.

#### Acceptance Criteria

1. WHEN the Agent writes a file, THE Indexer SHALL index new definitions through the Writer_Task before the next tool call.
2. WHEN a file is created, THE Indexer SHALL have the Reasoning_Provider write a one- or two-sentence summary of its purpose and store it as a vector in the Vector_Store.
3. WHEN the Agent queries symbols after a write, THE Grounding_Service SHALL include definitions indexed from that write.

### Requirement 46: LSP diagnostics gate (M7)

**User Story:** As a Developer, I want language-server errors to send the Agent back before I see a change, so that any language gets real diagnostics.

#### Acceptance Criteria

1. THE LSP_Gate SHALL start each configured language server as a child process and speak JSON-RPC over its stdio using `lsp-types`.
2. WHEN a change is proposed, THE LSP_Gate SHALL sync the changed documents with `didOpen` and `didChange`.
3. THE LSP_Gate SHALL wait for diagnostics to settle for a configured quiescence window or timeout without blocking the Spinal_Loop.
4. WHEN settled diagnostics contain an error in a changed file, THE LSP_Gate SHALL return the errors to the Agent for correction.
5. IF no language server is available for a file's language, THEN THE LSP_Gate SHALL skip the gate with a warning and raise a HITL_Gate prompt to accept the skip, install a server, or name an installed one.
6. WHEN the Developer answers that prompt, THE Config_Loader SHALL remember the choice so the prompt does not repeat.

### Requirement 47: Semantic commit log (M7)

**User Story:** As a Developer, I want a record of why changes were made, so that rationale is queryable beyond git diffs.

#### Acceptance Criteria

1. WHEN the Context_Firewall resets, THE Commit_Logger SHALL have the Reasoning_Provider summarize intent versus outcome into `LOG.md`.
2. WHEN `LOG.md` is updated, THE Commit_Logger SHALL index the new entry in the Vector_Store.
3. IF summarization fails, THEN THE Commit_Logger SHALL record the failure and SHALL NOT block work.

### Requirement 48: Capability-based permissions (M7)

**User Story:** As a Developer, I want each session limited to the capabilities it needs, so that drift cannot escalate into broader access.

#### Acceptance Criteria

1. WHEN a sandbox session starts, THE Capability_Manager SHALL issue a JSON capability token listing its permissions.
2. WHEN goal alignment drifts below the configured threshold, THE Capability_Manager SHALL downgrade the token.
3. IF a Tool call requires a capability the token lacks, THEN THE Capability_Manager SHALL deny it with a typed error.
4. THE Capability_Manager SHALL NOT upgrade a token during a session without Developer approval through the HITL_Gate.

### Requirement 49: Schema-validated agent output (M7)

**User Story:** As a Developer, I want agent logs and structured outputs held to a contract, so that downstream tools can rely on them.

#### Acceptance Criteria

1. THE Spinal_Loop SHALL validate the Agent's structured outputs and logs against schemas generated from Rust types.
2. IF an output fails validation, THEN THE Spinal_Loop SHALL return the validation errors to the Agent and request a corrected output.

### Requirement 50: Human-in-the-loop triggers (M7)

**User Story:** As a Developer, I want sensitive actions to wait for my approval, so that nothing irreversible happens without me.

#### Acceptance Criteria

1. WHERE `rigor.yaml` marks a Sink with `requires_approval`, THE HITL_Gate SHALL hold the Sink until the Developer approves or denies it.
2. WHEN the HITL_Gate holds a Sink, THE TUI SHALL show the Sink, its arguments, and its trust provenance.
3. WHEN the Developer denies a Sink, THE HITL_Gate SHALL return a typed denial to the Agent.
4. THE HITL_Gate SHALL record every decision in the Egress_Audit.

### Requirement 51: Git, GitHub, and GitLab understanding (M7)

**User Story:** As a Developer, I want the Agent to understand my repository's history and my forge, so that it can act on real branches, PRs, and issues.

#### Acceptance Criteria

1. THE VCS_Integration SHALL read branches, staged and unstaged changes, blame, and history through `gitoxide`.
2. THE VCS_Integration SHALL perform commit and push through the installed `git` CLI until each operation meets the dependency watch-list bar for `gitoxide`.
3. WHEN the Agent drafts a commit message, THE VCS_Integration SHALL use the Semantic Commit Log for context.
4. THE VCS_Integration SHALL read pull and merge requests, issues, review comments, and CI status through `gh`, `glab`, or their APIs.
5. THE VCS_Integration SHALL treat `git push`, `gh pr create`, and `glab mr create` as Sinks that require HITL_Gate approval.
6. THE VCS_Integration SHALL read forge tokens from the Credential_Store and SHALL send forge requests through the Egress_Audit.

### Requirement 52: User skills with hot reload (M7)

**User Story:** As a Developer, I want to write my own skills with Compass and load them without restarting, so that I can extend the harness quickly.

#### Acceptance Criteria

1. WHEN the Developer runs the skill scaffold command, THE Skill_Loader SHALL generate a skill definition, tool schema, and stub implementation in the repo skills directory.
2. WHEN the Developer runs `compass reload`, THE Skill_Loader SHALL recompile skills through `compass skill sync` and make new or changed skills available without a session restart.
3. WHERE file-watch mode is enabled, THE Skill_Loader SHALL reload when a skill file changes.
4. THE Skill_Loader SHALL hot-reload declarative and scripted or WASM skills in process and SHALL reload compiled Rust skills through a rebuild.
5. THE Skill_Loader SHALL enforce each user skill's declared capabilities through the Capability_Manager, run its code in a sandbox, and pass its tool calls through the Authority_Firewall.
6. IF a user skill declares a capability the security model would gate, THEN THE Skill_Loader SHALL require the same approval a built-in Tool would.

### Requirement 53: Pre-commit intent audit (M7)

**User Story:** As a Developer, I want the final diff checked against what I asked for, so that a change that compiles but misses the point does not get committed.

#### Acceptance Criteria

1. WHEN a commit is proposed, THE Intent_Auditor SHALL have the Reasoning_Provider score whether the diff satisfies the original objective.
2. WHEN the score is below the configured threshold, THE Intent_Auditor SHALL keep the task open and return the gaps to the Agent.
3. WHEN the Developer overrides the audit, THE Intent_Auditor SHALL allow the commit and record the override.
4. THE Intent_Auditor SHALL run once per proposed commit, not on every turn.

### Requirement 54: Compiled skills and memory, slice B (M7)

**User Story:** As a Developer, I want skill guardrails, symbol-anchored memory, and a gated memory write path, so that the Agent remembers what is true about my code and skills add enforceable limits.

#### Acceptance Criteria

1. WHEN a session starts, THE Spinal_Loop SHALL load all always-on Compiled_Skills within a configured token budget, in priority order, and warn which were left out.
2. WHEN a Repo-scope and a Global-scope always-on Compiled_Skill share an id, THE Spinal_Loop SHALL use the Repo-scope one.
3. WHEN the Recall_Engine returns candidates, THE Recall_Engine SHALL score them with `ReflexProvider::score`, keep uncertain ones, and break ties with `ReflexProvider::choose`.
4. IF the Reflex_Provider is unavailable during recall, THEN THE Recall_Engine SHALL use the fused order and flag the set as untriaged.
5. WHEN Triage drops candidate Compiled_Skills, THE Spinal_Loop SHALL include a stub naming them and expose a Tool that loads one for the current turn, recording each load as a misprune event.
6. WHEN a Compiled_Skill is recalled, THE Recall_Engine SHALL add its rules one edge away and THE Spinal_Loop SHALL build the turn's Tool registry from the recalled skills' required tools plus the core tools.
7. WHEN a turn ends, THE Spinal_Loop SHALL remove recalled content from conversation history.
8. THE Spinal_Loop SHALL cap recalled content at a configured token limit, dropping the lowest-ranked entries first.
9. WHEN a Tool call is about to be dispatched, THE Spinal_Loop SHALL evaluate every guardrail check bound to the active Compiled_Skills deterministically, without calling any model.
10. IF a guardrail check fails, THEN THE Spinal_Loop SHALL withhold the call and return a typed error naming the check.
11. IF a guardrail check cannot be evaluated, THEN THE Spinal_Loop SHALL apply the skill's withhold or escalate policy, defaulting to withholding Sinks and allowing read-only calls.
12. THE Spinal_Loop SHALL NOT let a guardrail pass authorize a Sink that the Authority_Firewall or Capability_Manager denies.
13. THE Memory_Store SHALL store each Memory_Triple with subject, predicate, object, confidence between 0.0 and 1.0, a timestamp, and, where it names a symbol, an anchor to that symbol's row.
14. WHEN an anchored symbol is deleted or its Symbol_Body_Hash changes, THE Memory_Store SHALL mark dependent Memory_Triples stale in the same transaction.
15. THE Recall_Engine SHALL exclude stale Memory_Triples unless they are requested explicitly.
16. WHEN a turn proposes a Memory_Triple, THE Memory_Store SHALL redact it, evaluate it with `ReflexProvider::check` and `ReflexProvider::score`, merge exact duplicates, hold contradictions for escalation, and discard low-scoring proposals.
17. IF the Reflex_Provider is unavailable when a Memory_Triple is proposed, THEN THE Memory_Store SHALL reject the proposal.
18. THE Memory_Store SHALL NOT copy or promote Memory_Triples, skill statistics, or other repo-derived data into the Global_Store or any store another repository reads.

### Requirement 55: Offline consolidation, slice C (after the MLP)

**User Story:** As a Developer, I want an optional offline pass that learns from past sessions in a repository, so that skills improve without slowing live work.

#### Acceptance Criteria

1. WHERE the `consolidate` Cargo feature is enabled, THE Consolidator SHALL be available as `compass consolidate`.
2. WHERE the `consolidate` feature is not enabled, THE Compass binary SHALL contain no Consolidator code and no DuckDB dependency.
3. WHEN the Developer runs `compass consolidate`, THE Consolidator SHALL read the Spinal_Stream and the Repo_Store read-only and update per-repo skill statistics, including for Global-scope skills.
4. WHEN the Developer runs `compass consolidate`, THE Consolidator SHALL prune Memory_Triples whose confidence has decayed below the configured floor.
5. WHEN a tool sequence recurs with verified success, THE Consolidator SHALL write a proposed Skill_Source to the repository's `.compass/proposals/` and SHALL NOT write to any skills directory or store row directly.
6. THE Consolidator SHALL apply all store changes through the Writer_Task as one transaction, SHALL NOT write to the Global_Store, and SHALL NOT run while another process holds the Repo_Lock.
7. IF a consolidation run fails, THEN THE Consolidator SHALL leave the Repo_Store as it was before the run.
8. THE Spinal_Loop SHALL NOT depend on the Consolidator having run.

### Requirement 56: Budget guardrails (M8)

**User Story:** As a Developer, I want hard caps on tokens and cost, so that a session cannot spend more than I allow.

#### Acceptance Criteria

1. THE Budget_Guard SHALL enforce configured per-session and per-task token and cost caps.
2. WHEN a model call is about to be sent, THE Budget_Guard SHALL allow it only if the Reference_Tokenizer estimate plus the configured safety margin fits within the remaining budget.
3. WHEN a call completes, THE Budget_Guard SHALL settle the budget with the provider-reported usage.
4. WHEN a cap is reached, THE Budget_Guard SHALL stop further model calls in that scope and report the cap to the Developer.
5. WHEN the reflex model predicts that a step is expensive, THE Budget_Guard SHALL pause and ask the Developer to confirm.

### Requirement 57: Cost and token accounting (M8)

**User Story:** As a Developer, I want to see what a session spends as it runs, so that I can judge whether the harness is paying for itself.

#### Acceptance Criteria

1. THE Token_Ledger SHALL roll up input and output tokens and cost per turn, per task, and per session.
2. THE Token_Ledger SHALL attribute each call to its type: reasoning turn, reflex escalation, compile retry, commit-time gate, or recall injection.
3. THE Token_Ledger SHALL report local-model calls with token counts and zero cost.
4. IF a tier has no configured price, THEN THE Token_Ledger SHALL report its cost as unknown.
5. THE TUI SHALL show the live rollup, and WHEN the Developer runs `compass cost`, THE Compass binary SHALL print the rollup for the last or a named session.
6. THE Token_Ledger SHALL report tokens added by recalled content and tokens saved by Tool registry pruning as separate figures.

### Requirement 58: Dedup cache and flight recorder (M8)

**User Story:** As a Developer, I want repeated tool calls answered from cache and every session traceable, so that work is faster and debuggable.

#### Acceptance Criteria

1. WHEN a read-only Tool call repeats with identical arguments within the configured TTL and its inputs are unchanged, THE Dedup_Cache SHALL return the cached result.
2. THE Dedup_Cache SHALL NOT cache Sinks or calls with side effects.
3. WHEN the Developer runs `compass trace`, THE Flight_Recorder SHALL print the Spinal_Stream of the last or a named session.
4. THE TUI SHALL show the same stream as a scrollable panel.
5. WHEN `compass trace` shows a turn, THE Flight_Recorder SHALL include recall sets, triage outcomes, prune stubs, guardrail results, and misprune events for that turn.

### Requirement 59: Metadata hygiene (M8)

**User Story:** As a Developer, I want `.compass/` to clean up after itself, so that it does not grow without bound.

#### Acceptance Criteria

1. THE Hygiene SHALL prune Snapshot_Trios outside the retained window.
2. THE Hygiene SHALL cap logs and the Spinal_Stream by size and age.
3. WHEN Compass starts and after each session, THE Hygiene SHALL garbage-collect orphaned sandbox deltas and image layers.
4. THE Hygiene SHALL prune retired Repo-scope Compiled_Skills, their edges, and orphaned skill statistics after the retention window through the Writer_Task.
5. WHILE an authoring command holds the Global_Writer_Lock, THE Hygiene SHALL prune retired Global-scope Compiled_Skills after the retention window.

### Requirement 60: Headless mode (M8)

**User Story:** As a Developer, I want to run Compass in CI and scripts, so that the same loop works without a terminal.

#### Acceptance Criteria

1. WHEN Compass runs with `--headless` or stdout is not a TTY, THE Headless_Frontend SHALL drive the same Spinal_Loop and emit domain events as JSONL.
2. WHILE running headless, THE HITL_Gate SHALL deny any Sink marked `requires_approval` unless config or a flag pre-authorizes that class of Sink.
3. THE HITL_Gate SHALL record every headless approval decision in the Egress_Audit.
4. WHEN a headless run ends, THE Headless_Frontend SHALL emit a summary with the objective, outcome, files touched, and tokens and cost.
5. IF a headless run ends on an unmet gate, a denied required approval, or a budget cap, THEN THE Headless_Frontend SHALL exit with a non-zero status.

### Requirement 61: Testing and benchmark infrastructure (all milestones)

**User Story:** As a maintainer, I want the deterministic core property-tested and every headline claim measured, so that the design's guarantees are verified and its targets become real numbers.

#### Acceptance Criteria

1. THE Benchmark_Harness SHALL include property tests with `proptest` for Hashline round trips, stale-context rejection, rejection of edits to lines never served, Change_Set rollback, and index-to-file consistency.
2. THE Benchmark_Harness SHALL run `criterion` benchmarks against a versioned multi-language fixture corpus.
3. THE Benchmark_Harness SHALL maintain versioned labeled evaluation sets for intent routing, retrieval relevance, and recall relevance.
4. THE Benchmark_Harness SHALL include a Task_Suite of representative coding tasks with automatic pass/fail checks, each run on the current frontier model through Compass and through a plain-wrapper baseline.
5. WHEN a milestone reaches its exit, THE Benchmark_Harness SHALL run that milestone's benchmark gate and record the results against the targets in the overview's headline-figures table.
6. WHEN each MLP milestone exits, THE Benchmark_Harness SHALL re-run the Task_Suite and record whether the baseline matches Compass on task completion for that milestone's erodable features.
7. THE Benchmark_Harness SHALL run sandbox and Spinal_Loop integration tests where a container engine is available and report them as skipped where it is not.
8. THE Benchmark_Harness SHALL run unit and property tests on macOS, Linux, and Windows.

### Requirement 62: Packaging and single-binary identity (all milestones)

**User Story:** As a Developer in any language, I want to drop one binary in my path and have the grounded core work, so that I need nothing else installed.

#### Acceptance Criteria

1. THE Compass binary SHALL run repository mapping, symbol grounding, AST folding, hash-validated editing, grep, vector search, and the TUI with no runtime dependency outside the binary.
2. THE Compass binary SHALL build for macOS, Linux, and Windows.
3. THE Compass binary SHALL require a C toolchain only at build time for statically linked grammars.
4. WHERE an optional feature needs an external runtime or a C or C++ library, such as a container engine, the `git` CLI, `llama-cpp-rs`, or DuckDB, THE Compass binary SHALL keep it out of the default build or detect its absence and degrade with a message.
5. THE Compass binary SHALL NOT include TrueNorth MCP or any integration with it.
