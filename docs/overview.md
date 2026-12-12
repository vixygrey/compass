<!-- markdownlint-disable MD013 -->

# Hexward Overview

**Category:** grounding and safety layer for AI coding agents
**Form:** Rust library, MCP server, CLI, and host hook adapters, shipped as one static binary
**Works with:** any MCP-capable agent host; full enforcement on hosts with pre-tool hooks
**Audience:** developers and teams using coding agents; teams that need verification evidence pair Hexward with TrueNorth MCP

> **Status: design, not shipped software.**
> Everything here is intended behavior.
> Figures are targets recorded by the benchmark gates in [roadmap.md](roadmap.md).

## 1. What Hexward is

Hexward sits between a coding agent and a repository.
The agent host (Claude Code, Codex, OpenCode, or another MCP client) keeps the model, the conversation, and its own sandbox.
Hexward gives that agent:

- **a structural view of the code:** symbols, references, folded outlines, and a repository map, always checked against the files on disk;
- **safe editing:** every served line carries a `LINE:HASH` anchor, edits are validated against what the agent actually saw, multi-file changes apply all-or-nothing, and every change can be undone;
- **rules that hold:** deterministic project rules, verification commands, and approvals, applied to Hexward's own tools and, through host hooks, to the host's native tools;
- **privacy controls:** secrets are tokenized before Hexward serves text, and local-only files are never served;
- **a record:** a hash-chained logbook of what changed, which checks ran, and who approved what.

Hexward never calls a model ([ADR-0011](decisions/0011-no-model-calls.md)).
Where judgment is needed, it supplies facts and leaves the judgment to the agent or the developer.

## 2. Architecture

```mermaid
flowchart TB
    subgraph Clients
        MCP[hexward mcp: stdio MCP adapter]
        HOOK[hexward hook: host pre-tool hook]
        CLI[hexward CLI: init, doctor, sight, undo, ...]
        WATCH[hexward watch: live view]
        LIB[Rust library, client mode]
    end

    subgraph Daemon[hexward daemon, one per repository]
        SES[Sessions and served-line ledgers]
        PIPE[Gate pipeline]
        IDX[Indexer and freshness]
        RULES[Rules, verification, approvals]
        PRIV[Tokenizer vault and privacy]
        BUS[Event bus]
        W[Writer task]
        R[Read pool]
    end

    Clients -- local IPC --> Daemon
    EMB[Rust library, embedded mode] -. same engine in-process .-> PIPE
    W --> DB[(.hexward/state.db)]
    R --> DB
    PIPE --> FILES[Working tree]
    IDX --> FILES
    BUS --> WATCH
```

- **The daemon** ([ADR-0004](decisions/0004-per-repo-daemon.md)) owns all state for one repository: the SQLite store (WAL mode, one writer task, a read pool), every session's ledger, approvals, leases, and the event bus. It starts on demand and exits when idle.
- **`hexward mcp`** is a thin stdio adapter built on the official Rust MCP SDK (`rmcp`). Each MCP connection is a session.
- **`hexward hook`** answers the host's pre-tool hook with allow, deny, or ask ([ADR-0025](decisions/0025-native-write-policy.md)).
- **The library** exposes the same operations to Rust programs, either as a daemon client or in embedded mode.
- **The gate pipeline** ([ADR-0006](decisions/0006-gate-pipeline.md)) is the only path by which a file changes.

### State on disk

| Path | Contents | Committed |
| :--- | :--- | :--- |
| `hexward.toml` | Project configuration and rules | yes |
| `.hexward/state.db` | Index, ledgers, leases, approvals | no |
| `.hexward/logbook.db` | The logbook, kept apart so rebuilding the index never touches it ([ADR-0027](decisions/0027-logbook-store-and-anchors.md)) | no |
| `.hexward/journal/` | Apply journal entries, kept as undo points from M1 ([ADR-0026](decisions/0026-apply-journal-recovery.md)) | no |
| `.hexward/local.toml` | Personal overrides | no |
| `.hexward/daemon.lock` | Daemon lock | no |
| `<config dir>/hexward/config.toml` | User defaults, voice, theme | no |
| `<config dir>/hexward/packs/` | Installed policy packs | no |
| `<state dir>/hexward/` | Per-repository hash keys, trust records, and logbook chain heads, outside every repository | no |

