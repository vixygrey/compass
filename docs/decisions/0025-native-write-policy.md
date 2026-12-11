<!-- markdownlint-disable MD013 -->

# ADR-0025: Hooks cover every native write and fail closed on private reads

**Status:** Accepted (supersedes [ADR-0007](0007-enforcement-through-host-hooks.md))

## Context

ADR-0007 denies native edits to *tracked* files by default.
A file the agent creates with the host's native write tool is not tracked yet, so it bypassed path rules and pattern rules entirely.
"Tracked" was also never defined.
When the daemon cannot be reached, the hook allowed every read, including reads of `privacy.local` files, which contradicted the rule to fail closed on safety.
The hook timeout (2 seconds) was also shorter than a cold daemon start with a startup scan, so the first native call in a session would usually hit the fallback.

## Decision

Everything in ADR-0007 stands, with these changes:

- By default the hook denies native writes (edits, creates, deletes, moves) to any path inside the repository, with a pointer to Hexward's `edit` tool. `hooks.native_edits` can set this to `ask` or `allow`.
- Native writes to opaque files (binary, generated, or oversized), which Hexward cannot edit, are allowed by default, but path rules and protected paths (ADR-0021) still apply to them.
- When the daemon cannot answer within the hook timeout, the hook decides from configuration files alone:
  - native reads of `privacy.local` paths and writes to protected paths are denied;
  - other writes follow the configured fallback (`deny` by default);
  - other reads are allowed.
- The hook starts the daemon if none is running, like any client. The daemon answers hook decisions as soon as configuration is loaded, before the startup scan finishes, because hook policy does not need the index.

The rest of ADR-0007 restated: `hexward hook --host <name>` answers the host's pre-tool hook with allow, deny, or ask; native reads of `privacy.local` files are denied; shell commands are checked against command rules, which are best-effort; `hexward init --host` writes the host's configuration; host support is tiered as full, partial, or advisory.
Hook coexistence with other tools on the same host follows [ADR-0017](0017-compass-and-truenorth-boundary.md): Hexward installs and edits only its own entries, places them first, and returns only its own decision.

## Consequences

- On full-support hosts, a new file cannot dodge the rules by being created natively.
- Local-only files stay private even when the daemon is down.
- Shell commands remain the weak point; the host's sandbox is the real boundary for them.
