<!-- markdownlint-disable MD013 -->

# ADR-0013: Hexward has a voice, and models never hear it

**Status:** Superseded by [ADR-0019](0019-witchy-voice.md)

## Context

Developer tools that people use all day are judged on feel as much as function.
A tool with a recognizable, pleasant voice is more memorable and more trusted, as long as the voice never gets in the way.
Model-facing output has different needs: every token costs money and attention.

## Decision

- All developer-facing text comes from one message catalogue, rendered in one of three voices: `crew` (the default: warm, crisp, lightly nautical), `plain` (the same facts, no theme), and `quiet` (only what needs attention).
- Every voice carries the same information. A voice changes wording and decoration, never content.
- Model-facing text (MCP tool results and descriptions, hook denial messages) uses a separate register: terse, structured, no theme, no jokes, always with a recovery hint when something fails.
- Every error has three parts: what happened, why, and what to do next.
- Decoration respects `NO_COLOR`, non-interactive terminals, `HEXWARD_REDUCED_MOTION`, and screen-reader mode, which selects `plain` and disables animation.
- The experience guide ([docs/experience.md](../experience.md)) is normative for tone, vocabulary, and surfaces.

## Consequences

- Personality is a first-class, tested part of the product, not decoration added later.
- A property test checks that all three voices render the same facts for every message.
