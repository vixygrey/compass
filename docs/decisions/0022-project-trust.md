<!-- markdownlint-disable MD013 -->

# ADR-0022: Project configuration is trusted before it runs commands, and cannot loosen safety

**Status:** Accepted

## Context

`hexward.toml` is committed with the project.
A cloned repository can therefore declare verification commands that run on every edit, which makes opening an untrusted repository with Hexward a way to run arbitrary code.
A committed file can also loosen the developer's protections, for example by setting `hooks.native_edits = "allow"`.
The threat model treated verification commands as "the project's own commands", which only holds for a project the developer trusts.

## Decision

- **Trust.** Hexward runs no command declared in project configuration or a policy pack until the developer has trusted that exact declaration with `hexward trust`.
  - Trust records the hash of the declared commands in the user state directory, outside the repository.
  - Any change to a declared command requires trust again.
  - Until then, verification reports each untrusted command as skipped, with the command text and a hint to run `hexward trust`.
  - `hexward init` records trust for the configuration it writes, because the developer just chose it.
- **Safety floor.** Safety keys are the hook policy and fallbacks, approval settings, unattended pre-authorizations, and privacy settings.
  - Committed project configuration and policy packs may tighten a safety key but never loosen it below the value from defaults and user configuration.
  - Project-local configuration (`.hexward/local.toml`), user configuration, and environment variables may loosen it, because only the developer writes them.
  - A loosening value from a committed layer is ignored, and `hexward config explain` and `hexward doctor` say so.
- Rules themselves only restrict, so they load from any layer without trust.

## Consequences

- Cloning and opening a repository never runs its commands without the developer agreeing to them.
- A shared configuration cannot quietly turn off a developer's protections.
- Teams pay a one-time `hexward trust` per clone and per change to their declared commands.
