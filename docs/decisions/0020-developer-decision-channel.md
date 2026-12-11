<!-- markdownlint-disable MD013 -->

# ADR-0020: Developer decisions travel on a channel the agent cannot drive

**Status:** Accepted

## Context

Approvals (Requirement 26) and undo conflict decisions (ADR-0009) exist so that a person, not the agent, decides.
The original design let `hexward approve <id>` and `hexward deny <id>` record a decision from any process.
The agent usually has a shell tool, so it could approve its own change set with one command.
Command rules could try to block that, but they are best-effort pattern matching (ADR-0007), so they cannot carry this guarantee.

## Decision

- A developer decision (approve, deny, or an undo conflict choice of keep, undo anyway, or cancel) is accepted only from:
  - an MCP elicitation answered in the host's own user interface;
  - an interactive `hexward scry` session;
  - `hexward approve`, `hexward deny`, or `hexward undo` run with an interactive terminal, after the developer types the request's **confirmation code**.
- Every request has a short random confirmation code. Hexward shows it only on developer-facing channels: the approval card in elicitation, scry, the desktop notification, and the terminal prompt. It never appears in a model-facing result, the logbook, or the event stream sent to non-interactive clients.
- The model-facing pending result carries the request id and the instruction to wait for the developer, never the code.
- The CLI reads the code from the controlling terminal, not from standard input or arguments, and refuses to prompt when there is no controlling terminal.
- A decision that arrives any other way is rejected and logged.

## Consequences

- An agent cannot approve its own change by running a command, as long as it cannot read the developer's screen or notifications.
- Approving from a script is not possible by design; unattended runs use pre-authorized operation classes instead (Requirement 26.6).
- If a host gives the agent a pseudo-terminal and the developer's notifications, the guarantee weakens to the host's own isolation; the threat model says so.
