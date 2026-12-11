<!-- markdownlint-disable MD013 -->

# ADR-0004: One daemon per repository owns all state

**Status:** Accepted

## Context

MCP hosts usually start a separate server process per client over stdio.
Two agents in one repository would mean two processes, each with its own ledger and its own writer, which makes cross-agent coordination impossible and invites write races.

## Decision

- A per-repository daemon (`compass daemon`) owns the SQLite store, the single writer, every session's ledger, approvals, leases, and the event stream.
- `compass mcp` is a thin stdio adapter that connects to the daemon over local IPC (a Unix domain socket, or a named pipe on Windows), starting the daemon if it is not running.
- `compass hook`, `compass watch`, and the other CLI commands are also daemon clients.
- A lock file in `.compass/` guarantees one daemon per repository. The socket lives in the platform runtime or cache directory, named by a hash of the canonical repository path, to stay within socket path limits.
- The daemon exits after an idle period with no clients (default 10 minutes).
- The library offers two modes: client mode, which talks to the daemon, and embedded mode, which runs the same engine in-process and takes the repository lock itself.
- Inside the daemon, one writer task applies all writes in order and a pool of read-only connections serves reads (SQLite in WAL mode).

## Consequences

- Multi-agent coordination (leases) and a live watch view become natural.
- Startup cost is paid once per repository, not per agent.
- IPC adds a small amount of latency per call, measured in the M0 benchmark.
