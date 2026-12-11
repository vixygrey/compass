<!-- markdownlint-disable MD013 -->

# Open Questions

Each question names how it will be answered.
When one is answered, it moves to a decision record.

## When does Hexward work continue past M0?

Answered at the sequencing gate in [roadmap.md](roadmap.md), once TrueNorth MCP's Phase 3 gate and Hexward's M0 benchmark gate have both run.
A measurable gain at M0 continues the plan at M1; no gain stops Hexward after M0, with the results recorded here.

## Does Hexward measurably help?

The central question.
Answered by the task suite at the M0 gate and every milestone after it: task completion, edit failure rate, tokens (including cache hits), and wall time, with and without Hexward, on a frontier model and a local model.
If anchored edits do not beat host-native edits on failure rate, ADR-0023 and the edit tool are revisited before M1.

## Will models use Hexward's tools when native ones exist?

On full-support hosts, hooks redirect native edits, but reads are still the model's choice.
Answered at M0 by measuring the share of reads that go through Hexward in the task suite, and by tuning tool descriptions and server instructions.

## Which hosts can be fully supported?

Full support needs a pre-tool hook that can deny or ask.
Answered per host as adapters are built; the support tier of each host is published in the README and `hexward doctor`.

## Is MCP elicitation available enough for approvals?

Approvals use MCP elicitation where the client supports it, the hook "ask" decision where the host supports it, and `hexward approve` or `hexward watch` otherwise.
Answered in M1 by testing each target host, including each host's MCP tool timeout, which bounds how long an approval can wait before returning a pending result (default 30 seconds).

## How good is reference resolution from syntax alone?

Answered in M0 by measuring the share of `exact`, `name_match`, and `unresolved` references on the fixture corpus, and in M3 by measuring missed affected tests.
A poor result moves language-server enrichment from "beyond the MLP" into the plan.

## How should affected tests be selected?

Options: references from test symbols, file naming conventions, and imported coverage data (lcov).
Answered in M3 against the fixture set; the rule is that selection never misses a failure the full suite would catch on the fixtures.

## Should Hexward ever add semantic search or notes?

Both were cut.
Answered after the MLP by measuring how often agents fail to find code that `map`, `grep`, `find_symbol`, and `context` should have found.

## Windows IPC and file watching

Named pipes and Windows file notifications behave differently.
Answered in M5 by the cross-platform integration tests.

## How do host sessions and subagents map to Hexward sessions?

A Hexward session is one MCP connection.
Some hosts run subagents over the same connection, so they share one ledger and cannot hold leases against each other, and hook payloads carry the host's session id rather than Hexward's.
Hook policy does not depend on sessions, so enforcement is unaffected.
Answered in M1 by recording which hosts expose session and subagent ids in MCP requests and hook payloads, and in M4 by deciding whether leases need a per-call agent field.
