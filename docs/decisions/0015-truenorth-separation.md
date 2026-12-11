<!-- markdownlint-disable MD013 -->

# ADR-0015: TrueNorth MCP is a development tool, not a dependency

**Status:** Superseded by [ADR-0017](0017-compass-and-truenorth-boundary.md)

## Context

The project author also maintains TrueNorth MCP, a Rust MCP runtime, and uses it while building Compass.

## Decision

Compass implements its MCP server with the official Rust MCP SDK (`rmcp`).
TrueNorth MCP is used only in the development workflow and is not linked, bundled, or required.

## Consequences

- Compass has no dependency on another project of the same author.
- If running Compass's tools under TrueNorth becomes useful, that is a new decision recorded in a new ADR.
