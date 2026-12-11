<!-- markdownlint-disable MD013 -->

# Threat Model

This document states what Hexward protects, against whom, and what it explicitly does not protect.
It is reviewed at every milestone exit.

## Assets

- The developer's working tree, including uncommitted work.
- Secrets and sensitive data in the repository.
- Files designated `privacy.local`.
- The integrity of project rules and the logbook.

## Trust boundaries

- **Developer:** trusted. Their configuration, approvals, and edits are authoritative.
- **Agent (the host's model):** partially trusted. It can be wrong, confused, or steered by malicious content in its context.
- **Repository content:** untrusted as instructions. Code, comments, and docs may contain prompt-injection text.
- **Host agent process:** trusted to call Hexward's hooks when configured, and responsible for its own sandbox and network.
- **Other hook tools** (for example TrueNorth MCP): trusted peers on the same host. Hexward never edits their hook entries, and they are expected not to edit Hexward's.
- **Other local processes:** outside Hexward's control.

## Threats and defenses

| Threat | Defense | Strength |
| :--- | :--- | :--- |
| Agent edits a file based on a stale view and overwrites the developer's work | Anchors validated against disk, stale rejection, served-line remapping ([ADR-0002](decisions/0002-line-hash-anchors.md)) | Strong |
| Multi-file change half-applies | Change sets with a journal and a single commit point ([ADR-0006](decisions/0006-gate-pipeline.md)) | Strong |
| Agent edits code it never looked at | Unserved lines cannot be edited; deletes require a file token | Strong |
| Agent violates a project rule through Hexward's edit tool | Deterministic rules before the commit point | Strong |
| Agent bypasses Hexward with the host's native edit tool | Host hooks deny or redirect ([ADR-0007](decisions/0007-enforcement-through-host-hooks.md)) | Strong on full-support hosts, partial or none elsewhere |
| Agent runs a destructive shell command | Command rules through the hook | Weak: pattern matching can be evaded; the host sandbox is the real boundary |
| Secrets reach the model through Hexward's output | Reversible tokenization ([ADR-0008](decisions/0008-reversible-secret-tokenization.md)) | Best-effort detection |
| Local-only files reach the model | Never served by Hexward; native reads denied by hooks | Strong through Hexward; depends on hooks for native tools |
| Prompt injection in repository content steers the agent into a harmful change | Rules, approvals, and review apply regardless of why the agent proposed the change | Moderate: Hexward constrains actions, not intent |
| Undo overwrites the developer's later edits | Hash check and confirmation before restore ([ADR-0009](decisions/0009-undo-journal.md)) | Strong |
| Logbook is altered to hide an action | Hash chain; chain hashes carried in the evidence export ([ADR-0016](decisions/0016-operational-logbook-and-evidence-export.md)) | Tamper-evident locally, not tamper-proof; anchoring outside the machine is the job of a provenance tool |
| Another local process talks to the daemon | IPC endpoint permissions restricted to the user; peer credential check where the platform supports it | Moderate |

## Out of scope

- Isolating commands the agent runs (the host's sandbox).
- What the host sends to its model by means other than Hexward and its hooks.
- A compromised developer account or machine.
- Secrets that detection does not recognize; use `privacy.local` for anything that must never be served.
- Proving that verification ran or binding results to commits: that is the job of a provenance tool such as TrueNorth MCP ([ADR-0017](decisions/0017-compass-and-truenorth-boundary.md)).
- Verification commands: they are the project's own commands, run with the developer's privileges, exactly as if the developer ran them.
