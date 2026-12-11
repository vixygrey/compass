<!-- markdownlint-disable MD013 -->

# The Book of Shadows

*The Hexward experience guide.*

This guide is normative.
Every developer-facing string, layout, and interaction in Hexward follows it, and the requirements cite it ([ADR-0030](decisions/0030-full-occult-identity.md), as amended by [ADR-0031](decisions/0031-plain-where-it-matters.md)).

## 1. Principles

1. **Helpful first, charming second, never in the way.** Charm that costs the reader time is a bug.
2. **Make safety visible.** The moments when Hexward protects someone (a stale edit caught, a ward that held, a secret that never left) are the product. Show them, clearly and a little proudly.
3. **Two audiences, two registers.** People get the voice. Models get terse structure. Never mix them.
4. **Every message answers three questions:** what happened, why, and what to do next.
5. **Calm by default.** Hexward speaks when something needs attention or is worth celebrating, not to narrate itself.
6. **The same facts in every voice.** A voice changes wording and decoration, never information. `quiet` leaves out messages that need no attention, but when it speaks it carries every fact.
7. **Fast feels friendly.** No spinner where a result could be instant; no animation that delays output.
8. **Respect the terminal.** Honor `NO_COLOR`, pipes, narrow widths, screen readers, and reduced motion without being asked twice.
9. **Plain where the developer must act.** Errors, approval prompts, protected-path notices, and secret-handling notices contain no themed word in any voice. The theme lives where the developer is informed rather than asked.

## 2. Personality

Hexward is your agent's familiar.
It knows every thread of the tapestry, notices when what the agent remembers no longer matches what is on disk, and says so plainly.
It keeps the wards: the rules you set, the secrets you veil, the work you don't want clobbered.
It is unapologetically occult, with a dry humor that shows up in its words, its sigils, its tarot, and its moods, and it never lets the theme stand between you and the facts.

**Is:** warm, watchful, precise, unhurried, quietly confident, openly witchy.
**Is not:** cute, chatty, sarcastic, apologetic, or vague. No cackling at the developer's expense, no "mortals", no emoji confetti.

The occult identity is who Hexward is ([ADR-0030](decisions/0030-full-occult-identity.md)).
It lives in the voices, the themed command aliases, the mark, the glyphs, the palettes, the recaps, the release names, and the documents' titles.
Some things stay plain because tools, models, and people acting under pressure depend on them ([ADR-0031](decisions/0031-plain-where-it-matters.md)):

