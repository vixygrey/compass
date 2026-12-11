<!-- markdownlint-disable MD013 -->

# ADR-0001: Hexward is a library and MCP server, not an agent harness

**Status:** Accepted (supersedes the full-harness design of commit `c0ba228`)

## Context

The first Hexward design was a complete agent harness: its own agent loop, provider adapters, terminal UI, reflex model, context firewall, sandbox, skills, and memory, across 78 capabilities and nine milestones.
A review found that this scope was multi-year for a small team, that the most capable agents are pairs of a model and its maker's harness, and that the established harnesses already cover the loop, sandboxing, permissions, compaction, skills, and memory.
The durable, differentiating parts of the design were the structural index, hash-validated editing, deterministic policy, and privacy controls, and none of them needs to own the agent loop.

## Decision

Hexward is a Rust library plus an MCP server, a CLI, and host hook adapters.
The agent host keeps the loop, the model, the conversation, the sandbox, memory, and skills.
Hexward provides grounding, safe editing, rules, privacy, and a record of what happened, and it makes them available to every host.

## Consequences

- Hexward is useful from its first milestone, inside tools developers already use.
- The scope drops from 78 capabilities to the set in the overview.
- Enforcement depends on the host's ability to route its native tools through Hexward (ADR-0007).
- Hexward cannot control what the host sends to its model; privacy controls apply to what Hexward serves (ADR-0008).
- The library can be embedded directly by Rust agents that want the same guarantees without MCP.
