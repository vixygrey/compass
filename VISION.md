<!-- markdownlint-disable MD013 -->

# Compass Vision

**Give your agent its bearings.**

## The North Star

Compass exists to keep an AI coding agent grounded in the real state of a codebase.

Today's frontier models reason well but work against a codebase indirectly: they can invent function names that do not exist, spend context on boilerplate, and edit files without checking that their view of those files is current. Compass sits between the model's reasoning and the developer's code as a fast local layer and a structural source of truth, so the agent works from what the repository actually contains rather than from a guess. It does not make the model smarter; it narrows the space in which the model can be wrong.

Everything in this project moves toward one goal:

> **Make AI-human collaboration on real code fast, safe, and grounded in the true state of the system, for developers in any language.**

## What We Believe

- **The harness matters, not just the model.** Compass's value should come from architecture rather than from any single model, and it should hold whether it is backed by a frontier model, a local small model, or no reflex layer at all. This is a bet with a clear risk: a harness helps most where the model is weakest, and frontier labs are steadily closing those gaps with larger context windows, native tool use, and built-in retrieval. The wager is that determinism, privacy, and local speed stay useful as models improve. If they do not, that value erodes, and it is better to find out early than to assume otherwise.
- **Code is structured data, not a bag of text.** An agent should query a codebase the way a database is queried, not read it one file at a time and hope to remember. Structural grounding is how we remove one common class of hallucination: symbol-existence errors, where the agent invents a function, type, or variable that is not in the repo. It does not address logic errors or plausible-but-wrong behavior, and we should not claim it does.
- **Rigor belongs in the Rust core, not in a prompt.** Safety, validation, and file integrity should be deterministic and hard-coded, so they hold regardless of which model is driving. A guarantee written in code is one a prompt cannot talk its way around.
- **Local speed is worth designing for.** Routing, triage, and safety gates run many times per task, so keeping the routine ones on the local machine avoids a cloud round-trip the developer would otherwise wait on. The target is fast enough to stay out of the way; the actual latency is a measured number, not a promise (see the overview's benchmark gates).
- **Prevention over cleanup, where it is feasible.** The aim is to catch a class of problems (technical debt, duplicate dependencies, stack drift) before code lands rather than refactoring after. This applies to problems that are mechanically checkable; it does not extend to catching every design mistake up front.
- **Privacy is the default.** The codebase stays on the developer's machine, and nothing leaves it unless they opt in, at which point the egress is redacted and minimized. The goal is that a developer can use Compass on proprietary code without routing that code through a cloud. Redaction is best-effort pattern matching, not a guarantee against every leak, so the strong guarantee is the local-only default, not the opt-in path.
- **The agent's own skills and memory are typed data too, and they should know when they are out of date.** If code is a queryable graph, the rules the agent follows and the things it remembers about the project belong in that graph, not in prose it re-reads and cannot check. Compass stores compiled skills and repo memory as typed rows in the same local database as the code index, split into a user-global file for universal skills and a per-repo file for everything about one project, so a memory about a function can point at the function and be marked stale when the function changes. Skill safety checks run in the Rust core before an action, and can only make the harness stricter. An optional offline pass, in a separate analytical engine kept out of the default build, can learn from recorded sessions and propose improvements for a human to accept. The bet has two parts with different risk: the deterministic skill and guardrail half is durable, and the memory-recall half could be eroded if frontier models gain native long-term memory. The design also adds tokens and reflex-judged decisions, and counts them rather than assuming the savings win.
- **Built in Rust, and language-agnostic.** The grounding core (repository mapping, symbol grounding, folded views, hash-validated editing, search) ships as a single self-contained binary and works across languages via Tree-Sitter, the same parsing library editors and other tools use. The fully-capable configuration reaches for a few external pieces (a container runtime for sandboxed execution, a C toolchain for compiling grammars, the git CLI for writes), plus two optional C++ components that are off by default (`llama-cpp-rs` for faster local inference, and DuckDB for offline skill and memory consolidation). The overview's single-binary reconciliation is the full list. The single-binary description is exact for the core and approximate for the loaded setup, and the docs mark which is which rather than let the tidy version stand for the whole.

## The Three Layers

Compass is organized around a simple division of labor that every feature should reinforce:

- **Reflex:** fast, local triage, routing, context pruning, and safety gating. These are first-pass decisions, not final judgments; anything requiring real judgment escalates to the reasoning layer.
- **Reasoning:** the model handles the complex logic, fed only the context it needs rather than the whole repository.
- **Rigor:** the Rust core executes, compiles, and writes with sandbox isolation, transactional file integrity, and a structural source of truth the agent is checked against.

## How We Judge Our Work

A change is aligned with the vision if it moves the agent along at least one of these axes without regressing the others:

- **Faster** on routine decisions, by keeping them local instead of waiting on the cloud.
- **More grounded** in the actual state of the code, with fewer guesses.
- **Safer** by default, catching dangerous or drifting actions before they land.
- **Leaner** to run and reason within, accounting for both context and cost (including the cost the harness itself adds, not only what it saves).
- **More portable**, working across languages, models, and project stages.
- **More grounded over time**, because what the agent remembers about the code is checked against the code and discarded when it stops being true.

A feature that advances none of these, or that buys one at the expense of another, does not belong in Compass.

## The Outcome We Want

A developer points Compass at a project, greenfield or mature, and works with an agent that can look up where things are instead of guessing, is held to the rules the developer set, and catches a class of its own mistakes (broken symbols, failed compiles, stale-file edits) before they reach the developer. The intended feeling is less friction and less second-guessing of the agent's output, not that the agent has understood the code in any deep sense.

This is a direction, not a finished product. Nothing here is built yet, and the work is sequenced so that a useful, grounded edit loop arrives early (the first few milestones in the overview) rather than only when the full picture is complete. The overview is the honest ledger of what is planned, what is committed, and what is still an open question; this document is only the why behind it.
