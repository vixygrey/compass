<!-- markdownlint-disable MD013 -->

# Requirements Document

## Introduction

This spec defines Hexward as a Rust library, MCP server, CLI, and host hook adapters, as described in [VISION.md](../VISION.md), [docs/overview.md](../docs/overview.md), and the decision records in [docs/decisions/](../docs/decisions/).
It replaces the earlier full-harness spec ([ADR-0001](../docs/decisions/0001-library-and-mcp-server.md)).

Each requirement names the capabilities it implements (F01 to F37 in the overview) and the milestone that delivers it.
Milestones M0 to M2 form the Minimum Viable Product (MVP); M3 to M5 complete the Minimum Lovable Product (MLP).
Where one requirement spans milestones, individual criteria carry their own milestone tag.

All behavior is intended behavior.
Latency and size figures are targets recorded by benchmark gates, not acceptance thresholds, unless a criterion says otherwise.
User-facing wording follows [docs/experience.md](../docs/experience.md).

### Coverage map

| Area | Requirements | Milestone |
| :--- | :--- | :--- |
| Runtime: daemon, MCP, store, library | 1–3, 18 | M0 |
| Index and read tools | 4–11 | M0 |
| Editing | 12–14 | M0 |
| Configuration, onboarding, voice | 15–17 | M0 |
| Testing and packaging | 19–20 | all |
| Rules, pipeline, verification, undo, hooks, approvals | 21–26 | M1 |
| Privacy, logbook, and evidence export | 27–29, 41 | M2 |
| Insight | 30–34 | M3 |
| Leases and watch | 35–36 | M4 |
| Packs, stats, polish | 38–40 | M5 |
| Retired | 37 | n/a |

## Glossary

Terms are defined in [docs/glossary.md](../docs/glossary.md), which also defines each component below in its Components section.
Components named in criteria, besides the `CLI`, the Hexward binary, and the Hexward documentation:
`Daemon`, `Session_Manager`, `MCP_Adapter`, `Store`, `Writer_Task`, `Read_Pool`, `Indexer`, `Index_Validator`, `Outliner`, `Grounding_Service`, `Ref_Graph`, `Grep_Engine`, `Ledger`, `Edit_Engine`, `Pipeline`, `Config_Loader`, `Onboarding`, `Doctor`, `Message_Catalogue`, `Library`, `Benchmark_Harness`, `Rules_Engine`, `Verifier`, `Journal`, `Hook_Adapter`, `Approval_Gate`, `Tokenizer`, `Privacy_Guard`, `Logbook`, `Evidence_Exporter`, `Codemod_Engine`, `Impact_Analyzer`, `Reviewer`, `Diagnostics_Mapper`, `Context_Builder`, `Lease_Manager`, `Watch`, `Pack_Manager`, `Stats`.

## Requirements

### Requirement 1: Daemon and sessions (M0)

**Capabilities:** F01

**User Story:** As a Developer, I want one Hexward process per repository shared by every agent and tool, so that all of them see the same state.

#### Acceptance Criteria

1. THE Daemon SHALL own all state for exactly one repository, guaranteed by a lock file in `.hexward/`.
2. WHEN a client starts and no Daemon is running for its repository, THE client SHALL start one and connect to it.
3. WHEN a second Daemon starts for a repository whose lock is held by a live process, THE second Daemon SHALL exit and name the holding process.
4. IF the process recorded in the lock is no longer running, THEN THE Daemon SHALL treat the lock as stale and take it.
5. THE Daemon SHALL accept clients over a local IPC endpoint readable and writable only by the current user.
6. THE Session_Manager SHALL create one session per client connection, with its own ledger and an optional label shown in user-facing output, and SHALL let components from later milestones attach their own per-session state.
7. WHEN no client has been connected for the configured idle period (default 10 minutes), THE Daemon SHALL checkpoint the store and exit.
8. WHEN a session ends, THE Session_Manager SHALL notify every component that attached per-session state, so that each releases it (for example the token vault in Requirement 27.10 and leases in Requirement 35.6).
9. IF a client opens a session with a label that a live session holds, THEN THE Session_Manager SHALL reject it with a typed error naming the label.
10. THE Daemon SHALL take the repository root to be the nearest ancestor directory containing `hexward.toml`, otherwise the root of the git work tree (including a linked worktree, whose `.git` is a file), otherwise the directory where `hexward init` runs; nested work trees such as submodules are separate repositories and are excluded from their parent.
11. WHEN a client finds a running Daemon from a different build, THE client SHALL connect if their protocol versions are compatible, ask the Daemon to restart from the client's build once no session is connected, and otherwise fail with a typed error naming both versions.

### Requirement 2: MCP server and result envelope (M0)

**Capabilities:** F02, F16

**User Story:** As a Developer, I want Hexward to appear in my agent as a set of clear tools, so that the agent uses them without special prompting.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL serve the MCP protocol over stdio using the `rmcp` crate and forward each tool call to the Daemon.
2. THE MCP_Adapter SHALL expose the tools `map`, `outline`, `read`, `find_symbol`, `refs`, `grep`, and `edit` in M0, adding `verify` and `undo` in M1, `apply_pattern`, `impact`, `review`, and `context` in M3, and `lease` and `release` in M4.
3. THE MCP_Adapter SHALL publish server instructions telling the model to use Hexward tools for tracked files, to use anchors exactly as served, and to read `hint` fields.
4. THE MCP_Adapter SHALL return every tool result in one envelope with a status, the payload, any notices, and an optional hint.
5. WHEN a tool call fails, THE MCP_Adapter SHALL return a typed error code, the cause, and a next action in the model register.
6. THE MCP_Adapter SHALL publish a schema version, and SHALL change tool names, fields, or error codes only with a schema version change.
7. THE MCP_Adapter SHALL NOT include themed wording, emoji, or decoration in any model-facing text.

### Requirement 3: Store and concurrency (M0)

**Capabilities:** F01

**User Story:** As a Developer, I want Hexward's state stored safely while many clients use it at once, so that it never corrupts or deadlocks.

#### Acceptance Criteria

