<!-- markdownlint-disable MD013 -->

# ADR-0019: Hexward has a witchy voice, and models never hear it

**Status:** Superseded by [ADR-0030](0030-full-occult-identity.md) (it superseded [ADR-0013](0013-voice-and-personality.md))

## Context

ADR-0013 gave the project a lightly nautical voice to match the name Compass.
With the rename to Hexward (ADR-0018), the maintainer chose a witchy personality instead, deliberately and in full knowledge that some people will not like it.
The project values being itself over appealing to everyone, and the bet is that a good enough tool earns its audience.

The reasons for having a voice at all are unchanged: tools people use all day are judged on feel, and a recognizable voice is memorable as long as it never gets in the way.
The reasons for keeping models away from the voice are also unchanged: every model-facing token costs money and attention.

## Decision

- All developer-facing text comes from one message catalogue, rendered in one of three voices:
  - `familiar` (the default): warm, watchful, precise, and witchy;
  - `plain`: the same facts, no theme;
  - `quiet`: only what needs attention.
- Every voice carries the same information. A voice changes wording and decoration, never content.
- Model-facing text (MCP tool results and descriptions, hook denial messages) uses a separate register: terse, structured, no theme, no jokes, always with a recovery hint when something fails.
- Identifiers are plain. Configuration keys, MCP tool names, JSON fields, error codes, and component names never use themed words.
- Themed words appear in the `familiar` voice, in command names, in the mark, and in theme names. Every themed command has a plain alias, and help text gives the plain meaning.
- The vocabulary is ward (a rule or protection), sight (status), tracing (indexing), seal (an undo point), grimoire (the logbook), scry (the live view), coven (several agents in one repository), casting the circle (setup), and circle closed (idle exit). The experience guide holds the full list.
- The mark is a hexagon (`⬡`). The themes are `yozakura` (default), `higanbana`, `carmilla`, `bone` (high contrast), and `mono`.
- The milestones are named Salt (M0), Ward (M1), Veil (M2), Augury (M3), Coven (M4), and Bloom (M5).
- Every error has three parts: what happened, why, and what to do next.
- Decoration respects `NO_COLOR`, non-interactive terminals, `HEXWARD_REDUCED_MOTION`, and screen-reader mode, which selects `plain` and disables animation.
- The experience guide ([docs/experience.md](../experience.md)) is normative for tone, vocabulary, and surfaces.
- Existing documents replace the nautical vocabulary editorially; "waypoint" becomes "undo point" in plain text and "seal" in the `familiar` voice.

## Consequences

- Personality remains a first-class, tested part of the product.
- A property test checks that all three voices render the same facts for every message, and another checks that model-facing text contains no themed words.
- Developers who dislike the theme can choose `plain` or `quiet` and lose no information.
- The project accepts that some people will pass on Hexward because of its voice.