`hexward init` adds `.hexward/` to `.gitignore`.

## 3. Capabilities

Capabilities are numbered F01 to F37 for cross-reference from the specs.
A retired capability keeps its row, marked retired, and its number is never reused.
MVP capabilities ship in milestones M0 to M2; MLP capabilities in M3 to M5.
See [roadmap.md](roadmap.md).

### MVP

| # | Capability | Milestone | Summary |
| :--- | :--- | :--- | :--- |
| F01 | Daemon and sessions | M0 | One daemon per repository, local IPC, per-session ledgers, idle exit |
| F02 | MCP server | M0 | Tools, server instructions, consistent result envelopes |
| F03 | Repository indexing | M0 | Ignore-aware walk; each file is fully indexed, content-indexed, or tracked by path |
| F04 | Structural index | M0 | Symbols with stable keys, references with resolution labels, imports, file and body hashes |
| F05 | Freshness | M0 | Check on start, filesystem and git watching, verify on read |
| F06 | `map` and `outline` | M0 | Repository overview; folded file views with anchors |
| F07 | `read` | M0 | Line ranges or symbol bodies, with anchors |
| F08 | `find_symbol` | M0 | Grounding: exact location or "not in index" with close matches |
| F09 | `refs` | M0 | Callers and callees to a depth, each labelled `exact`, `name_match`, or `unresolved` |
| F10 | `grep` | M0 | Live ripgrep search with anchors |
| F11 | Line anchors and ledger | M0 | `LINE:HASH` anchors, served-line ledger, remapping after edits |
| F12 | Change sets | M0 | Replace, insert, remove, create, delete, and move, all-or-nothing across files |
| F13 | Symbol-level edits | M0 | Replace a symbol body, insert before or after a symbol |
| F14 | Layered configuration | M0 | TOML layers with per-key precedence and `explain` |
| F15 | Onboarding and health | M0 | `init`, `doctor`, `status` |
| F16 | Voice and output | M0 | Message catalogue, four voices, plain commands with themed aliases, plain text wherever a person must act, model register, `--json` everywhere |
| F17 | Benchmark and test harness | M0 | Task suite with and without Hexward, property tests, fixtures |
| F18 | Rules engine | M1 | Path rules, structural pattern rules, dependency rules, rewrite limits |
| F19 | Verification commands | M1 | Project commands, blocking or advisory, after each change or on request; feedback for the agent |
| F20 | Undo points | M1 | Journal-based undo that never clobbers the developer's edits |
| F21 | Host hooks and host setup | M1 | `hexward hook`, `hexward init --host`, coexisting with other tools' hooks |
| F22 | Approvals | M1 | MCP elicitation, hook ask, `hexward approve`, unattended policy |
| F23 | Secret tokenization | M2 | Reversible per-session tokens, inbound detokenization |
| F24 | Local-only files | M2 | `privacy.local` paths are never served |
| F25 | Logbook | M2 | Hash-chained operational record of changes, checks, approvals, and served content |
| F37 | Evidence export | M2 | `hexward evidence export`: logbook entries as versioned JSON Lines for provenance tools |

### MLP

| # | Capability | Milestone | Summary |
| :--- | :--- | :--- | :--- |
| F26 | Structural codemods | M3 | `apply_pattern`: pattern search and rewrite across the repo as one previewable change set |
| F27 | Impact and affected tests | M3 | `impact`: changed symbols, transitive callers, public API changes, and the tests that cover them; `verify` runs only affected tests |
| F28 | Change review | M3 | `review`: deterministic summary of a change set for agents, approvals, and pull requests |
| F29 | Edit-ready diagnostics | M3 | Compiler, linter, and test output parsed and mapped to symbols with anchors |
| F30 | Budgeted context | M3 | `context`: the smallest useful bundle around a target, ranked, within a token budget |
| F31 | Leases | M4 | Leases on files and symbols across sessions; conflicts caught before they land |
| F32 | Watch | M4 | `hexward watch`: a live, themed view of agent activity with one-key approvals |
| F33 | *Retired* | n/a | Commit provenance, retired by [ADR-0016](decisions/0016-operational-logbook-and-evidence-export.md); replaced by F37 |
| F34 | Policy packs | M5 | Shareable rule sets with versioning and `extends` |
| F35 | Stats and recaps | M5 | `hexward stats`, session recaps, a running tally of saves |
| F36 | Polish | M5 | Themes, shell completions, man pages, Windows support |

