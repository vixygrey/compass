<!-- markdownlint-disable MD013 -->

# Compass

**Give your agent its bearings.**

Compass is a high-performance agent harness written in Rust: the reflex, rigor, and safety layer that sits between an AI coding agent's reasoning and the developer's code. If the frontier model is the CPU that does the deep thinking, Compass is the operating system that keeps it grounded in the real state of a codebase, fast to react, and safe by default.

It treats a codebase as a queryable, typed graph rather than a bag of text, runs fast local triage and guardrails before the model spends a token, and executes changes through a deterministic Rust core with transactional file integrity and isolated sandboxes. Privacy is the default: nothing leaves the machine unless you explicitly opt in.

> **Status: design vision, not shipped software.** Nothing here is implemented yet. This repository currently holds the founding design documents that define the target product and guide the work toward it. Every capability described in the docs is intended behavior, not current behavior, and all performance figures are design targets, not measured results.

## Documents

- **[VISION.md](VISION.md)** — the north star: what Compass is for, what we believe, and how we judge whether a change belongs.
- **[docs/compass-overview.md](docs/compass-overview.md)** — the full design synthesis: architecture, the complete capability list, the milestone roadmap, and the design decisions and open questions (section 8).
- **[docs/glossary.md](docs/glossary.md)** — one-line definitions of the coined terms (spinal loop, Hashline, the three layers, the provider traits, and more).

New here? Read the vision first for the why, then the overview for the how. The overview's section 8 is the honest ledger of what is decided and what is still open.

## The shape of it

Compass is organized around three layers working together:

- **Reflex (fast):** triage, routing, context pruning, and safety at the speed of local code. Runs a local small model by default; a cloud reflex provider is an opt-in accelerator.
- **Reasoning (deep):** a swappable frontier or local model handles complex logic, fed only the context it needs.
- **Rigor (certain):** the deterministic Rust core executes, compiles, and writes with strong isolation, transactional integrity, and a verifiable source of truth.

The "single self-contained binary" identity holds exactly for the grounding core (repository mapping, symbol grounding, folded views, hash-validated editing, search). The most capable configuration reaches for a few external pieces (a container runtime for sandboxed execution, a C toolchain for grammars, the git CLI for writes); the docs say so plainly rather than overstate the fully-loaded story.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