1. THE Store SHALL keep all structured per-repository state except the logbook (Requirement 29.6) in `.hexward/state.db`, an SQLite database in WAL mode accessed with `rusqlite`.
2. THE Writer_Task SHALL perform every write, applying requests in submission order.
3. THE Read_Pool SHALL serve reads through read-only connections that run concurrently with the Writer_Task.
4. THE Daemon SHALL run blocking SQLite calls off the async runtime.
5. THE Store SHALL apply versioned migrations through the Writer_Task, each in one transaction.
6. IF a migration fails, THEN THE Store SHALL roll it back and remain at the previous version.
7. IF the store's schema version is newer than the running binary supports, THEN THE Daemon SHALL refuse to start and report both versions.

### Requirement 4: Indexing and tiers (M0)

**Capabilities:** F03

**User Story:** As a Developer, I want every file in my repository accounted for, so that the agent knows what exists even when Hexward can't parse it.

#### Acceptance Criteria

1. THE Indexer SHALL walk the repository with the `ignore` crate, respecting `.gitignore`, `.ignore`, and the configured exclusions.
2. THE Indexer SHALL classify every non-ignored file as exactly one of full (a bundled grammar applies), content (text without a grammar), or opaque (binary, generated, or above the size cap).
3. THE Indexer SHALL record a file-level BLAKE3 hash for every full and content file, and only the path, size, and modification time for opaque files.
4. THE Indexer SHALL commit each file's rows as one unit, so that an interrupted indexing run leaves a valid partial index.
5. WHEN indexing resumes after an interruption, THE Indexer SHALL skip files whose stored hash matches disk.
6. WHILE indexing runs in an interactive terminal, THE Onboarding SHALL show files indexed, symbols found, and elapsed time.

### Requirement 5: Structural index (M0)

**Capabilities:** F04

**User Story:** As a Developer, I want the agent to see my code as symbols and references, so that it stops guessing names.

#### Acceptance Criteria

1. WHEN the Indexer indexes a full-tier file, THE Indexer SHALL record each symbol's key, kind, name, signature, span, and body hash ([ADR-0003](../docs/decisions/0003-stable-symbol-keys.md)).
2. THE Indexer SHALL record references with the source symbol, the target name, an optional resolved target symbol, and a resolution label of `exact`, `name_match`, or `unresolved`.
3. THE Indexer SHALL record each file's imports.
4. WHEN a file is re-indexed, THE Indexer SHALL keep the row of every symbol whose key still exists, update its span and body hash, delete rows for keys that no longer exist, and insert rows for new keys.
5. WHEN a deleted and an inserted symbol in one re-index share a body hash, THE Indexer SHALL record a rename and keep the row.
6. THE Hexward binary SHALL statically link the curated grammar set named in ADR-0010.
7. THE Indexer SHALL mark exported symbols, so that public API changes can be detected.
8. THE Indexer SHALL give every symbol a reference of the form `PATH#SCOPE.NAME`, with `[n]` after the name when its ordinal is not zero, and every tool result that mentions a symbol SHALL include its reference ([ADR-0029](../docs/decisions/0029-symbol-references.md)).

### Requirement 6: Freshness (M0)

**Capabilities:** F05

**User Story:** As a Developer, I want every answer to match my files right now, even after branch switches or edits outside Hexward.

#### Acceptance Criteria