### Deliberately out of scope

An agent loop, model calls of any kind, provider adapters, a chat interface, sandboxes, web access, memory, skills, embeddings and vector search, and any hosted service.
Some are candidates after the MLP if the benchmark shows a need; see [open-questions.md](open-questions.md).

## 4. The MCP tool surface

Tool names are plain, because models handle plain names best.
Every result uses one envelope: a status, the payload, anchors for any lines, notices (for example "this file changed since you read it"), and a `hint` when there is a useful next step.

| Tool | Milestone | Purpose |
| :--- | :--- | :--- |
| `map` | M0 | Repository overview: languages, tiers, top-level modules, entry points |
| `outline` | M0 | Folded view of a file with anchors |
| `read` | M0 | Exact lines or a symbol body with anchors |
| `find_symbol` | M0 | Look up a symbol; suggestions on a miss |
| `refs` | M0 | Callers and callees with resolution labels |
| `grep` | M0 | Pattern search with anchors |
| `edit` | M0 | Apply a change set through the gate pipeline |
| `verify` | M1 | Run verification commands; affected tests only from M3 |
| `undo` | M1 | Restore the last undo point, or a named one |
| `apply_pattern` | M3 | Preview or apply a structural codemod |
| `impact` | M3 | Impact of a change set or a list of symbols |
| `review` | M3 | Deterministic review of a change set |
| `context` | M3 | Budgeted bundle around a target |
| `lease` / `release` | M4 | Claim or release files and symbols |

The server's instructions tell the model to prefer Hexward's tools for reading and editing tracked files, to use anchors exactly as served, and to read `hint` fields.

## 5. How Hexward compares

Honest positioning matters more than a feature list.

- **Agent hosts** (Claude Code, Codex, Cursor, OpenCode, and others) own the loop, the model, sandboxing, permissions, compaction, memory, and skills, and are tuned to their makers' models. Hexward does not compete with them; it makes each of them better at reading and changing code safely.
- **Serena**, an MCP toolkit built on language servers, is the closest comparable tool. It offers symbol navigation, symbol-level editing, refactoring, and memory, and is mature and popular. Hexward differs in what it guarantees rather than in navigation depth:
  - edits validated against exactly what the agent saw, with atomic multi-file change sets and undo;
  - deterministic rules enforced on the host's native tools through hooks, not only on Hexward's tools;
  - secret tokenization, local-only files, and a tamper-evident logbook with an evidence export;
  - structural codemods, impact analysis, affected-test selection, and multi-agent leases;
  - a single static binary that works instantly with no language servers, and a deliberate, pleasant user experience.
- **TrueNorth MCP**, by the same author, is a verification and provenance layer, not a competitor. It proves that a change was test-verified; Hexward helps the agent make the change correctly. They meet only at the evidence export and the hook coexistence rules ([ADR-0017](decisions/0017-compass-and-truenorth-boundary.md)).
- **ast-grep** and similar structural search tools inspire F26; Hexward wraps that capability in the same anchors, gates, approvals, and undo as every other edit.

The claim is not that any single capability is unique.
It is that Hexward is the one layer that makes any agent's edits grounded, validated, governed, and recorded, and that it is a pleasure to use.
The benchmark ([roadmap.md](roadmap.md)) exists to prove or disprove the first half of that claim.

## 6. Experience

Hexward has an occult voice and visual identity, specified in [The Book of Shadows](experience.md) ([ADR-0030](decisions/0030-full-occult-identity.md)).
The short version: warm, watchful, and a little witchy for people, terse and structured for models, and never in the way.
