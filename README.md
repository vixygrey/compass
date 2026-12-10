<!-- markdownlint-disable MD013 -->

# Compass

**Give your agent its bearings.**

Compass is a high-performance agent harness written in Rust: the reflex, rigor, and safety layer that sits between an AI coding agent's reasoning and the developer's code. If the frontier model is the CPU that does the deep thinking, Compass is the operating system that keeps it grounded in the real state of a codebase, fast to react, and safe by default.

It treats a codebase as a queryable, typed graph rather than a bag of text, runs fast local triage and guardrails before the model spends a token, and executes changes through a deterministic Rust core with transactional file integrity and isolated sandboxes. Privacy is the default: nothing leaves the machine unless you explicitly opt in.

> **Status: design vision, not shipped software.** Nothing here is implemented yet. This repository currently holds the founding design documents that define the target product and guide the work toward it. Every capability described in the docs is intended behavior, not current behavior, and all performance figures are design targets, not measured results.

## Documents

- **[VISION.md](VISION.md)** — the north star: what Compass is for, what we believe, and how we judge whether a change belongs.
- **[specs/compass-overview.md](specs/compass-overview.md)** — the full design synthesis: architecture, the complete capability list, the milestone roadmap, and the design decisions and open questions (section 8).
- **[specs/](specs/)** — the project-wide requirements, design, and task plan covering every capability and milestone.
- **[specs/glossary.md](specs/glossary.md)** — one-line definitions of the coined terms (spinal loop, Hashline, the three layers, the provider traits, and more).

New here? Read the vision first for the why, then the overview for the how. The overview's section 8 is the honest ledger of what is decided and what is still open.

## The shape of it

Compass is organized around three layers working together:

- **Reflex (fast):** triage, routing, context pruning, and safety at the speed of local code. Runs a local small model by default; a cloud reflex provider is an opt-in accelerator.
- **Reasoning (deep):** a swappable frontier or local model handles complex logic, fed only the context it needs.
- **Rigor (certain):** the deterministic Rust core executes, compiles, and writes with strong isolation, transactional integrity, and a verifiable source of truth.

The "single self-contained binary" identity holds exactly for the grounding core (repository mapping, symbol grounding, folded views, hash-validated editing, search). The most capable configuration reaches for a few external pieces (a container runtime for sandboxed execution, a C toolchain for grammars, the git CLI for writes), plus two optional C++ components that are off by default (`llama-cpp-rs` for faster local inference, and DuckDB for offline skill and memory consolidation). The docs say so plainly rather than overstate the fully-loaded story; the overview's section 8 single-binary reconciliation is the full list.

## Skills and memory

Compass stores the agent's skills and durable repo knowledge as typed rows in the same SQLite engine as its structural index, instead of re-reading Markdown or YAML files every session. The layout is dual on two separate axes:

- **Two SQLite files, one logical store.** A user-level `global.db` holds skills and rules that apply to every project. A per-repo `.compass/state.db` holds repo skills, repo memory, and the code index. Compass joins them with SQLite `ATTACH`, so a remembered fact about a function can be linked to the real symbol and marked stale when that symbol is deleted or rewritten. The global file never holds repo facts. Sessions only read it; it changes when you author or sync skills, under its own lock.
- **An optional second engine, offline only.** A feature-flagged `compass consolidate` uses DuckDB to analyze recorded session history, update per-repo skill statistics, prune decayed memories, and propose new skills for you to review. It is not in the default binary and nothing in a live session depends on it.

You write skills as ordinary files, `compass skill sync` compiles them into rows, and before each model call Compass recalls only the skills and memories the task needs, offers the model only the tools those skills require, and removes the recalled text from the conversation afterward. Skill safety checks run in the Rust core before a tool call is dispatched, and they can only add restrictions. Everything stays local by default.

This is design intent like the rest of the repository. The design documents list what it costs (injected tokens, extra reflex-judged decisions, a C++ dependency for the optional engine) and what is still unmeasured.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
