<!-- markdownlint-disable MD013 -->

# Compass Roadmap

Compass is built in six milestones.
The first three make up the **Minimum Viable Product (MVP)**: the smallest release that delivers the core promise of grounded reads, safe edits, rules, and privacy.
The next three complete the **Minimum Lovable Product (MLP)**: the release that makes Compass the layer developers actively choose and enjoy.
Both releases are committed.
Beyond the MLP, features are added only when the benchmark shows a need.

| Milestone | Name | Release | Capabilities |
| :--- | :--- | :--- | :--- |
| M0 | Keel | v0.1 | F01–F17 |
| M1 | Rudder | v0.2 | F18–F22 |
| M2 | Lantern | v0.3, **MVP** | F23–F25 |
| M3 | Chart | v0.4 | F26–F30 |
| M4 | Fleet | v0.5 | F31–F32 |
| M5 | Logbook | v1.0, **MLP** | F33–F36 |

Capability numbers refer to [overview.md](overview.md).
Platforms: macOS and Linux from M0; Windows from M5.

## M0 Keel: the grounded editor

**Delivers:** the daemon and MCP server, repository charting, the structural index with stable symbol keys, freshness, the read tools (`map`, `outline`, `read`, `find_symbol`, `refs`, `grep`), `LINE:HASH` anchors and the ledger, change sets and symbol-level edits, layered TOML configuration, `init`, `doctor`, and `bearings`, the message catalogue with all three voices, and the benchmark and test harness.

**Exit criterion:**

- `compass init` on a fresh repository charts it, writes `compass.toml`, adds `.compass/` to `.gitignore`, and ends with a bearings card;
- an MCP client connected through `compass mcp` can map, outline, read, look up symbols and references, grep, and apply a multi-file change set;
- an edit against a line changed on disk is rejected (or relocated when exactly one match exists), and duplicate lines are addressable;
- two MCP clients on the same repository share one daemon;
- all mandatory properties for M0 pass.

**Benchmark gate:** the first run of the task suite, with and without Compass, on one frontier model and one local model, recording task completion, edit failure rate, tokens (including cached tokens), and wall time.
Also: outline token reduction versus full reads, initial charting time, verify-on-read overhead, and IPC latency per call.

## M1 Rudder: rules that hold

**Delivers:** the rules engine (path rules, structural pattern rules, dependency rules, rewrite limits), verification commands, undo waypoints, `compass hook` and `compass init --host` for the first full-support host, and approvals.

**Depends on:** M0.

**Exit criterion:**

- a blocking rule rejects a change before anything is written, through both `compass edit` and the host's native edit tool;
- verification results are attached to every edit response;
- undo restores files exactly and asks before overwriting a developer's later edits;
- an approval-required change waits for the developer in the host prompt, in `compass approve`, or is denied when unattended.

**Benchmark gate:** rule evaluation latency per change set, hook decision latency, and a task-suite re-run.

## M2 Lantern: privacy and the record. MVP release

**Delivers:** reversible secret tokenization, local-only files, and the hash-chained logbook.

**Depends on:** M1.

**Exit criterion:**

- no detected secret appears in any tool result, and edits near secrets round-trip byte-exactly;
- `privacy.local` files are never served by Compass and native reads of them are denied on full-support hosts;
- `compass logbook verify` detects any edited or deleted entry;
- the MVP documentation, install path, and `doctor` are complete.

**Benchmark gate:** tokenization overhead per tool result, and the MVP task-suite run, published in the repository.

## M3 Chart: insight

**Delivers:** structural codemods (`apply_pattern`), impact analysis with affected-test selection (`impact`, and `verify` running only affected tests), deterministic change review (`review`), edit-ready diagnostics, and budgeted context (`context`).

**Depends on:** M1 for the pipeline and verification; M2 for tokenization of results.

**Exit criterion:**

- a codemod previews and applies across many files as one change set and undoes as one waypoint;
- `impact` reports changed symbols, callers to a depth, public API changes, and affected tests, and `verify` runs only those tests when the project declares how to select tests;
- `review` produces the same summary for the agent, approval cards, and a pull request description;
- compiler and test failures come back with symbols and anchors the agent can edit directly;
- `context` stays within its token budget.

**Benchmark gate:** verification time with affected-test selection versus a full run, codemod accuracy on a fixture set, and a task-suite re-run that includes multi-file refactors.

## M4 Fleet: many agents, one view

**Delivers:** leases across sessions with advisory and enforced modes, and `compass watch`.

**Depends on:** M0 (daemon), M1 (approvals), M3 (review in approval cards).

**Exit criterion:**

- two agents editing the same repository see each other's leases, and in enforced mode a conflicting edit is rejected with the holder named;
- `compass watch` shows the feed, moments, fleet, and counters live, handles approvals with one key, and has a plain streaming mode.

**Benchmark gate:** a two-agent task suite measuring conflicts caught and wasted edits, and watch rendering cost.

## M5 Logbook: provenance and polish. MLP release

**Delivers:** commit provenance (trailers and `compass provenance`), policy packs, stats and recaps, themes, shell completions, man pages, and Windows support.

**Depends on:** M2 (logbook), M3, M4.

**Exit criterion:**

- a commit made with the provenance hook can be traced to its change sets, rules, approvals, and verification results;
- a project can extend a built-in or shared policy pack and see the merged result with `compass config explain`;
- session recaps and `compass stats` match the logbook;
- the full CLI works on Windows, including the daemon over named pipes.

**Benchmark gate:** the MLP task-suite run, published, with every headline figure in this document replaced by a measured value.

## Beyond the MLP

Candidates, each adopted only if a benchmark shows a real gain:

- language-server enrichment for exact references and rename;
- symbol-anchored notes (facts attached to stable symbol keys);
- semantic search with local embeddings;
- additional full-support host adapters as hosts add pre-tool hooks.

## Decision gates

At every milestone exit the task suite runs with and without Compass.
If a capability shows no measurable benefit on the tasks it targets, its role is reconsidered before the next milestone: it is simplified, made optional, or removed.
The results and decisions are recorded in [open-questions.md](open-questions.md).

## Headline targets

| Claim | Target | Gate |
| :--- | :--- | :--- |
| Outline tokens versus full file reads | substantially fewer; measured per language | M0 |
| Edit failure rate with anchors versus host-native edits | lower; measured | M0 |
| Task completion with versus without Compass | no worse on any task class, better on multi-file edits | M0, re-run every milestone |
| Verify-on-read overhead | under 1ms per file in a result | M0 |
| IPC overhead per tool call | under 2ms | M0 |
| Initial charting | under 10s for 100k lines on the reference machine | M0 |
| Hook decision latency | under 20ms | M1 |
| Affected-test verification versus full suite | substantially faster with no missed failures on the fixture set | M3 |

Targets are replaced by measured values as gates run.