1. WHEN the Daemon starts, THE Index_Validator SHALL compare each indexed file's size and modification time with stored values, hash only files that differ, and re-index only files whose hash changed.
2. WHEN the filesystem reports a change to a tracked file, THE Index_Validator SHALL re-validate that file.
3. WHEN the repository's `HEAD` (found through the git directory, which a linked worktree names in its `.git` file) or a ref it points at changes, THE Index_Validator SHALL re-validate the files git reports as changed between the old and new commits, falling back to a full stat scan when that list is unavailable.
4. WHEN any tool is about to return a file's lines, outline, symbols, or references, THE Index_Validator SHALL check that file's size and modification time and re-index it first if they changed.
5. WHILE a bulk re-validation is running, THE Index_Validator SHALL make a query touching a pending file wait for it, up to a configured timeout, after which the query fails with a typed error.
6. WHERE a path is configured as having unreliable timestamps, THE Index_Validator SHALL compare file hashes instead.
7. WHEN a file changes other than through Hexward, THE Ledger SHALL drop every session's served lines for that file and THE MCP_Adapter SHALL include a notice naming the file in each affected session's next result.
8. WHERE a file is racy (its stored modification time is not older than the check that recorded it by at least the filesystem's timestamp granularity), THE Index_Validator SHALL compare its hash on every check until it settles ([ADR-0028](../docs/decisions/0028-racy-freshness.md)).

### Requirement 7: Map and outline (M0)

**Capabilities:** F06

**User Story:** As a Developer, I want the agent to survey the repository and files cheaply, so that it reads less and understands more.

#### Acceptance Criteria

1. WHEN the agent calls `map`, THE Grounding_Service SHALL return languages, file counts per tier, top-level modules or packages, and likely entry points, within a configured size limit.
2. WHEN the agent calls `outline` for a full-tier file, THE Outliner SHALL return every line outside the bodies of functions, methods, and other callable symbols with its anchor (signatures, types and their fields, imports, comments, attributes, and top-level statements), and SHALL replace each such body with a placeholder naming the symbol's reference and its line count.
3. WHEN the agent calls `outline` for a content-tier file, THE Outliner SHALL return the first lines up to a configured limit with anchors and a notice that no outline is available.
4. THE Outliner SHALL include the file token in every outline.
5. WHEN the agent calls `outline` for an opaque file, THE Outliner SHALL return its path, size, the reason it is opaque, and a hint that the host's native tools can read and write it.

### Requirement 8: Read (M0)

**Capabilities:** F07

**User Story:** As a Developer, I want the agent to read exactly what it needs, so that it spends tokens on the code that matters.

#### Acceptance Criteria

1. WHEN the agent calls `read` with a path and line range, THE Grounding_Service SHALL return those lines with anchors and the file token.
2. WHEN the agent calls `read` with a symbol reference (Requirement 5.8), THE Grounding_Service SHALL return that symbol's full source span with anchors and the file token.
3. WHEN a requested range exceeds the configured maximum, THE Grounding_Service SHALL return the maximum and a notice with a hint to continue.
4. IF the requested path or symbol does not exist, THEN THE Grounding_Service SHALL return a typed error with the closest existing matches.

### Requirement 9: Symbol grounding (M0)

**Capabilities:** F08

**User Story:** As a Developer, I want invented names caught, so that the agent stops referring to code that doesn't exist.

#### Acceptance Criteria

1. WHEN the agent calls `find_symbol` with a name present in the index, THE Grounding_Service SHALL return each match's key, kind, location, and signature.
2. WHEN the name is not present, THE Grounding_Service SHALL report that it is not in the index and return up to five closest existing names, ranked exact, case-insensitive, then by edit distance.
3. WHERE content-tier files exist that could contain the name, THE Grounding_Service SHALL include a hint to use `grep` instead of asserting the symbol does not exist.
4. THE Grounding_Service SHALL return suggestions drawn only from existing symbols.
5. WHEN a tool receives a symbol reference without its path, or only a name, THE Grounding_Service SHALL resolve it if exactly one symbol matches, and otherwise return a typed error listing every candidate's full reference.

### Requirement 10: References (M0)

**Capabilities:** F09

**User Story:** As a Developer, I want the agent to see who calls what, with honest precision, so that it understands the reach of a change.

#### Acceptance Criteria

1. WHEN the agent calls `refs` for a symbol with a direction (callers, callees, or both) and a depth, THE Ref_Graph SHALL return the reachable symbols up to that depth.
2. THE Ref_Graph SHALL label each returned edge with its resolution.
3. THE Ref_Graph SHALL compute traversal with SQLite recursive queries bounded by depth and a configured result limit.
4. WHEN the result limit is reached, THE Ref_Graph SHALL say so and report how many results were omitted.

### Requirement 11: Grep (M0)

**Capabilities:** F10

**User Story:** As a Developer, I want fast literal and regex search, so that the agent finds exact text without reading files.

#### Acceptance Criteria

1. WHEN the agent calls `grep`, THE Grep_Engine SHALL search live with `grep-searcher` and `grep-regex`, respecting ignore rules and an optional path glob.
2. THE Grep_Engine SHALL return each matching line with its anchor and the file token.
3. THE Grep_Engine SHALL search full and content files and skip opaque files.
4. IF a pattern fails to compile, THEN THE Grep_Engine SHALL return a typed error naming the pattern and the reason.
5. WHEN matches exceed the configured limit, THE Grep_Engine SHALL return the limit, the total count, and a hint to narrow the search.

### Requirement 12: Anchors and ledger (M0)

**Capabilities:** F11

**User Story:** As a Developer, I want every edit checked against exactly what the agent saw, so that my work is never overwritten.

#### Acceptance Criteria

1. WHEN any tool returns file lines, THE Ledger SHALL record each line's number and full keyed hash (12.8) for the session and THE tool SHALL show each line with an anchor `LINE:PREFIX` ([ADR-0023](../docs/decisions/0023-keyed-line-anchors.md)).
2. THE Ledger SHALL resolve an anchor only against lines served to that session, by line number and prefix together.
3. IF an anchor names a line not served to the session, or its prefix does not match the served hash at that line, THEN THE Ledger SHALL reject it with a typed error.
4. WHEN an edit is validated, THE Edit_Engine SHALL re-hash each target and anchor line on disk and compare it with the served full hash.
5. IF a re-hashed line does not match, THEN THE Edit_Engine SHALL search within the configured window for exactly one line with the served hash, use it and report the relocation if found, and otherwise reject the edit as stale.
6. WHEN Hexward applies a change set, THE Ledger SHALL remap every session's served lines in each changed file using the applied diff, dropping entries for removed or replaced lines.
7. THE Ledger SHALL decide line identity by line position and full hash together, never by prefix alone.
8. THE Ledger SHALL compute every hash that leaves the Daemon (anchor prefixes and file tokens) as a keyed BLAKE3 hash, with a per-repository key stored outside the repository, readable only by the current user, and never served.
9. WHEN a contiguous range of target lines does not match at its served position, THE Edit_Engine SHALL relocate the whole range by one offset, only if exactly one offset within the window matches every line in the range, and otherwise reject the edit as stale.
10. WHEN a session ends, THE Ledger SHALL persist its served lines under the session's label for the configured resume window (default 1 hour), and WHEN a session with that label opens within the window, THE Ledger SHALL restore them, dropping every entry for a file whose current file token differs from the persisted one.

### Requirement 13: Change sets (M0)

**Capabilities:** F12

**User Story:** As a Developer, I want multi-file changes applied all or nothing, so that a failed refactor never leaves my tree half-changed.

#### Acceptance Criteria

1. THE Edit_Engine SHALL accept change sets containing line edits (replace, remove, insert before or after an anchor) and file operations (create, delete, move).
2. THE Edit_Engine SHALL apply a change set through the Pipeline, so that either every edit and operation in it takes effect or none does.
3. WHEN a change set creates a file, THE Edit_Engine SHALL reject it if the path exists.
4. WHEN a change set deletes a file, THE Edit_Engine SHALL require the file token served for that file and reject the delete if the file's current hash differs.
5. WHEN a change set moves a file, THE Edit_Engine SHALL keep the file's identity and served lines and re-index it at its new path.
6. WHEN a change set is applied, THE Edit_Engine SHALL return anchors for every new or changed line and THE Ledger SHALL record them as served.
7. THE Edit_Engine SHALL write each file through a temporary file and an atomic rename.

### Requirement 14: Symbol-level edits (M0)

**Capabilities:** F13

**User Story:** As a Developer, I want the agent to replace or add whole functions by name, so that common edits take one step.

#### Acceptance Criteria

1. THE Edit_Engine SHALL accept `replace_symbol`, `insert_before_symbol`, and `insert_after_symbol` operations naming a symbol by its reference (Requirement 5.8).
2. WHEN a symbol operation is validated, THE Edit_Engine SHALL require that the symbol's body hash equals the body hash at the time it was last served to the session.
3. THE Edit_Engine SHALL apply symbol operations as ordinary line edits inside the change set, through the same Pipeline.

### Requirement 15: Configuration (M0)

**Capabilities:** F14

**User Story:** As a Developer, I want one predictable configuration system, so that I always know which setting applies.

#### Acceptance Criteria

1. THE Config_Loader SHALL read only TOML, in the layers built-in defaults, user config, `hexward.toml`, `.hexward/local.toml`, and `HEXWARD_*` environment variables, lowest to highest ([ADR-0014](../docs/decisions/0014-toml-only-config.md)).
2. THE Config_Loader SHALL apply precedence per key.
3. WHEN the Developer runs `hexward config explain <key>`, THE Config_Loader SHALL report the value and the layer and file that supplied it.
4. IF any configuration file fails to parse or validate against its schema, THEN THE Config_Loader SHALL report the file, the key, and the reason, and SHALL NOT apply any part of the configuration.
5. WHEN configuration files change while the Daemon runs, THE Daemon SHALL reload them and apply the result only if it is valid.
6. THE Config_Loader SHALL let committed project configuration and policy packs tighten but never loosen a safety key (hook policy and fallbacks, approval settings, unattended pre-authorizations, and privacy settings) below the value from defaults and user configuration, and SHALL report each ignored loosening value in `hexward config explain` and `hexward doctor` ([ADR-0022](../docs/decisions/0022-project-trust.md)).
7. WHEN a safety key changes other than through an approved change set, THE Daemon SHALL announce the change to the Developer through the event stream and, from M2, record it in the logbook ([ADR-0021](../docs/decisions/0021-protected-paths.md)).

### Requirement 16: Onboarding and health (M0)

**Capabilities:** F15

**User Story:** As a Developer, I want setup to end with something working and problems explained with fixes, so that I'm never stuck.

#### Acceptance Criteria

1. WHEN the Developer runs `hexward init`, THE Onboarding SHALL create `.hexward/`, add it to `.gitignore`, write a commented `hexward.toml` containing only settings the project needs and, from M1, one example rule, index the repository, and finish with a sight card.
2. WHEN `hexward init` runs again, THE Onboarding SHALL leave existing configuration unchanged and report what it skipped.
3. WHEN the Developer runs `hexward status`, THE Daemon SHALL report index freshness, connected sessions, and items needing attention, and from M1 also host hook status, loaded rules, and the last undo point.
4. WHEN the Developer runs `hexward doctor`, THE Doctor SHALL check the daemon, IPC endpoint, lock, store, grammars, configuration, git, and from M1 hooks, and report each problem with its cause and an exact fix.
5. WHEN the Developer runs `hexward doctor --fix`, THE Doctor SHALL apply only the fixes marked safe and report each one.
6. WHEN `hexward init` writes configuration (M1), THE Onboarding SHALL record the Developer's trust in the commands it declares (Requirement 23.9).

### Requirement 17: Voice and output (M0)

**Capabilities:** F16

**User Story:** As a Developer, I want Hexward to be pleasant to read and easy to script, so that it's both enjoyable and practical.

#### Acceptance Criteria

1. THE Message_Catalogue SHALL hold every developer-facing message, each with a code, its facts, and renderings for the `familiar`, `ritual`, `plain`, and `quiet` voices ([ADR-0030](../docs/decisions/0030-full-occult-identity.md)).
2. THE Message_Catalogue SHALL render every fact of a message in each voice that shows it; the `quiet` voice SHALL show only messages that need attention (errors, safety catches, and pending decisions), and SHALL show those with all their facts.
3. EVERY error message SHALL state what happened, why, and what to do next.
4. WHERE `NO_COLOR` is set or output is not a terminal, THE CLI SHALL emit no color, animation, or box drawing.
5. WHERE `HEXWARD_REDUCED_MOTION` is set, THE CLI SHALL show no animation.
6. WHERE screen-reader mode is set, THE CLI SHALL use the `plain` voice, words instead of glyphs, and no animation.
7. THE CLI SHALL accept `--json` on every command that reports a result, and emit output matching a published schema; the protocol commands `mcp`, `hook`, and `daemon` and interactive `watch` are exempt, and `watch --plain` serves scripts instead.
8. THE CLI SHALL show a progress animation only after 300ms of waiting.
9. THE CLI SHALL name each command by the plain name in the experience guide's command table and accept its themed alias as the same command, and help and completions SHALL show the plain name first, followed by the alias ([ADR-0031](../docs/decisions/0031-plain-where-it-matters.md)).
10. WHERE the date is a full moon (computed locally) or Samhain, THE CLI SHALL show the experience guide's seasonal spinner color and reading lines only in the `familiar` and `ritual` voices, with color allowed and screen-reader mode off, and SHALL change no fact and no model-facing text.
11. THE Message_Catalogue SHALL render errors, approval and other decision prompts, protected-path notices, and secret-handling notices with no word from the experience guide's themed vocabulary and no themed command alias, in every voice, except the `true name` label on an approval's confirmation code ([ADR-0031](../docs/decisions/0031-plain-where-it-matters.md)).

### Requirement 18: Library API (M0)

**Capabilities:** F01, F02

**User Story:** As a Rust developer building my own agent, I want the same guarantees as a library, so that I don't need MCP.

#### Acceptance Criteria

1. THE Library SHALL expose every tool operation as a typed async Rust API.
2. THE Library SHALL offer client mode, which connects to the Daemon, and embedded mode, which runs the engine in-process and takes the repository lock.
3. IF embedded mode starts while a Daemon holds the lock, THEN THE Library SHALL fail with a typed error suggesting client mode.
4. THE Library SHALL return the same results in both modes.

### Requirement 19: Benchmark and testing (all milestones)

**Capabilities:** F17

**User Story:** As a maintainer, I want every guarantee tested and every claim measured, so that Hexward earns trust with evidence.

#### Acceptance Criteria

1. THE Benchmark_Harness SHALL implement every correctness property in the design with `proptest`, at least 256 cases each.
2. THE Benchmark_Harness SHALL include a versioned multi-language fixture corpus.
3. THE Benchmark_Harness SHALL include a task suite of representative coding tasks with automatic checks, run through a host with and without Hexward, recording task completion, edit failure rate, input, output, and cached tokens, and wall time.
4. WHEN a milestone reaches its exit, THE Benchmark_Harness SHALL run that milestone's gate and record results against the targets in the roadmap.
5. THE Benchmark_Harness SHALL run unit and property tests on every supported platform in continuous integration.
6. THE Benchmark_Harness SHALL include integration tests against real git repositories and, where available, real hosts.

### Requirement 20: Packaging (all milestones)

**Capabilities:** F15, F36

**User Story:** As a Developer in any language, I want one binary with nothing else to install, so that setup takes a minute.

#### Acceptance Criteria

1. THE Hexward binary SHALL provide the daemon, MCP adapter, hook adapters, CLI, and watch view as subcommands of one executable.
2. THE Hexward binary SHALL run with no runtime dependency beyond the operating system, reading git data directly with `gitoxide`; only `hexward pack add` from a git URL uses the system `git` command.
3. THE Hexward binary SHALL require a C toolchain only at build time.
4. THE Hexward binary SHALL NOT contain a model client, inference code, or network client ([ADR-0011](../docs/decisions/0011-no-model-calls.md)).
5. THE Hexward binary SHALL build for macOS and Linux from M0 and for Windows from M5.
6. THE Hexward binary SHALL NOT link TrueNorth MCP ([ADR-0017](../docs/decisions/0017-compass-and-truenorth-boundary.md)).

### Requirement 21: Rules engine (M1)

**Capabilities:** F18

**User Story:** As a Developer, I want project rules enforced in code, so that no prompt can talk its way around them.

#### Acceptance Criteria

1. THE Rules_Engine SHALL load rules from `hexward.toml` and any extended policy packs.
2. THE Rules_Engine SHALL support path rules (deny, require approval, or allow edits to matching paths), pattern rules (structural code patterns forbidden or flagged in matching paths), dependency rules (new entries in recognized manifests denied, flagged, or requiring approval), rewrite limits (a maximum fraction and count of a file's lines changed in one change set), and command rules (shell command patterns for hooks).
3. THE Rules_Engine SHALL evaluate rules on the proposed post-change content without calling a model.
4. EACH rule SHALL have a severity of `block`, `approve`, or `warn`.
5. WHEN a `block` rule matches, THE Pipeline SHALL reject the change set before the commit point and return each violation with the rule id, path, anchor, and message.
6. WHEN a `warn` rule matches, THE Pipeline SHALL apply the change set and include the warning in the result.
7. WHEN the Developer runs `hexward rules check [paths]`, THE Rules_Engine SHALL evaluate rules against the current files and report violations without changing anything.
8. THE Pipeline SHALL require approval for any change set that touches `hexward.toml`, a policy pack file loaded by path, or a host configuration file written by `hexward init --host`, regardless of configuration ([ADR-0021](../docs/decisions/0021-protected-paths.md)).
9. THE Pipeline SHALL reject any change set that touches `.hexward/` or `.git/`.

### Requirement 22: Gate pipeline (M0)

**Capabilities:** F12, F18

**User Story:** As a Developer, I want every change to pass the same checks in the same order, so that safety never depends on which tool the agent used.

#### Acceptance Criteria

1. THE Pipeline SHALL process every change set in the order resolve, stale check, lease check, privacy check, rules, approval, apply, verify, annotate ([ADR-0006](../docs/decisions/0006-gate-pipeline.md)); in M0 only resolve, stale check, and apply are active, and each other step becomes active in the milestone of the component that registers it.
2. THE Pipeline SHALL NOT modify the working tree before the apply step.
3. IF any step before apply fails, THEN THE Pipeline SHALL return a typed error and leave files, index, and ledgers unchanged.
4. THE Pipeline SHALL perform the apply step as one Writer_Task transaction covering the index, ledger remapping, and the apply journal entry's commit mark, and SHALL append the change set's logbook entries after that transaction commits (M2).
5. IF writing any file fails during apply, THEN THE Pipeline SHALL restore every file it already wrote in that change set and roll back the transaction.
6. THE Pipeline SHALL be the only path by which Hexward changes a file.
7. THE Pipeline SHALL durably write an apply journal entry with the original content or absence and the intended content hash of every touched path before renaming any file into place ([ADR-0026](../docs/decisions/0026-apply-journal-recovery.md)).
8. WHEN the Daemon starts and finds an apply journal entry that never committed, THE Pipeline SHALL restore each touched path whose content equals the intended content to its original, leave paths that already hold their original, and report any other path for the Developer to resolve without overwriting it.
9. WHILE a change set is being applied, THE Index_Validator SHALL defer re-validation of its paths until the apply transaction commits, and then treat only content that differs from the committed result as an external change.

### Requirement 23: Verification commands (M1)

**Capabilities:** F19

**User Story:** As a Developer, I want my project's own build, lint, and test commands run after the agent's changes, so that broken changes come straight back to it.

#### Acceptance Criteria

1. THE Verifier SHALL run the verification commands declared in `hexward.toml`, each with a name, command, mode (`blocking` or `advisory`), scope (`change` or `full`), and timeout.
2. WHEN a change set is applied, THE Verifier SHALL run change-scoped commands and attach their results to the edit result.
3. WHEN a blocking command fails, THE Verifier SHALL return the failure output, trimmed to a configured size, and by default keep the change.
4. WHERE `on_blocking_failure = "undo"` is configured, THE Verifier SHALL undo the change set when a blocking command fails and report both.
5. WHEN the agent calls `verify`, THE Verifier SHALL run the requested scope and return the results.
6. WHEN a command exceeds its timeout, THE Verifier SHALL terminate its process group and report a timeout.
7. WHEN `verify` is called with scope `full`, THE Verifier SHALL run every declared command, including commands whose scope is `full`.
8. THE Verifier SHALL run commands in the repository root with the Developer's environment, and THE documentation SHALL state that they run with the Developer's privileges.
9. THE Verifier SHALL NOT run a command declared in project configuration or a policy pack until the Developer has trusted that exact declaration with `hexward trust`, and SHALL report each untrusted command as skipped with a hint ([ADR-0022](../docs/decisions/0022-project-trust.md)).
10. WHEN a declared command changes, THE Verifier SHALL treat it as untrusted until the Developer trusts it again.
11. WHERE a change-scoped command sets `wait = false`, THE Verifier SHALL run it in the background, return the edit result with a pending verification id, and deliver the outcome in the session's next tool result and through `verify`.

### Requirement 24: Undo points (M1)

**Capabilities:** F20

**User Story:** As a Developer, I want to undo the agent's last change in one step, without losing anything I changed by hand.

#### Acceptance Criteria

1. WHEN a change set is applied, THE Journal SHALL record an undo point with the original contents or absence of every touched path and the resulting file hashes ([ADR-0009](../docs/decisions/0009-undo-journal.md)).
2. WHEN `undo` is called by the agent or `hexward undo` by the Developer, THE Journal SHALL restore the most recent undo point, or the one named, and re-index the touched files.
3. IF a file in the undo point has changed since the change set was applied, THEN THE Journal SHALL ask the Developer to keep their version, undo anyway, or cancel, and SHALL NOT overwrite the file without that decision.
4. WHEN an undo is requested without a Developer present, THE Journal SHALL apply the unattended policy and cancel on conflict.
5. THE Journal SHALL keep undo points within the configured window (default 50 undo points or 7 days) and report when a requested undo point has expired.
6. THE Journal SHALL record each undo as its own undo point, so that an undo can be undone.
7. THE Journal SHALL accept the keep, undo anyway, or cancel decision only through the channels in Requirement 26.8.
8. THE Journal SHALL apply an undo through the Pipeline, with its conflict check in place of the stale check, so that the lease, privacy, rules, and approval gates apply to it as to any change set.

### Requirement 25: Host hooks and host setup (M1)

**Capabilities:** F21

**User Story:** As a Developer, I want my agent's built-in tools held to the same rules, so that Hexward can't be bypassed.

#### Acceptance Criteria

1. WHEN the host calls `hexward hook --host <name>`, THE Hook_Adapter SHALL parse the host's event, obtain a decision from the Daemon, and reply in the host's format with allow, deny with a message, or ask ([ADR-0025](../docs/decisions/0025-native-write-policy.md)).
2. WHEN a native tool would write (edit, create, delete, or move) any path inside the repository other than an opaque file and `hooks.native_edits` is `deny` (the default), THE Hook_Adapter SHALL deny it with a message pointing to the Hexward `edit` tool.
3. WHEN a native tool would run a shell command, THE Hook_Adapter SHALL evaluate command rules and return their decision.
4. IF the Daemon cannot be reached within the hook timeout, THEN THE Hook_Adapter SHALL decide from configuration files alone: deny writes to protected paths, apply the configured fallback to other writes (`deny` by default), allow other reads, and log the event.
5. WHEN the Developer runs `hexward init --host <name>`, THE Onboarding SHALL write that host's hook and permission configuration and show a diff of any file it changes.
6. THE Hexward documentation and `hexward doctor` SHALL report each supported host's tier: full, partial, or advisory.
7. THE Hook_Adapter SHALL support Claude Code at full tier in M1.
8. WHEN `hexward init --host <name>` writes hook configuration that already contains other tools' hook entries, THE Onboarding SHALL keep those entries byte-for-byte, add Hexward's entries ahead of them for the same events, and show the resulting order ([ADR-0017](../docs/decisions/0017-compass-and-truenorth-boundary.md)).
9. THE Hook_Adapter SHALL return only its own decision and SHALL NOT read or override other tools' hook decisions.
10. WHEN `hexward doctor` runs, THE Doctor SHALL list other tools' hook entries for each configured host and report whether Hexward's entries come first.
11. WHEN a native tool would write a protected path (Requirement 21.8 and 21.9), THE Hook_Adapter SHALL deny it.
12. WHEN a native tool would write an opaque file, THE Hook_Adapter SHALL allow it unless a path rule or protected path forbids it.
13. WHEN a hook call starts the Daemon, THE Daemon SHALL answer hook decisions once configuration is loaded, without waiting for the startup scan.
14. THE Hook_Adapter SHALL make decisions that do not depend on which Hexward session, if any, the host's session belongs to, and SHALL record the host's session identifier with each decision when the payload carries one.

### Requirement 26: Approvals (M1)

**Capabilities:** F22

**User Story:** As a Developer, I want sensitive changes to wait for me wherever I am, and never to go through when I'm not there.

#### Acceptance Criteria

1. WHEN a change set requires approval, THE Approval_Gate SHALL request it through MCP elicitation if the client supports it, and otherwise notify through `hexward watch` (M4), a desktop notification where available, and the edit result.
2. THE Approval_Gate SHALL present the operation, paths, the rules that required approval, and a diff or review summary (M3).
3. WHILE an approval is pending, THE Approval_Gate SHALL hold the change set unapplied for up to the configured wait (default 30 seconds, below common host tool timeouts) and then return a pending result with an approval id.
4. WHEN the Developer runs `hexward approve <id>` or `hexward deny <id>`, THE Approval_Gate SHALL record the decision, and WHEN the agent resubmits with that id, THE Pipeline SHALL apply or reject the change set accordingly.
5. WHERE no Developer can answer (no interactive client and `approvals.unattended = "deny"`, the default), THE Approval_Gate SHALL deny the change set.
6. WHERE configuration pre-authorizes an operation class for unattended runs, THE Approval_Gate SHALL approve that class without asking and record it.
7. THE Approval_Gate SHALL record every request and decision in the logbook (M2).
8. THE Approval_Gate SHALL accept a decision only from an MCP elicitation answered in the host's interface, an interactive `hexward watch`, or `hexward approve` or `hexward deny` run with a controlling terminal after the Developer types the request's confirmation code ([ADR-0020](../docs/decisions/0020-developer-decision-channel.md)).
9. THE Approval_Gate SHALL show the confirmation code only on developer-facing channels and SHALL NOT include it in any model-facing result, the logbook, the evidence export, or events sent to non-interactive clients; a decision arriving any other way SHALL be rejected and logged.
10. THE Approval_Gate SHALL expire a pending approval after the configured lifetime (default 15 minutes), after which a resubmission with its id is rejected as expired.

### Requirement 27: Secret tokenization (M2)

**Capabilities:** F23

**User Story:** As a Developer, I want secrets kept out of my agent's view without breaking its edits.

#### Acceptance Criteria

1. WHEN any tool result is about to leave the Daemon, THE Tokenizer SHALL replace each detected secret with a token of the form `⟦secret:TAG:N⟧`, where `TAG` identifies the session's vault ([ADR-0024](../docs/decisions/0024-session-tagged-secret-tokens.md)).
2. THE Tokenizer SHALL map the same secret to the same token within a session.
3. THE Tokenizer SHALL keep the token vault only in Daemon memory and SHALL NOT write it to disk, the logbook, or the event stream.
4. WHEN a change set or codemod contains tokens from the session's vault, THE Pipeline SHALL replace them with the original values before the rules step.
5. IF inbound content contains a token-shaped string not in the session's vault, THEN THE Pipeline SHALL reject the change set.
6. THE Tokenizer SHALL detect common key and token formats, private keys, connection strings with credentials, and high-entropy values in assignment context, and SHALL skip values matching the project allowlist.
7. WHEN a served line contains a token, THE Ledger SHALL record the hash of the original line, not the tokenized line.
8. THE Tokenizer SHALL escape literal token-shaped text in served content by doubling its opening bracket, and THE Pipeline SHALL unescape it inbound, so that such text round-trips byte-exactly.
9. THE Tokenizer SHALL tokenize a secret that spans several lines line by line, so that served line numbers equal disk line numbers.
10. WHEN a session ends, THE Tokenizer SHALL keep its vault in Daemon memory only for the ledger resume window, give a session resumed by the same label that vault, and otherwise reject tokens whose tag or number is unknown.

### Requirement 28: Local-only files (M2)

**Capabilities:** F24

**User Story:** As a Developer, I want some files never to be shown to the agent at all.

#### Acceptance Criteria

1. WHERE a path matches `privacy.local`, THE Privacy_Guard SHALL return only a withheld notice with the path and size from any tool that would serve its contents.
2. THE Grep_Engine SHALL exclude local-only files from results and report how many were excluded.
3. THE Outliner and Ref_Graph SHALL NOT serve symbols or signatures from local-only files.
4. WHEN a native tool would read a local-only file, THE Hook_Adapter SHALL deny it.
5. THE Edit_Engine SHALL reject any change set that edits, deletes, moves, or creates a local-only file; the Developer changes those files directly.
6. IF the Daemon cannot be reached, THEN THE Hook_Adapter SHALL evaluate `privacy.local` from configuration files and deny native reads of matching paths.

### Requirement 29: Logbook (M2)

**Capabilities:** F25

**User Story:** As a Developer, I want a trustworthy record of what the agent did.

#### Acceptance Criteria

1. THE Logbook SHALL append an entry for every applied change set, undo, rule violation, approval request and decision, verification run, hook decision, and session start and end ([ADR-0012](../docs/decisions/0012-hash-chained-logbook.md)).
2. EACH entry SHALL include a timestamp, session, kind, structured details, and the hash of the previous entry.
3. THE Logbook SHALL record served-content summaries per session (paths, byte counts, tokens issued, withheld files) and SHALL NOT record source text or secret values.
4. WHEN the Developer runs `hexward logbook verify`, THE Logbook SHALL recompute the chain, report the first entry where it breaks, and report a chain that is shorter than or disagrees with any recorded head (29.7).
5. WHEN the Developer runs `hexward logbook` (aliases `grimoire` and `audit`) with filters, THE Logbook SHALL list matching entries, and with `--export` write them as JSON Lines.
6. THE Logbook SHALL be stored in its own database, `.hexward/logbook.db`, which index rebuilds, store migrations, and `hexward doctor --fix` never delete ([ADR-0027](../docs/decisions/0027-logbook-store-and-anchors.md)).
7. WHEN the Logbook appends an entry, THE Logbook SHALL record the chain head (sequence and hash) in the user state directory, and `hexward logbook anchor` SHALL print it.
8. THE Logbook SHALL store keyed hashes (Requirement 12.8), plus the git blob ids of changed paths that the evidence export carries, and never plain content hashes.

### Requirement 30: Structural codemods (M3)

**Capabilities:** F26

**User Story:** As a Developer, I want the agent to make the same structural change in many places, correctly and all at once.

#### Acceptance Criteria

1. WHEN the agent calls `apply_pattern` with a language, a structural pattern, a rewrite template, and a scope, THE Codemod_Engine SHALL find every match in full-tier files of that language within the scope.
2. WHEN `dry_run` is set (the default), THE Codemod_Engine SHALL return a preview id and each match with its anchors and the proposed replacement, and record the matched lines as served.
3. WHEN the agent applies a codemod by its preview id, THE Codemod_Engine SHALL build one change set from that preview and submit it through the Pipeline.
4. THE Codemod_Engine SHALL apply exactly the replacements shown in the preview, and IF any matched file changed since the preview, THEN the change set SHALL be rejected as stale.
5. WHERE the number of files affected exceeds the configured threshold, THE Pipeline SHALL require approval.

### Requirement 31: Impact and affected tests (M3)

**Capabilities:** F27

**User Story:** As a Developer, I want to know what a change touches and to run only the tests that matter, so that the agent's loop stays fast.

#### Acceptance Criteria

1. WHEN the agent calls `impact` with a change set or a list of symbols, THE Impact_Analyzer SHALL return the changed symbols, their callers to a configured depth with resolution labels, exported symbols whose signatures change, and affected tests.
2. THE Impact_Analyzer SHALL identify tests by configured test path patterns and test attributes recognized by the grammar.
3. THE Impact_Analyzer SHALL treat a test as affected when it reaches a changed symbol through references of any resolution, when its file matches a configured naming convention for a changed file, or when imported coverage data maps it to a changed file.
4. WHERE the project declares a test selection template, THE Verifier SHALL run only affected tests for change-scoped verification, and the full suite for full-scope verification.
5. IF no test selection template is declared, THEN THE Verifier SHALL run the full declared command.

### Requirement 32: Change review (M3)

**Capabilities:** F28

**User Story:** As a Developer, I want a clear, consistent summary of every change, for me, the agent, and my pull requests.

#### Acceptance Criteria

1. WHEN the agent calls `review` with a change set or an undo point range, THE Reviewer SHALL return symbols added, changed, removed, and renamed; public API signature changes; dependency changes; rules evaluated with results; and verification results.
2. THE Reviewer SHALL produce its summary deterministically from the index, journal, and logbook, without calling a model.
3. THE Reviewer SHALL render the summary as structured data for the agent, as an approval card section, and as Markdown with `hexward review --markdown` for pull request descriptions.
4. THE Reviewer SHALL attach a review to every edit result when `annotate.review` is enabled.

### Requirement 33: Edit-ready diagnostics (M3)

**Capabilities:** F29

**User Story:** As a Developer, I want build and test failures handed to the agent in a form it can act on immediately.

#### Acceptance Criteria

1. THE Diagnostics_Mapper SHALL parse output from Rust (cargo JSON), TypeScript (`tsc`), ESLint (JSON), Python (`pytest`), and Go, and a generic `file:line:col: message` form.
2. THE Diagnostics_Mapper SHALL map each diagnostic to its file, its enclosing symbol, and the surrounding lines with anchors, recording those lines as served.
3. THE Verifier SHALL include mapped diagnostics in verification results instead of raw output when a parser recognizes the output.
4. IF output is not recognized, THEN THE Verifier SHALL return the trimmed raw output.

### Requirement 34: Budgeted context (M3)

**Capabilities:** F30

**User Story:** As a Developer, I want the agent to get the most useful context for a task in one call, without blowing its budget.

#### Acceptance Criteria

1. WHEN the agent calls `context` with a target (symbol, file, or anchor) and a token budget, THE Context_Builder SHALL return the target's source, outlines of its direct callers and callees, related tests, and recent commits touching it, ranked by relevance.
2. THE Context_Builder SHALL estimate tokens with the reference tokenizer, return the highest-ranked items that fit within the budget, and label the token count as an estimate.
3. THE Context_Builder SHALL report which items were omitted and the budget each would need.
4. THE Context_Builder SHALL rank deterministically from reference distance, resolution, and recent change history.
5. THE Context_Builder SHALL draw recent change history from per-file commit records that the Indexer keeps for the last configured number of commits (default 500), read with `gitoxide` and updated when `HEAD` moves.

### Requirement 35: Leases (M4)

**Capabilities:** F31

**User Story:** As a Developer running several agents, I want them to avoid trampling each other's work.

#### Acceptance Criteria

1. WHEN a session calls `lease` with files or symbols, THE Lease_Manager SHALL grant the lease if no other session holds a conflicting one, and otherwise report the holder.
2. THE Lease_Manager SHALL expire a lease after its time to live (default 10 minutes), extended automatically by the holder's activity on the leased items.
3. WHERE `leases.mode = "enforced"`, THE Pipeline SHALL reject a change set touching items leased by another session and name the holder.
4. WHERE `leases.mode = "advisory"` (the default), THE Pipeline SHALL apply the change set and include a notice naming the other holder.
5. WHEN a session edits a file without holding a lease and no one else holds one, THE Lease_Manager SHALL grant it an implicit lease on the touched symbols.
6. WHEN a session ends, THE Lease_Manager SHALL release its leases.

### Requirement 36: Watch (M4)

**Capabilities:** F32

**User Story:** As a Developer, I want a live view of what my agents are doing that's genuinely nice to keep open.

#### Acceptance Criteria

1. WHEN the Developer runs `hexward watch`, THE Watch SHALL show a live feed of events, highlighted moments for safety catches, the coven view (which session holds which leases), session counters, and pending approvals, following the experience guide.
2. THE Watch SHALL let the Developer approve or deny the selected approval with one key, view its diff or review, and undo the last undo point after confirmation.
3. THE Watch SHALL keep responding to input within 50ms while events arrive.
4. WHEN run with `--plain` or without a terminal, THE Watch SHALL stream the same events as text lines.
5. THE Watch SHALL use the configured theme and voice and respect `NO_COLOR`, reduced motion, and screen-reader mode.

### Requirement 37: Retired

Commit provenance (F33) was retired by [ADR-0016](../docs/decisions/0016-operational-logbook-and-evidence-export.md).
Requirement 41 replaces it with an evidence export.
This number is not reused.

### Requirement 38: Policy packs (M5)

**Capabilities:** F34

**User Story:** As a team lead, I want to share a standard set of rules across projects.

#### Acceptance Criteria

1. THE Pack_Manager SHALL load packs listed in `extends` in `hexward.toml`, by built-in name, installed name, or relative path, in the order listed, with project rules applied last.
2. EACH pack SHALL declare a name, version, description, and rules.
3. THE Hexward binary SHALL ship starter packs for secret hygiene, Rust safety, and logging of sensitive fields, each labelled as heuristic and not a compliance certification.
4. WHEN the Developer runs `hexward pack add <path or git URL>`, THE Pack_Manager SHALL fetch a git URL with the system `git` command, show the pack's rules, and install it into the user packs directory after confirmation.
5. WHEN two packs define the same rule id, THE Pack_Manager SHALL use the later one and report the override in `hexward config explain`.

### Requirement 39: Stats and recaps (M5)

**Capabilities:** F35

**User Story:** As a Developer, I want to see what Hexward has done for me.

#### Acceptance Criteria

1. WHEN a session ends, THE Stats SHALL write a recap to the logbook with duration, edits, files, stale edits caught, rules held, secrets tokenized, verification results, and estimated tokens saved.
2. THE Stats SHALL estimate tokens saved as the reference-tokenizer size of full reads of the files served minus the size of what was served, labelled as an estimate that assumes the agent would otherwise have read each served file in full.
3. WHEN the Developer runs `hexward recap [session]`, THE Stats SHALL show the recap in the configured voice.
4. WHEN the Developer runs `hexward stats`, THE Stats SHALL show totals per repository over a chosen period.
5. THE Stats SHALL compute every figure from the logbook, so that recaps and stats always agree with it.
6. THE Stats SHALL choose each reading's tarot card from the session's facts by the first matching row of the experience guide's card table, so that every session gets exactly one card and the same facts always get the same card.

### Requirement 40: Polish (M5)

**Capabilities:** F36

**User Story:** As a Developer, I want Hexward to feel finished on every platform.

#### Acceptance Criteria

1. THE CLI SHALL ship the `yozakura`, `higanbana`, `carmilla`, `belladonna`, `bloodmoon`, `nosferatu`, `bone`, and `mono` themes in light and dark variants, selectable in user config.
2. THE CLI SHALL generate shell completions for bash, zsh, fish, and PowerShell, and man pages for every command, each led by the command's plain name and listing its themed alias.
3. THE Hexward binary SHALL run on Windows, with the Daemon reachable over a named pipe restricted to the current user.
4. THE Benchmark_Harness SHALL run integration tests on Windows in continuous integration.

### Requirement 41: Evidence export (M2)

**Capabilities:** F37

**User Story:** As a Developer using a provenance tool, I want Hexward's record of what happened available in a stable format, so that the tool can include it in its own evidence.

#### Acceptance Criteria

1. WHEN the Developer or a tool runs `hexward evidence export`, THE Evidence_Exporter SHALL write logbook entries of the kinds change set applied, undo, rule result, approval request and decision, verification result, and hook decision as JSON Lines matching a published, versioned schema ([ADR-0027](../docs/decisions/0027-logbook-store-and-anchors.md)).
2. EACH exported record SHALL include its logbook sequence number and chain hash.
3. EACH change set record SHALL include the paths, git blob ids before and after, the anchors used with their freshness result (`fresh` or `relocated`), rule results, approval ids, the undo point id, and the session label.
4. THE Evidence_Exporter SHALL accept a starting sequence number or time, and WHEN `--follow` is given, SHALL keep streaming new records as they are appended.
5. THE Evidence_Exporter SHALL NOT export source text or secret values.
6. THE Evidence_Exporter SHALL change the record schema only with a schema version change documented in the repository.
