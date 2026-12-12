<!-- markdownlint-disable MD013 -->

# Hexward Roadmap

Hexward is built in six milestones.
The first three make up the **Minimum Viable Product (MVP)**: the smallest release that delivers the core promise of grounded reads, safe edits, rules, and privacy.
The next three complete the **Minimum Lovable Product (MLP)**: the release that makes Hexward the layer developers actively choose and enjoy.
Both releases are planned, and work beyond M0 waits for the sequencing gate below.
Beyond the MLP, features are added only when the benchmark shows a need.

## Sequencing with TrueNorth

Hexward and [TrueNorth MCP](https://github.com/vixygrey/truenorth-mcp) share an author, and TrueNorth goes first ([ADR-0017](decisions/0017-compass-and-truenorth-boundary.md) defines their separate jobs).

- **Now:** TrueNorth proceeds through its Phase 3 ("Prove"), whose gate is a benchmark showing a clear drop in faked or skipped verification.
- **Meanwhile:** Hexward work is limited to M0 Salt, run as a benchmark experiment: the grounded editor and the task suite, with and without Hexward.
- **Sequencing gate:** when both TrueNorth's Phase 3 gate and Hexward's M0 benchmark gate have run, their results decide what happens next:
  - if M0 shows a measurable gain, Hexward continues to M1;
  - if it does not, Hexward stops after M0, and the results and the reasons are recorded in [open-questions.md](open-questions.md).

The milestone plan below is unchanged; this gate decides when, and whether, work past M0 starts.

| Milestone | Name | Release | Capabilities |
| :--- | :--- | :--- | :--- |
| M0 | Salt | v0.1 *Samhain* | F01–F17 |
| M1 | Ward | v0.2 *Yule* | F18–F22 |
| M2 | Veil | v0.3 *Imbolc*, **MVP** | F23–F25, F37 |
| M3 | Augury | v0.4 *Ostara* | F26–F30 |
| M4 | Coven | v0.5 *Beltane* | F31–F32 |
| M5 | Bloom | v1.0 *Litha*, **MLP** | F34–F36 |

Releases are named for the sabbats of the wheel of the year ([ADR-0030](decisions/0030-full-occult-identity.md)); the names are labels only, and versions follow semantic versioning.

Capability numbers refer to [overview.md](overview.md).
Platforms: macOS and Linux from M0; Windows from M5.

## M0 Salt: the grounded editor

**Delivers:** the daemon and MCP server, repository indexing, the structural index with stable symbol keys, freshness, the read tools (`map`, `outline`, `read`, `find_symbol`, `refs`, `grep`), `LINE:HASH` anchors and the ledger, change sets and symbol-level edits, layered TOML configuration, `init`, `doctor`, and `status`, the message catalogue with all four voices and plain commands with themed aliases, and the benchmark and test harness.

**Exit criterion:**

- `hexward init` on a fresh repository indexes it, writes `hexward.toml`, adds `.hexward/` to `.gitignore`, and ends with a sight card;
- an MCP client connected through `hexward mcp` can map, outline, read, look up symbols and references, grep, and apply a multi-file change set;
- an edit against a line changed on disk is rejected (or relocated when exactly one match exists), and duplicate lines are addressable;
- two MCP clients on the same repository share one daemon;
- all mandatory properties for M0 pass.

**Benchmark gate:** the first run of the task suite, with and without Hexward, on one frontier model and one local model, recording task completion, edit failure rate, tokens (including cached tokens), and wall time.
Also: outline token reduction versus full reads, initial indexing time, verify-on-read overhead, and IPC latency per call.

## M1 Ward: rules that hold

**Delivers:** the rules engine (path rules, structural pattern rules, dependency rules, rewrite limits), verification commands, Undo points, `hexward hook` and `hexward init --host` for the first full-support host, and approvals.

**Depends on:** M0.

**Exit criterion:**

- a blocking rule rejects a change before anything is written through Hexward's `edit` tool, and the host's native write tools are denied or held to the same path rules;
- verification results are attached to every edit response;
- undo restores files exactly and asks before overwriting a developer's later edits;
- an approval-required change waits for the developer in the host prompt, in `hexward approve`, or is denied when unattended.

**Benchmark gate:** rule evaluation latency per change set, hook decision latency, and a task-suite re-run.

## M2 Veil: privacy and the record. MVP release

**Delivers:** reversible secret tokenization, local-only files, the hash-chained logbook, and the evidence export.

**Depends on:** M1.

**Exit criterion:**

- no detected secret appears in any tool result, and edits near secrets round-trip byte-exactly;
- `privacy.local` files are never served by Hexward and native reads of them are denied on full-support hosts;
- `hexward logbook verify` detects any edited or deleted entry;
- `hexward evidence export` produces records that validate against the published schema and whose chain hashes match the logbook;
- the MVP documentation, install path, and `hexward doctor` are complete.

**Benchmark gate:** tokenization overhead per tool result, and the MVP task-suite run, published in the repository.

## M3 Augury: insight

**Delivers:** structural codemods (`apply_pattern`), impact analysis with affected-test selection (`impact`, and `verify` running only affected tests), deterministic change review (`review`), edit-ready diagnostics, and budgeted context (`context`).

**Depends on:** M1 for the pipeline and verification; M2 for tokenization of results.

**Exit criterion:**

- a codemod previews and applies across many files as one change set and undoes as one undo point;
- `impact` reports changed symbols, callers to a depth, public API changes, and affected tests, and `verify` runs only those tests when the project declares how to select tests;
- `review` produces the same summary for the agent, approval cards, and a pull request description;
- compiler and test failures come back with symbols and anchors the agent can edit directly;
- `context` stays within its token budget.

**Benchmark gate:** verification time with affected-test selection versus a full run, codemod accuracy on a fixture set, and a task-suite re-run that includes multi-file refactors.

## M4 Coven: many agents, one view

**Delivers:** leases across sessions with advisory and enforced modes, and `hexward watch`.

**Depends on:** M0 (daemon), M1 (approvals), M2 (the logbook, which feeds the scry view), M3 (review in approval cards).

**Exit criterion:**

- two agents editing the same repository see each other's leases, and in enforced mode a conflicting edit is rejected with the holder named;
- `hexward watch` shows the feed, moments, coven view, and counters live, handles approvals with one key, and has a plain streaming mode.

**Benchmark gate:** a two-agent task suite measuring conflicts caught and wasted edits, and watch rendering cost.

## M5 Bloom: packs, recaps, and polish. MLP release

**Delivers:** policy packs, stats and recaps, themes, shell completions, man pages, and Windows support.

**Depends on:** M2 (logbook), M3, M4.

**Exit criterion:**

- a project can extend a built-in or shared policy pack and see the merged result with `hexward config explain`;
- session recaps and `hexward stats` match the logbook;
- the full CLI works on Windows, including the daemon over named pipes.

**Benchmark gate:** the MLP task-suite run, published, with every headline figure in this document replaced by a measured value.

## Beyond the MLP

Candidates, each adopted only if a benchmark shows a real gain:

- language-server enrichment for exact references and rename;
- symbol-anchored notes (facts attached to stable symbol keys);
- semantic search with local embeddings;
- additional full-support host adapters as hosts add pre-tool hooks.

## Decision gates

The sequencing gate above comes first.
After it, at every milestone exit the task suite runs with and without Hexward.
If a capability shows no measurable benefit on the tasks it targets, its role is reconsidered before the next milestone: it is simplified, made optional, or removed.
The results and decisions are recorded in [open-questions.md](open-questions.md).

## Headline targets

| Claim | Target | Gate |
| :--- | :--- | :--- |
| Outline tokens versus full file reads | substantially fewer; measured per language | M0 |
| Edit failure rate with anchors versus host-native edits | lower; measured | M0 |
| Task completion with versus without Hexward | no worse on any task class, better on multi-file edits | M0, re-run every milestone |
| Verify-on-read overhead | under 1ms per file in a result | M0 |
| IPC overhead per tool call | under 2ms | M0 |
| Initial indexing | under 10s for 100k lines on the reference machine | M0 |
| Hook decision latency | under 20ms | M1 |
| Affected-test verification versus full suite | substantially faster with no missed failures on the fixture set | M3 |

Targets are replaced by measured values as gates run.
