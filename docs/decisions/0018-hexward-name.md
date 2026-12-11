<!-- markdownlint-disable MD013 -->

# ADR-0018: The project is named Hexward

**Status:** Accepted

## Context

The project was designed under the name Compass.
Before any code shipped, a check found that `compass`, `compass-cli`, `compass-mcp`, and `compass-core` are all registered on crates.io, so the planned workspace could not publish its library crate or its MCP crate under their own names.
The name also collides in search with MongoDB Compass and the Compass CSS framework.

Several names that become part of users' repositories and history are fixed once released: the configuration file, the state directory, environment variables, and the evidence export schema (ADR-0027).
A rename costs only documentation now and costs every user a migration later.

## Decision

- The project, binary, library, and crates are named **Hexward**. The bare `hexward` crate name and the `hexward-*` prefix are free on crates.io.
- The name reads two ways: a ward against harm, which is what the rules, stale-edit checks, and privacy controls are; and the hex `LINE:HASH` anchor every served line carries (ADR-0023).
- Every identifier follows the name:
  - binary and command: `hexward`;
  - crates: `hexward` (library facade) and `hexward-*`;
  - project configuration: `hexward.toml`; state directory: `.hexward/`; user configuration: `<config dir>/hexward/`;
  - environment variables: `HEXWARD_*`.
- Accepted decision records are updated editorially to use the new name. This changes no decision's substance.
- The voice and vocabulary that come with the name are a separate decision (ADR-0019).

## Consequences

- The workspace can publish under its own name.
- Searches for the project find it rather than unrelated tools.
- The GitHub repository is named `hexward-mcp`; GitHub redirects the old `compass` and `hexward` URLs.