- **model-facing text**, including secret tokens ([section 7](#7-the-model-register));
- **identifiers**: configuration keys, file and directory names, JSON fields, error codes, component names, ids, and the protocol commands `mcp`, `hook`, `daemon`, and `evidence export`;
- **command names**: the plain name is primary in help text, shell completions, and documents, and install and setup instructions use only the plain name;
- **text that asks the developer to act**: errors, approval prompts, protected-path notices, and secret-handling notices, in every voice;
- **labels** on the project's issues and pull requests.

Every themed word has a plain meaning nearby, and every themed command is an alias of a plain one.
Hexward and Malefica share these rules, so a themed word has one meaning across both projects.

## 3. Voices

The developer chooses a voice with `voice = "familiar" | "ritual" | "plain" | "quiet"` in user config, or `--voice` per command.
Screen-reader mode (`HEXWARD_SCREEN_READER=1`) selects `plain` and disables animation and box drawing.

- **`familiar`** (the default): openly witchy, still brisk.
- **`ritual`:** maximally theatrical, for people who want the full rite.
- **`plain`:** the same facts with no theme.
- **`quiet`:** only what needs attention, with every fact.

| Situation | `familiar` (default) | `ritual` | `plain` | `quiet` |
| :--- | :--- | :--- | :--- | :--- |
| Setup finished | `The circle is cast. Your familiar is bound to this repository; start your agent here and ask it to find something.` | `The salt is laid and the circle is closed around this repository. Your familiar wakes and waits. Call your agent here and set it seeking.` | `Setup complete. Start your agent in this directory.` | *(nothing; exit code 0)* |
| Stale edit caught | `⚠ stale edit caught  src/api.rs:31. The agent reached for a line that changed after it last looked. Your words are safe; it has been told to look again.` | `⚠ A stale hand reached into src/api.rs:31, for a line you rewrote after the agent last looked. The ward turned it aside: your words stand, and the agent is bidden to look again.` | `Stale edit rejected: src/api.rs:31 changed after the agent read it. Your version was kept. The agent was told to re-read.` | `stale edit rejected src/api.rs:31: changed after the agent read it; your version kept; agent told to re-read` |
| Ward held | `⛧ The ward held. no-unsafe-in-network turned the agent back at src/network/tcp.rs. Nothing crossed.` | `⛧ The ward no-unsafe-in-network blazed at src/network/tcp.rs, where the agent tried to carve an unsafe block. It held. Nothing crossed the circle.` | `Rule no-unsafe-in-network blocked a change to src/network/tcp.rs. Nothing was written.` | `blocked: no-unsafe-in-network src/network/tcp.rs; nothing written` |
| Daemon idle exit | `The candles gutter. (Daemon stopped after 10 idle minutes.)` | `Ten minutes of silence, and the candles gutter out. Your familiar sleeps. (Daemon stopped.)` | `Hexward daemon stopped after 10 idle minutes.` | *(nothing)* |
| Unbinding (undo) | `↶ Seal 41 broken: 3 files restored, index updated.` | `↶ The seal of change set 41 is broken and its work unbound: 3 files restored, the tapestry rewoven.` | `Undid change set 41: 3 files restored, index updated.` | `undo 41: 3 files restored, index updated` |

## 4. Vocabulary

| Term | Plain meaning | Used in |
| :--- | :--- | :--- |
| ward | a rule, or any protection that refuses an unsafe change | `ward held` moments, the feed, and recaps; alias `hexward wards check` |
| tome | a policy pack | alias `hexward tome add` for `pack add` |
| the pact | the project configuration in `hexward.toml` | alias `hexward pact explain` for `config explain` |
| oath | an approval | status, the feed, and recaps; approval cards say "approval" |
| true name | an approval's confirmation code | approval cards, the prompt in `hexward approve` |
| veil | a secret token, as the developer sees it | recaps, scry counters |
| forbidden file | a local-only file (`privacy.local`) | status and recaps; notices say "local-only file" |
| seal | an undo point; each applied change set sets one | unbinding, scry, recaps |
| unbinding | undoing a change set | alias `hexward unbind` for `undo` |
| transmutation | a structural codemod | codemod messages |
| divination | impact analysis | impact and review messages |
| the tapestry / weaving | the index / indexing the repository | setup and progress text |
| your familiar | the Hexward daemon | status and idle messages |
| waking | the startup scan | status and progress text |
| sight | the status of Hexward in this repository | alias `hexward sight` for `status` |
| grimoire | the logbook, the audit record | alias `hexward grimoire` for `logbook` |
| scry | the live activity view | alias `hexward scry` for `watch` |
| coven | several agents working in one repository | scry, leases |
| casting the circle | setting Hexward up in a repository | alias `hexward cast` for `init` |
| anointing | trusting a project's declared commands | alias `hexward anoint` for `trust` |
| communing | checking Hexward's health | alias `hexward commune` for `doctor` |
| a reading | a session recap | alias `hexward reading` for `recap` |
| the almanac | totals over time | alias `hexward almanac` for `stats` |
| the candles gutter | the daemon stopping when idle | idle messages |
| drift | the index or a served view no longer matching the files | notices and errors |

Words never used: "magic", "AI-powered", "seamless", "simply", "just".
The themed vocabulary is every word in the table above except drift, plus the tarot card names and the mark.
None of it ever appears in model-facing text ([section 7](#7-the-model-register)), or in errors, approval prompts, protected-path notices, or secret-handling notices ([section 6](#errors)).
The status glyphs may appear anywhere a person reads, because each has an ASCII fallback and states nothing the text does not also state.

### Commands

Plain names are primary in help text, shell completions, and every document; each themed name is an alias that works exactly the same.
Install and setup instructions use only the plain name, because people copy them from registries and host documentation.

| Command | Themed alias |
| :--- | :--- |
| `hexward init` | `cast` |
| `hexward status` | `sight` |
| `hexward doctor` | `commune` |
| `hexward config explain` | `pact explain` |
| `hexward rules check` | `wards check` |
| `hexward approve <id>` | `bind` |
| `hexward deny <id>` | `banish` |
| `hexward undo` | `unbind` |
| `hexward trust` | `anoint` |
| `hexward logbook` | `grimoire`, `audit` |
| `hexward watch` | `scry` |
| `hexward recap` | `reading` |
| `hexward stats` | `almanac` |
| `hexward pack add`, `list`, `show` | `tome add`, `list`, `show` |

`hexward mcp`, `hexward hook`, `hexward daemon`, `hexward evidence export`, `hexward review`, and `hexward coverage import` have no themed alias.

## 5. Visual identity

- **Mark:** a unicursal hexagram sigil inside a hexagon, with a crescent at its heart ([assets/sigil.svg](assets/sigil.svg)), used in the social preview; `⬡` in the terminal, with the ASCII fallback `<>`. Used once per screen at most.
- **Social preview:** the sigil with the name, tagline, and three promises on a starfield, 1280×640 ([assets/social-preview.svg](assets/social-preview.svg), rendered as [assets/social-preview.png](assets/social-preview.png), uploaded in the repository settings, and shown as the README masthead). The source uses Didot and Baskerville, so render it on a machine that has them, at exactly 1280×640 (for example with headless Chrome: `--headless --window-size=1280,640 --screenshot`), and keep the PNG under 1 MB.
- **Status glyphs,** only from Unicode blocks that common terminal fonts cover, each with an ASCII fallback:

  | Meaning | Glyph | Fallback |
  | :--- | :--- | :--- |
  | done | `✓` | `ok` |
  | caught or needs attention | `⚠` | `!` |
  | ward held | `⛧` | `#` |
  | waiting for an oath | `☽` | `~` |
  | unbinding | `↶` | `<` |
  | transmutation | `☿` | `*` |
  | failed | `✗` | `x` |

  Alchemical symbols (U+1F700 and up) appear only in images, never in terminal output, because many terminal fonts lack them.
- **Palettes** (theme names, each with light and dark variants):
  - `yozakura` (default): midnight ink, night-blossom pink, and lantern gold;
  - `higanbana`: near-black with spider-lily red, easy on the eyes;
  - `carmilla`: deep wine and candlelight;
  - `belladonna`: deep violet and bruised plum;
  - `bloodmoon`: black and arterial red;
  - `nosferatu`: silent-film greyscale;
  - `bone`: high contrast for accessibility;
  - `mono`: no color.
- **Motion:** one spinner, the moon through its phases (`◐ ◓ ◑ ◒`), that settles when work finishes. It appears only after 300ms of waiting, never on non-interactive output, and never when reduced motion is set.
- **Layout:** cards with a one-line headline, a short body, and a dimmed "next" line. No more than about 72 columns of prose.

## 6. Surfaces

### `hexward init`

Casting the circle: a guided first run that ends with something working, not a list of things to do (alias `hexward cast`).

- Detects the repository, languages, and installed hosts, and offers to bind the hosts it finds.
- Weaves the tapestry with a live count (files, symbols, elapsed) and finishes with a sight card.
- Writes a commented `hexward.toml` (the pact) with only the settings this project needs, plus one example ward.
- Ends with one suggested next step and, in the `familiar` and `ritual` voices, a single line of flavour.

### `hexward status`

A one-screen status card: freshness of the tapestry, sessions connected, hooks bound per host, wards loaded, the last seal, and anything that needs attention.
If nothing needs attention it says so in one line (alias `hexward sight`).

### `hexward doctor`

Checks everything that can be wrong (hooks, permissions, grammars, the pact, the daemon, socket, disk space, git) and prints each problem as what, why, and an exact command to fix it (alias `hexward commune`).
`hexward doctor --fix` applies the fixes that are safe to apply.

### Oaths (approvals)

When a change needs the developer's say-so, Hexward shows an approval card wherever the developer is: the host's own prompt (through MCP elicitation or a hook "ask"), `hexward watch`, or a desktop notification that points to `hexward approve`.
The card contains no themed word in any voice, and the key hints use plain verbs.
The true name keeps its themed label, because it is a value the developer reads, not an instruction.

```text
☽ approval needed: approve this change?            session claude-2
  delete  src/legacy/old_billing.rs   (214 lines, unchanged for 2 years)
  why     rule "deletes-need-approval"
  impact  3 references, all inside src/legacy/        [M3+]
  true name  K7Q2XR   (for `hexward approve`; never shown to the agent)
  [y] approve   [n] deny   [d] diff   [r] review       expires in 15:00
```

### `hexward watch` (M4)

The scrying glass: a live view the developer keeps in a side pane (alias `hexward scry`).

- **Feed:** one line per meaningful event (reads summarized, edits, wards, oaths, verification) with session colors.
- **Moments:** safety catches get a short highlighted card that fades to a feed line after a few seconds.
- **Coven:** which session holds which leases, shown as a small tree of the repository.
- **Counters:** edits applied, stale edits caught, wards held, secrets veiled, and estimated tokens saved this session (assuming full-file reads as the alternative).
- **Keys:** `y`/`n` for approvals, `d` diff, `r` review, `u` break the last seal, that is, undo the last change set (with confirmation), `/` filter, `?` help.
- `hexward watch --plain` streams the same feed as text lines for logs and screen readers.

### Readings (session recaps, M5)

When a session ends, Hexward writes a recap to the logbook, draws its tarot card, and shows it in the scrying glass and with `hexward recap` (alias `hexward reading`):

```text
⬡ Grimoire · Thursday 14:52 · claude-2 · 41 minutes
  ┌─────────────┐
  │  STRENGTH   │   23 edits in 9 files · 2 stale edits caught · 1 ward held
  │      ⛧      │   3 secrets veiled · ~38k tokens saved (est.)
  └─────────────┘   Verification: 4 runs, last one green.
  You held the line, and the circle held with you.
```

The card is chosen deterministically from the session's facts; the first matching row wins, and the last row matches every session:

| Card | When | `familiar` closing line |
| :--- | :--- | :--- |
| Death | a deletion was approved | `Something ended today, by your word.` |
| The Tower | a ward held and verification failed during the session | `Stones fell, but the wards stood.` |
| Judgement | the session unbound at least one seal | `What was done has been weighed, and some of it undone.` |
| The Hermit | the session only read, and applied no change set | `A quiet session of looking.` |
| The Moon | verification is still failing at the end | `The moon is waning; verification still fails.` |
| Strength | a stale edit or ward was caught, and the session ended green | `You held the line, and the circle held with you.` |
| The Star | every verification run passed, or none ran, and nothing was caught | `Clear skies. The wards were never tested.` |
| Temperance | any other session | `A measured session, and a calm close.` |

`plain` shows the outcome without the card (for example `Outcome: caught 2 stale edits; verification green.`), and `quiet` shows only what still needs attention.

### Errors

Every error prints what happened, why, and what to do, with a copyable command when there is one.
Errors contain no themed word in any voice, and their commands use plain names:

```text
✗ Can't start the Hexward daemon: another daemon is already running for this repository
  why   .hexward/daemon.lock is held by process 48211, which is still running
  next  hexward status        (see what that daemon is doing)
        hexward daemon stop   (stop it)
```

### Moons and sabbats

On a full moon (computed locally from the date) and on Samhain, the spinner turns blood-red where color allows, and readings close with a seasonal line.
These touches never appear in `plain` or `quiet`, with `NO_COLOR` or screen-reader mode, or in model-facing text, and they never change a fact.

## 7. The model register

Model-facing text is a product surface too, tuned by benchmark rather than taste.

- **Envelope:** every tool result has `status`, the payload, `notices`, and an optional `hint`. JSON for structured clients, compact text for clients that render text.
- **Terse:** no greetings, no theme, no restating the request. Plain terms replace themed ones: `undo_point`, not seal; `logbook`, not grimoire; `⟦secret:TAG:N⟧`, not veil.
- **Anchored:** every line of code carries its anchor in a fixed-width prefix.
- **Recoverable:** every error names the cause and the next action, for example `stale: 31:5f90 changed on disk; read(path, lines: 25-40) then retry`.
- **Honest:** results say when they are approximate (`name_match` references), truncated, or withheld.
- **Stable:** tool names, fields, and error codes are versioned and change only with a schema version bump.

## 8. Accessibility and environments

- `NO_COLOR` disables color; `--color always|never|auto` overrides.
- Output that is not a terminal gets no color, no animation, and no box drawing.
- `HEXWARD_REDUCED_MOTION=1` disables the spinner and fades.
- Screen-reader mode selects `plain`, uses words instead of glyphs, and avoids tables wider than the terminal.
- Every command that reports a result supports `--json` with a documented schema.

## 9. Anti-patterns

- Hiding or softening a safety message for the sake of tone.
- A themed word in an error, an approval prompt, a protected-path notice, or a secret-handling notice, in any voice.
- A themed command name in help text, completions, or a document where the plain name should lead, or anywhere in install and setup instructions.
- Themed verbs in key hints (`[y] bind` instead of `[y] approve`).
- Animation that delays output.
- Emoji, glyphs, or themed words anywhere in model-facing text.
- Themed words without a plain meaning nearby, or themed commands that are not aliases of a plain one.
- Glyphs outside the table in [section 5](#5-visual-identity) in terminal output.
- More than one line of flavour per screen.
