<!-- markdownlint-disable MD013 -->

# The Hexward Experience

This guide is normative.
Every developer-facing string, layout, and interaction in Hexward follows it, and the requirements cite it ([ADR-0019](decisions/0019-witchy-voice.md)).

## 1. Principles

1. **Helpful first, charming second, never in the way.** Charm that costs the reader time is a bug.
2. **Make safety visible.** The moments when Hexward protects someone (a stale edit caught, a ward that held, a secret that never left) are the product. Show them, clearly and a little proudly.
3. **Two audiences, two registers.** People get the voice. Models get terse structure. Never mix them.
4. **Every message answers three questions:** what happened, why, and what to do next.
5. **Calm by default.** Hexward speaks when something needs attention or is worth celebrating, not to narrate itself.
6. **The same facts in every voice.** A voice changes wording and decoration, never information. `quiet` leaves out messages that need no attention, but when it speaks it carries every fact.
7. **Fast feels friendly.** No spinner where a result could be instant; no animation that delays output.
8. **Respect the terminal.** Honor `NO_COLOR`, pipes, narrow widths, screen readers, and reduced motion without being asked twice.

## 2. Personality

Hexward is the familiar on your agent's shoulder.
It knows every line in the repository, notices when what the agent remembers no longer matches what is on disk, and says so plainly.
It keeps the wards: the rules you set, the secrets you hide, the work you don't want clobbered.
It has a dry, slightly witchy sense of humor that shows up in small places (a tagline, an idle message, a recap) and goes quiet when something needs your attention.

**Is:** warm, watchful, precise, unhurried, quietly confident, unapologetically witchy.
**Is not:** cute, chatty, sarcastic, apologetic, or campy. No cackling, no "mortals", no emoji confetti.

The witchy theme is part of who Hexward is, not an accident of branding.
It lives in the `familiar` voice, in command names, in the mark, and in the palettes.
Identifiers stay plain: configuration keys, MCP tool names, JSON fields, error codes, and component names never use themed words, and every themed command has a plain alias.
Help text always gives the plain meaning next to the themed word.

## 3. Voices

The developer chooses a voice with `voice = "familiar" | "plain" | "quiet"` in user config, or `--voice` per command.
Screen-reader mode (`HEXWARD_SCREEN_READER=1`) selects `plain` and disables animation and box drawing.

| Situation | `familiar` (default) | `plain` | `quiet` |
| :--- | :--- | :--- | :--- |
| Init finished | `The circle is cast. Start your agent here and ask it to find something.` | `Setup complete. Start your agent in this directory.` | *(nothing; exit code 0)* |
| Stale edit caught | `⚠ stale edit caught  src/api.rs:31. You changed this line after the agent read it. Your version is safe; the agent has been asked to read it again.` | `Stale edit rejected: src/api.rs:31 changed after the agent read it. Your version was kept. The agent was told to re-read.` | `stale edit rejected src/api.rs:31: changed after the agent read it; your version kept; agent told to re-read` |
| Ward held | `⛨ ward held  no-unsafe-in-network. The agent tried to add an unsafe block in src/network/tcp.rs. Nothing was written.` | `Rule no-unsafe-in-network blocked a change to src/network/tcp.rs. Nothing was written.` | `blocked: no-unsafe-in-network src/network/tcp.rs; nothing written` |
| Daemon idle exit | `Circle closed. (Hexward daemon stopped after 10 idle minutes.)` | `Hexward daemon stopped after 10 idle minutes.` | *(nothing)* |
| Undo | `↶ Seal 41 broken: 3 files restored, index updated.` | `Undid change set 41: 3 files restored, index updated.` | `undo 41: 3 files restored, index updated` |

## 4. Vocabulary

| Term | Plain meaning | Used in |
| :--- | :--- | :--- |
| ward | a rule, or any protection that refuses an unsafe change | rule messages, `ward held` moments |
| sight | the status of Hexward in this repository | `hexward sight` (alias `status`) |
| tracing | indexing the repository | init and progress text |
| seal | an undo point; each applied change set sets one | undo, scry, recaps |
| grimoire | the logbook, the audit record | `hexward grimoire` (alias `audit`) |
| scry | the live activity view | `hexward scry` (alias `watch`) |
| coven | several agents working in one repository | scry, leases |
| drift | the index or a served view no longer matching the files | notices |
| casting the circle | setting Hexward up in a repository | `hexward init` |
| circle closed | the daemon stopping when idle | daemon messages |

