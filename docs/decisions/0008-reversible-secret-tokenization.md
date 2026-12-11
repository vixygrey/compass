<!-- markdownlint-disable MD013 -->

# ADR-0008: Secrets are tokenized reversibly, per session

**Status:** Superseded by [ADR-0024](0024-session-tagged-secret-tokens.md)

## Context

Whatever Hexward returns to the agent may be sent to a cloud model by the host.
One-way redaction would show the model placeholders, and the model would then write those placeholders back into files.

## Decision

- Before any text leaves the daemon, detectors (key and token formats, private keys, connection strings, and high-entropy strings in assignment context) replace each secret with a token such as `⟦secret:7⟧`.
- Each session has an in-memory vault mapping tokens to originals. The same secret gets the same token within a session. The vault is never written to disk, the logbook, or the event stream.
- Edit content, codemod rewrites, and any other inbound text are detokenized before the gate pipeline's rules step.
- Inbound text containing a token-shaped string not in the session's vault is rejected.
- Files matching `privacy.local` are never served at all: tools return a withheld notice with path and size only.
- A project allowlist suppresses known false positives.

## Consequences

- The model never sees detected secrets from Hexward's tools, and edits round-trip byte-exactly.
- Detection is best-effort; the docs never claim otherwise. The strong guarantee is for `privacy.local` files, which are never served.
- Hexward cannot control what the host reads through other means; hooks (ADR-0007) close that gap on full-support hosts.
