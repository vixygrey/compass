<!-- markdownlint-disable MD013 -->

# ADR-0011: Compass never calls a model

**Status:** Accepted

## Context

The original design included a local "reflex" model for routing, triage, and scoring, plus reasoning-model calls for audits and summaries.
Each added latency, cost, model weights to manage, and a way to be wrong, and the host agent already has a capable model.

## Decision

Compass contains no model client and no inference code.
Every decision Compass makes is deterministic.
Where judgment is needed (is this change what was asked for, is this summary good), Compass supplies structured facts and leaves the judgment to the host's model or the developer.

## Consequences

- No model weights, API keys, or network access are ever needed.
- Every output is reproducible and testable with property tests.
- Features that need judgment are expressed as facts the agent can reason over (impact, review, diagnostics).
