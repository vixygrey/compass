<!-- markdownlint-disable MD013 -->

# ADR-0030: Hexward commits fully to an occult identity, everywhere a person reads

**Status:** Accepted (supersedes [ADR-0019](0019-witchy-voice.md)); amended by [ADR-0031](0031-plain-where-it-matters.md)
**Refs:** [issue #20](https://github.com/vixygrey/hexward-mcp/issues/20)

## Context

ADR-0019 gave Hexward a lightly witchy voice: a few themed words, three voices, and a few themed command names.
The maintainer wants the whole project to commit to an occult, witchy identity: the CLI, the voice, the visuals, the releases, the documents, and the community.
That is a choice about who the project is, made knowing that some people will pass on it.

Two things are not matters of taste, and this decision keeps them:

- The model pays for every token it reads, and themed words in tool results make it guess at meanings. Model-facing text stays plain, as in ADR-0019.
- People search for, script against, and link to identifiers. Renaming them breaks tools, links, and muscle memory, and gains nothing a display name cannot give.

## Decision

### What stays plain

- **Model-facing text:** MCP tool names, tool descriptions, tool results, hook messages, and secret tokens (`⟦secret:TAG:N⟧`, ADR-0024). Property 22 keeps checking this.
- **Identifiers:**
  - configuration keys and file and directory names (`hexward.toml`, `.hexward/`);
  - JSON fields and error codes, component names, crate names;
  - requirement, property, task, capability, and ADR ids and file paths.
- **Protocol and integration commands:** `hexward mcp`, `hexward hook`, `hexward daemon`, and `hexward evidence export`, which other programs call.
- **The `plain` and `quiet` voices,** and screen-reader mode, which selects `plain`.

### Lexicon

Every themed word has a plain alias, and help text shows both.

| Plain | Themed |
| :--- | :--- |
| rule | ward |
| policy pack | tome |
| project configuration | the pact |
| approval | oath |
| confirmation code | true name |
| secret token, as the developer sees it | veil |
| local-only file | forbidden file |
| undo point | seal |
| undo | unbinding |
| codemod | transmutation |
| impact analysis | divination |
| the index / indexing | the tapestry / weaving (replaces "tracing") |
| the daemon | your familiar |
| startup scan | waking |
| logbook | grimoire |
| live view | scry |
| status | sight |
| several agents in one repository | coven |
| setup | casting the circle |
| idle exit | the candles gutter |

### Commands

Themed names are primary in help and documentation, and every plain name keeps working as an alias, so existing references stay correct.

| Primary | Plain alias |
| :--- | :--- |
| `hexward cast` | `init` |
| `hexward sight` | `status` |
| `hexward commune` | `doctor` |
| `hexward pact explain` | `config explain` |
| `hexward wards check` | `rules check` |
| `hexward bind` | `approve` |
| `hexward banish` | `deny` |
| `hexward unbind` | `undo` |
| `hexward anoint` | `trust` |
| `hexward grimoire` | `logbook`, `audit` |
| `hexward scry` | `watch` |
| `hexward reading` | `recap` |
| `hexward almanac` | `stats` |
| `hexward tome add`, `list`, `show` | `pack add`, `list`, `show` |

Commands without a fitting word (`review`, `coverage import`) and the protocol commands keep their plain names.

### Voices

- `familiar` (the default) becomes openly witchy. Examples, with the same facts as `plain`:
  - init: `The circle is cast. Your familiar is bound to ~/src/billing-api.`
  - ward held: `⛧ The ward held. no-unsafe-in-network turned the agent back at src/network/tcp.rs. Nothing crossed.`
  - stale edit: `The agent reached for a line that changed after it last looked. Your words are safe; it has been told to look again.`
  - idle exit: `The candles gutter. (Daemon stopped after 10 idle minutes.)`
- A fourth voice, `ritual`, is maximally theatrical for people who want it. It carries the same facts as every other voice; Property 23 covers it.
- `plain` and `quiet` are unchanged.

### Visuals

- **Mark:** a unicursal hexagram sigil inside a hexagon, with a crescent at its heart, for the README and the GitHub social preview ([assets/sigil.svg](../assets/sigil.svg)); `⬡` in the terminal. The unicursal form is the occult hexagram and is not mistaken for a religious symbol.
- **Glyphs** come only from blocks that common terminal fonts cover, each with an ASCII fallback:

  | Meaning | Glyph | Fallback |
  | :--- | :--- | :--- |
  | done | `✓` | `ok` |
  | caught | `⚠` | `!` |
  | ward held | `⛧` | `#` |
  | waiting for an oath | `☽` | `~` |
  | unbinding | `↶` | `<` |
  | transmutation | `☿` | `*` |
  | failed | `✗` | `x` |

  Alchemical symbols (U+1F700 and up) appear only in images, never in terminal output, because many terminal fonts lack them.
- **Spinner:** moon phases, `◐ ◓ ◑ ◒`, with the existing rules: only after 300ms, never on non-interactive output, never with reduced motion.
- **Themes,** each with light and dark variants:
  - existing: `yozakura` (default), `higanbana`, `carmilla`, `bone` (high contrast), `mono`;
  - new: `belladonna` (deep violet), `bloodmoon` (black and red), `nosferatu` (silent-film greyscale).
- **Recaps are tarot cards.** The card is chosen deterministically from the session's facts, never at random, so recaps stay reproducible (ADR-0011):

  | Card | When |
  | :--- | :--- |
  | Death | a deletion was approved |
  | The Tower | a ward held and verification failed during the session |
  | Judgement | the session unbound at least one seal |
  | The Hermit | the session only read, and applied no change set |
  | The Moon | verification is still failing at the end |
  | Strength | at least one stale edit or ward was caught, and the session ended green |
  | The Star | every verification run passed, or none ran, and nothing was caught |
  | Temperance | any other session |

  The first matching row wins, and the last row matches everything, so every session gets exactly one card. Each card has a fixed closing line in each voice; `plain` names the outcome instead of the card.

### Wording on safety surfaces

ADR-0019's experience guide banned humor in errors and approvals.
That changes: themed words are allowed there, but the plain action and every fact come first, and key hints always use plain verbs (`[y] approve  [n] deny`).
An approval never hides what it would change behind a theme.

### Project trappings

- **Releases are named for sabbats:**
  - v0.1 *Samhain*, v0.2 *Yule*, v0.3 *Imbolc* (MVP);
  - v0.4 *Ostara*, v0.5 *Beltane*, v1.0 *Litha* (MLP).

  The milestone names Salt, Ward, Veil, Augury, Coven, and Bloom stay.
- **Document titles change; paths and ids do not:**
  - decision records are titled *Pacts*;
  - the experience guide is *The Book of Shadows*;
  - the threat model is *The Bestiary*, with each threat written as a creature and the ward against it.
- **Community:**
  - the Code of Conduct is framed as *The Rede*, with the substance of the Contributor Covenant;
  - issue templates are *Omen* (bug) and *Petition* (feature);
  - labels carry themed prefixes (`omen:`, `ritual:`, `hex:`);
  - contributors are the coven.
- **Easter eggs:** on a full moon (computed locally from the date) and on Samhain, the spinner and recap closing lines change. They never appear in `plain`, `quiet`, `NO_COLOR`, or screen-reader mode, and never in model-facing text.

## Consequences

- Hexward reads as unmistakably itself, and some people will pass on it; the project accepts that.
- Nothing that a model, a script, or a link depends on changes, so the tool stays as clear, searchable, and scriptable as before.
- Every command gains an alias table, which help and shell completions must show.
- The message catalogue grows a fourth voice and a tarot table, and Property 23 covers four voices instead of three.
- The derived documents (experience guide, glossary, README, VISION, AGENTS.md, overview, roadmap, threat model, decision index, requirements, design, and tasks) change in the same pull request that accepts this record.
