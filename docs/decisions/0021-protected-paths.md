<!-- markdownlint-disable MD013 -->

# ADR-0021: Hexward's own configuration and the host's hook settings are protected paths

**Status:** Accepted

## Context

`hexward.toml` is a tracked file, so the agent could edit it through Hexward's own `edit` tool.
The daemon reloads configuration live, so the agent could delete a `block` rule and then make the change it forbade.
The same applies to the host's hook and permission configuration that `hexward init --host` writes: removing the hook turns enforcement off.

## Decision

- These paths are **protected**:
  - `hexward.toml` and every policy pack file it loads by path;
  - the host configuration files written by `hexward init --host` (for Claude Code, `.claude/settings.json` and `.claude/settings.local.json`);
  - `.hexward/` and `.git/`.
- A change set that touches `hexward.toml`, a pack file, or a host configuration file always requires approval (ADR-0020), whatever the rules say. Configuration cannot lower this.
- A change set that touches `.hexward/` or `.git/` is rejected.
- The hook denies native writes to every protected path.
- When a safety-relevant configuration value changes by any route other than an approved change set (for example, the developer's editor or a shell command), the daemon announces it to the developer and records it in the logbook.

## Consequences

- An agent working through Hexward or the host's native edit tools cannot weaken its own rules without the developer's say-so.
- An agent with an unsandboxed shell can still rewrite these files with shell commands. That is outside what Hexward can prevent; the announcement makes it visible, and the host's sandbox is the real boundary.
- Developers editing their own configuration in their editor see a notice but are never blocked.
