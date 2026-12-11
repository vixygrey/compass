<!-- markdownlint-disable MD013 -->

# ADR-0006: One gate pipeline with a single commit point

**Status:** Accepted

## Context

Several checks apply to a change: anchor validation, leases, privacy, rules, approvals, and verification.
The original design never fixed their order relative to the moment files change on disk.
Compass no longer owns a sandbox, so verification runs the project's own commands on the host.

## Decision

Every change set passes through one pipeline, in this order:

1. **Resolve** anchors and file tokens (ADR-0002).
2. **Stale check** every target and anchor line against disk.
3. **Lease check** (M4): reject edits to files or symbols leased by another session in enforced mode.
4. **Privacy check** (M2): reject content that contains unknown secret tokens; detokenize known ones (ADR-0008).
5. **Rules** (M1): run deterministic rules on the proposed result. A blocking violation rejects the change set.
6. **Approval** (M1): if a rule or the operation class requires approval, wait for the developer.
7. **Apply** (the commit point): write files atomically through the journal (ADR-0009) and update the index, ledger, and logbook in one transaction.
8. **Verify** (M1): run declared verification commands after the commit point and attach results to the response. By default a failing blocking command keeps the change and tells the agent to fix forward; projects can set `on_blocking_failure = "undo"`.
9. **Annotate** (M3): attach impact and review summaries.

Steps 1 to 6 never touch the working tree.
A failure at any of them returns a typed error and changes nothing.

## Consequences

- There is exactly one moment when files change, and everything before it is side-effect free.
- Verification can't prevent a change from reaching disk, which is an honest consequence of not owning a sandbox; undo makes it cheap to reverse.
- The pipeline order is the same for MCP edits, codemods, and library calls.
