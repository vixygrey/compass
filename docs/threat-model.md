<!-- markdownlint-disable MD013 -->

# The Bestiary

*The Hexward threat model.*

This document states what Hexward protects, against whom, and what it explicitly does not protect.
Each threat is named as a creature, followed by the ward against it and how strong that ward is; the plain description of the threat always sits beside the name.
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

## Creatures and wards

| Creature | Threat | Ward (defense) | Strength |
| :--- | :--- | :--- | :--- |
| The Revenant | Agent edits a file based on a stale view and overwrites the developer's work | Anchors validated against disk, stale rejection, served-line remapping ([ADR-0023](decisions/0023-keyed-line-anchors.md)) | Strong |
| The Sundered | Multi-file change half-applies, including after a crash or power loss | Change sets with a single commit point ([ADR-0006](decisions/0006-gate-pipeline.md)) and an apply journal replayed on start ([ADR-0026](decisions/0026-apply-journal-recovery.md)) | Strong; a file someone changed after the crash is reported, never overwritten |
| The Blind Hand | Agent edits code it never looked at | Unserved lines cannot be edited; deletes require a file token | Strong |
| The Oathbreaker | Agent violates a project rule through Hexward's edit tool | Deterministic rules before the commit point | Strong |
| The Changeling | Agent bypasses Hexward with the host's native edit or write tool, including by creating new files | Host hooks deny native writes to any repository path ([ADR-0025](decisions/0025-native-write-policy.md)) | Strong on full-support hosts, partial or none elsewhere |
| The Poltergeist | Agent writes files through shell commands (`sed -i`, redirection) | Command rules through the hook | Weak: pattern matching can be evaded; the host sandbox is the real boundary |
| The Hellhound | Agent runs a destructive shell command | Command rules through the hook | Weak: pattern matching can be evaded; the host sandbox is the real boundary |
| The Whisperer | Secrets reach the model through Hexward's output | Reversible tokenization ([ADR-0024](decisions/0024-session-tagged-secret-tokens.md)) | Best-effort detection |
| The Peeping Shade | Local-only files reach the model | Never served by Hexward; native reads denied by hooks, also when the daemon is unreachable ([ADR-0025](decisions/0025-native-write-policy.md)) | Strong through Hexward and native read tools on full-support hosts; weak against shell reads such as `cat` |
| The Augur | Served hashes let someone confirm guesses about a secret | Keyed hashes for every served anchor, file token, and logbook hash, with the key outside the repository ([ADR-0023](decisions/0023-keyed-line-anchors.md)) | Strong for transcripts and logs; none against a process that can read the key; the evidence export carries git blob ids, which do not have this protection ([ADR-0027](decisions/0027-logbook-store-and-anchors.md)) |
| The Doppelgänger | A secret token resolves to the wrong secret after a reconnect | Tokens carry a vault tag; unknown tags and numbers are rejected ([ADR-0024](decisions/0024-session-tagged-secret-tokens.md)) | Strong |
| The Forger | Agent approves its own change or decides an undo conflict | Decisions only through elicitation, scry, or an interactive terminal with a confirmation code the model never sees ([ADR-0020](decisions/0020-developer-decision-channel.md)) | Strong unless the agent can read the developer's screen or notifications |
| The Ward-Eater | Agent weakens its own rules by editing configuration or hook settings | Protected paths require approval through Hexward and are denied to native tools ([ADR-0021](decisions/0021-protected-paths.md)) | Strong through Hexward and native tools; shell writes are only announced and logged |
| The Cursed Gift | A cloned repository runs commands or loosens protections through its committed configuration | Declared commands run only after `hexward anoint`; committed layers cannot loosen safety keys ([ADR-0022](decisions/0022-project-trust.md)) | Strong |
| The Siren | Prompt injection in repository content steers the agent into a harmful change | Rules, approvals, and review apply regardless of why the agent proposed the change | Moderate: Hexward constrains actions, not intent |
| The Grave-Robber | Undo overwrites the developer's later edits | Hash check and confirmation before restore ([ADR-0009](decisions/0009-undo-journal.md)) | Strong |
| The Palimpsest | Logbook is altered or truncated to hide an action | Hash chain in its own store; chain heads recorded outside the repository; chain hashes carried in the evidence export ([ADR-0027](decisions/0027-logbook-store-and-anchors.md)) | Tamper-evident up to the last recorded head, not tamper-proof; anchoring outside the machine is the job of a provenance tool |
| The Stranger at the Door | Another local process talks to the daemon | IPC endpoint permissions restricted to the user; peer credential check where the platform supports it | Moderate |

## Out of scope

- Isolating commands the agent runs (the host's sandbox).
- What the host sends to its model by means other than Hexward and its hooks.
- A compromised developer account or machine.
- Secrets that detection does not recognize; use `privacy.local` for anything that must never be served.
- Proving that verification ran or binding results to commits: that is the job of a provenance tool such as TrueNorth MCP ([ADR-0017](decisions/0017-compass-and-truenorth-boundary.md)).
- Verification commands the developer has trusted ([ADR-0022](decisions/0022-project-trust.md)): they run with the developer's privileges, exactly as if the developer ran them.
- An agent with an unsandboxed shell: it can read and write anything the developer can, including Hexward's configuration and key. Hexward announces configuration changes it did not make, but only the host's sandbox can prevent them.
