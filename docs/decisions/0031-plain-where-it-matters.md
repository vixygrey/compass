<!-- markdownlint-disable MD013 -->

# ADR-0031: Hexward keeps plain names where people act, install, and filter

**Status:** Accepted (amends [ADR-0030](0030-full-occult-identity.md))
**Refs:** [issue #30](https://github.com/vixygrey/hexward-mcp/issues/30)

## Context

ADR-0030 committed Hexward to a full occult identity.
It made the themed command names primary, gave the labels themed prefixes, and allowed themed words in errors and approvals after the plain facts.

The maintainer's verification runtime is being renamed to Malefica, with a tribunal theme ([Malefica ADR-0024](https://github.com/vixygrey/truenorth-mcp/blob/main/specs/adr/0024-malefica-identity.md)).
The two tools are meant to run side by side in the same projects ([ADR-0017](0017-compass-and-truenorth-boundary.md)).
The maintainer wants the two projects to follow one set of identity rules, so a person who knows one knows how the other behaves.

Malefica's rules are slightly more conservative than ADR-0030 in three places.
This record brings Hexward in line with them.
Everything else in ADR-0030 stands: the lexicon, the voices, the glyphs, the themes, the tarot readings, the sabbat release names, the document titles, The Rede, and the easter eggs.

## Decision

### Plain command names are primary

Plain names are primary in help text, in shell completions, and in every document.
Themed names stay as aliases and work exactly as before.
Install and setup instructions use only the plain name, because people copy them from registries and host documentation.

| Primary | Themed alias |
| :--- | :--- |
| `hexward init` | `cast` |
| `hexward status` | `sight` |
| `hexward doctor` | `commune` |
| `hexward config explain` | `pact explain` |
| `hexward rules check` | `wards check` |
| `hexward approve` | `bind` |
| `hexward deny` | `banish` |
| `hexward undo` | `unbind` |
| `hexward trust` | `anoint` |
| `hexward logbook` | `grimoire`, `audit` |
| `hexward watch` | `scry` |
| `hexward recap` | `reading` |
| `hexward stats` | `almanac` |
| `hexward pack add`, `list`, `show` | `tome add`, `list`, `show` |

The protocol commands (`mcp`, `hook`, `daemon`, `evidence export`) have no themed alias, as before.
The views keep their themed names in prose: the scrying glass is still what `hexward watch` shows.

### Labels are plain

Labels use the GitHub default names and plain project names.

| Before | After |
| :--- | :--- |
| `omen:bug` | `bug` |
| `petition:feature` | `enhancement` |
| `ritual:docs` | `documentation` |
| `ritual:build` | `build` |
| `ritual:ci` | `ci` |
| `hex:accessibility` | `accessibility` |
| `hex:banished` | `wontfix` |
| `hex:duplicate` | `duplicate` |
| `hex:invalid` | `invalid` |
| `hex:question` | `question` |
| `hex:adr` | `adr` |
| `hex:spec` | `spec` |

The issue templates keep their names, Omen and Petition.

### Text that asks a person to act is plain in every voice

Errors, approval prompts, protected-path notices, and secret-handling notices contain no themed word in any voice.
The glyphs stay, because each has an ASCII fallback and carries no meaning that the text does not also state.
The theme stays everywhere a person is informed rather than asked: status, the feed, a catch after it is resolved ("The ward held"), readings, idle messages, and the seasonal touches.

The approval card changes its first line and the label of its reason, and keeps everything else:

```text
☽ approval needed: approve this change?            session claude-2
  delete  src/legacy/old_billing.rs   (214 lines, unchanged for 2 years)
  why     rule "deletes-need-approval"
  impact  3 references, all inside src/legacy/        [M3+]
  true name  K7Q2XR   (for `hexward approve`; never shown to the agent)
  [y] approve   [n] deny   [d] diff   [r] review       expires in 15:00
```

The true name keeps its themed label, because it is a value the person reads, not an instruction.

The daemon-conflict error changes its first line, and its `next` command takes the plain name:

```text
✗ Can't start the Hexward daemon: another daemon is already running for this repository
  why   .hexward/daemon.lock is held by process 48211, which is still running
  next  hexward status        (see what that daemon is doing)
        hexward daemon stop   (stop it)
```

### Shared rules

AGENTS.md gains an Identity rules section that states the rules Hexward shares with Malefica.
Malefica's `CONVENTIONS.md` carries the same rule text.
A change to those rules is made in both repositories together.

## Consequences

- Hexward and Malefica follow one set of identity rules, written in both repositories.
- The themed commands still work, so nothing a person has typed or scripted breaks.
- The familiar and ritual voices lose their theme in errors and approvals, which are the moments a developer most needs to read quickly.
- Existing issues keep their labels through the rename, because GitHub renames a label in place.
- Every document that names a command leads with the plain name, so the derived documents change in the same pull request that accepts this record:
  - the README and VISION;
  - The Book of Shadows (sections 1, 2, 4, 6, and 9);
  - the glossary, the overview, the roadmap, the threat model, and the open questions;
  - the requirements, the design, and the tasks;
  - AGENTS.md, CONTRIBUTING.md, the issue templates' labels, and the decision index.
- Command names in the store's error text take their plain names, because those errors tell the developer what to run.
