<!-- markdownlint-disable MD013 -->

# ADR-0007: Rules reach native host tools through hooks

**Status:** Superseded by [ADR-0025](0025-native-write-policy.md)

## Context

MCP tools are optional for the model.
A host's own read, edit, and shell tools remain available, so Hexward's guarantees would be advisory unless the host routes those tools through Hexward.

## Decision

- `hexward hook --host <name>` is an entry point the host calls before running a native tool. It reads the host's event payload, asks the daemon for a decision, and replies in the host's format with allow, deny (with a message), or ask the developer.
- Default policy when Hexward is installed:
  - native edits to tracked files are denied with a pointer to `hexward edit` (configurable to allow or ask);
  - native reads of `privacy.local` files are denied;
  - shell commands are checked against command rules (deny, ask, or allow).
- `hexward init --host <name>` writes the host's hook and permission configuration.
- Host support is tiered and documented honestly:
  - **Full:** hosts with pre-tool hooks that can deny or ask (Claude Code is the first target).
  - **Partial:** hosts with permission configuration but no pre-tool hook; Hexward generates configuration that disables native write tools where possible.
  - **Advisory:** hosts with neither; Hexward's tools still work but cannot be enforced.
- Shell command rules are best-effort pattern matching. The host's sandbox is the real boundary for commands, and the docs say so.

## Consequences

- On full-support hosts, a prompt cannot route around Hexward's edit rules.
- Each host adapter is a small, separately tested module.