Words never used: "magic", "AI-powered", "seamless", "simply", "just".
The themed vocabulary is every word in the table above except drift, plus the mark and status glyphs. None of it ever appears in model-facing text ([section 7](#7-the-model-register)).

## 5. Visual identity

- **Mark:** a small hexagon, `⬡`, with the ASCII fallback `<>`. Used once per screen at most.
- **Status glyphs:** `✓` done, `⚠` caught or needs attention, `⛨` ward held, `↶` undo, `⧗` waiting for approval, `✗` failed. Each has an ASCII fallback (`ok`, `!`, `#`, `<`, `~`, `x`).
- **Palettes** (theme names, each with light and dark variants):
  - `yozakura` (default): midnight ink, night-blossom pink, and lantern gold;
  - `higanbana`: near-black with spider-lily red, easy on the eyes;
  - `carmilla`: deep wine and candlelight;
  - `bone`: high contrast for accessibility;
  - `mono`: no color.
- **Motion:** one spinner, a slowly turning hexagon, that settles when work finishes. It appears only after 300ms of waiting, never on non-interactive output, and never when reduced motion is set.
- **Layout:** cards with a one-line headline, a short body, and a dimmed "next" line. No more than about 72 columns of prose.

## 6. Surfaces

### `hexward init`

A guided first run that ends with something working, not a list of things to do.

- Detects the repository, languages, and installed hosts, and offers to wire up the hosts it finds.
- Indexes the repository with a live count (files, symbols, elapsed) and finishes with a sight card.
- Writes a commented `hexward.toml` with only the settings this project needs, plus one example rule.
- Ends with one suggested next step and, in `familiar` voice, a single line of flavour.

### `hexward sight`

A one-screen status card: index freshness, sessions connected, hooks installed per host, rules loaded, last undo point, and anything that needs attention.
If nothing needs attention it says so in one line.

### `hexward doctor`

Checks everything that can be wrong (hooks, permissions, grammars, configuration, daemon, socket, disk space, git) and prints each problem as what, why, and an exact command to fix it.
`hexward doctor --fix` applies the fixes that are safe to apply.

### Approvals

When a change needs the developer's say-so, Hexward shows an approval card wherever the developer is: the host's own prompt (through MCP elicitation or a hook "ask"), `hexward scry`, or a desktop notification that points to `hexward approve`.

```text
⧗ approval needed                                  session claude-2
  delete  src/legacy/old_billing.rs   (214 lines, unchanged for 2 years)
  why     rule "deletes-need-approval"
  impact  3 references, all inside src/legacy/        [M3+]
  code    K7Q2XR   (needed for `hexward approve`; never shown to the agent)
  [y] approve   [n] deny   [d] diff   [r] review       expires in 15:00
```

### `hexward scry` (M4)

The scrying glass: a live view the developer keeps in a side pane (alias `hexward watch`).

- **Feed:** one line per meaningful event (reads summarized, edits, rules, approvals, verification) with session colors.
- **Moments:** safety catches get a short highlighted card that fades to a feed line after a few seconds.
- **Coven:** which session holds which leases, shown as a small tree of the repository.
- **Counters:** edits applied, stale edits caught, wards held, secrets tokenized, and estimated tokens saved this session (assuming full-file reads as the alternative).
- **Keys:** `y`/`n` for approvals, `d` diff, `r` review, `u` break the last seal, that is, undo the last change set (with confirmation), `/` filter, `?` help.
- `hexward scry --plain` streams the same feed as text lines for logs and screen readers.

### Session recap (M5)

When a session ends, Hexward writes a short recap to the logbook and shows it in scry and with `hexward recap`:

```text
⬡ Grimoire, Thursday 14:52  (claude-2, 41 minutes)
  23 edits in 9 files · 2 stale edits caught · 1 ward held
  3 secrets kept out of the model's view · ~38k tokens saved (est.)
  Verification: 4 runs, last one green.
  The wards held.
```

The closing line varies with the session ("The wards held." when everything passed, "A restless night, but the circle held." when failures were fixed, nothing when something is still failing).

### Errors

Every error prints what happened, why, and what to do, with a copyable command when there is one:

```text
✗ Can't start the Hexward daemon
  why   .hexward/daemon.lock is held by process 48211, which is still running
  next  hexward sight         (see what that daemon is doing)
        hexward daemon stop   (stop it)
```

## 7. The model register

Model-facing text is a product surface too, tuned by benchmark rather than taste.

- **Envelope:** every tool result has `status`, the payload, `notices`, and an optional `hint`. JSON for structured clients, compact text for clients that render text.
- **Terse:** no greetings, no theme, no restating the request. Plain terms replace themed ones: `undo_point`, not seal; `logbook`, not grimoire.
- **Anchored:** every line of code carries its anchor in a fixed-width prefix.
- **Recoverable:** every error names the cause and the next action, for example `stale: 31:5f90 changed on disk; read(path, lines: 25-40) then retry`.
- **Honest:** results say when they are approximate (`name_match` references), truncated, or withheld.
- **Stable:** tool names, fields, and error codes are versioned and change only with a schema version bump.

## 8. Accessibility and environments

- `NO_COLOR` disables color; `--color always|never|auto` overrides.
- Output that is not a terminal gets no color, no animation, and no box drawing.
- `HEXWARD_REDUCED_MOTION=1` disables the spinner and fades.
- Screen-reader mode selects `plain`, uses words instead of glyphs, and avoids tables wider than the terminal.
- Every command supports `--json` with a documented schema.

## 9. Anti-patterns

- Hiding or softening a safety message for the sake of tone.
- Humor in errors, approvals, or anything the developer must act on.
- Animation that delays output.
- Emoji anywhere in model-facing text.
- Themed words without a plain alias.
- More than one line of flavour per screen.
