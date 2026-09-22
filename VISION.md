<!-- markdownlint-disable MD013 -->

# Compass Vision

**Give your agent its bearings.**

## The North Star

Compass exists to give AI agents the reflexes of a senior engineer.

Today's frontier models can reason, but they are slow, expensive, and disconnected from the reality of a codebase. They guess at function names, drown in boilerplate, wander down rabbit holes, and overwrite files with hope rather than certainty. Compass closes that gap. It is the reflex layer and the source of truth that sits between the model's reasoning and the developer's code, so the agent moves fast, stays grounded, and never acts blindly.

Everything in this project moves toward one goal:

> **Make AI-human collaboration on real code fast, safe, and grounded in the true state of the system, for developers in any language.**

## What We Believe

- **The harness is the operating system; the model is only the CPU.** Our edge comes from architecture, not from any single model. Compass must be valuable whether it is backed by a frontier model, a local small model, or none of the reflex layer at all. We name the risk in this bet plainly: the harness matters most when models are weakest, and frontier labs are training that weakness away. Our wager is that determinism, privacy, and local speed stay valuable as models improve. If they do not, our edge erodes, and we would rather see that early than pretend it away.
- **Code is structured data, not a bag of text.** An agent should query a codebase the way a database is queried, not read it one file at a time and hope to remember. Structural grounding is how we remove one common class of hallucination: symbol-existence errors, where the agent invents a function, type, or variable that is not in the repo. It does not address logic errors or plausible-but-wrong behavior, and we should not claim it does.
- **Rigor belongs in the Rust core, not in a prompt.** Safety, validation, and file integrity must be deterministic and hard-coded, so they hold no matter which model is driving.
- **Speed is a feature of trust.** Near-instant triage, routing, and safety gates let a developer stay in flow. Latency erodes the collaboration; instinct-speed reactions preserve it.
- **Prevention over cleanup.** We stop technical debt, dependency bloat, and drift before code is written, rather than refactoring mistakes after the fact.
- **Privacy is the default, not a setting.** The codebase stays on the developer's machine; nothing leaves it unless they explicitly opt in, and even then only the minimum, redacted. A developer should be able to trust Compass with proprietary code without trusting a cloud.
- **Built in Rust, built for everyone.** Compass is invisible infrastructure: a single fast binary that starts instantly, respects any language, and sits quietly until needed. This holds exactly for the grounding core; the most capable configuration still reaches for a few external pieces (a container runtime for sandboxed execution, a C toolchain for grammars, the git CLI for writes), and we say so plainly rather than let the single-binary ideal overstate the fully-loaded reality.

## The Three Layers

Compass is organized around a simple division of labor that every feature should reinforce:

- **Reflex (fast):** triage, routing, context pruning, and safety at the speed of local code.
- **Reasoning (deep):** the model handles complex logic and creative problem solving, fed only the context it needs.
- **Rigor (certain):** the Rust core executes, compiles, and writes with strong isolation, transactional integrity, and a verifiable source of truth.

## How We Judge Our Work

A change is aligned with the vision if it makes the agent one or more of:

- **Faster** to react, without waiting on the cloud for routine decisions.
- **More grounded** in the actual state of the code, with fewer guesses.
- **Safer** by default, blocking dangerous or drifting actions before they land.
- **Leaner** to run and reason within, protecting both context and cost.
- **More universal**, working across languages, models, and project stages.

If a proposed feature does not advance at least one of these and compromises none, it does not belong in Compass.

## The Outcome We Want

A developer points Compass at a project, greenfield or mature, and works with an agent that already knows where things are, refuses to break the rules they set, corrects its own mistakes before they surface, and reaches feature-complete faster because early decisions were sound. To the developer, it feels like the agent simply understands their code.

That is true north. Everything we build should point to it.
