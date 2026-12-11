<!-- markdownlint-disable MD013 -->

# Contributing to Hexward

Hexward is built spec-first.
A change to behavior starts as a change to the documents, and code follows.

## How the documents fit together

1. [VISION.md](VISION.md) says why. It changes rarely.
2. [docs/decisions/](docs/decisions/) records each design decision. A decision changes only through a new record that supersedes it.
3. [docs/overview.md](docs/overview.md), [docs/roadmap.md](docs/roadmap.md), and [docs/threat-model.md](docs/threat-model.md) describe what Hexward is, when each capability ships, and what it protects.
4. [docs/experience.md](docs/experience.md) governs every user-facing string and interaction.
5. [specs/requirements.md](specs/requirements.md), [specs/design.md](specs/design.md), and [specs/tasks.md](specs/tasks.md) are the build spec, derived from the above.

When a change touches a decision or a capability, update the source document and every derived document in the same pull request, so they never drift apart.

## Workflow

1. Every change, including documentation, starts with a GitHub issue that states the problem, the acceptance criteria, and the spec items it touches.
2. Agree on the approach in the issue when the change involves a design choice.
3. Branch from the latest `main` as `<type>/<issue-number>-<short-slug>`, for example `docs/57-lease-expiry`.
4. Write atomic [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) with a `Refs: #N` footer.
5. Open a pull request that closes the issue; it lands with rebase-and-merge once CI is green.

[AGENTS.md](AGENTS.md) has the full rules for commits, pull requests, and traceability.

## Writing style

- One sentence per line in Markdown, so diffs show exactly what changed.
- State targets as targets and results as results.
- Name costs and limitations next to the feature they belong to.
- User-facing strings go in the message catalogue and follow the experience guide.

## Checks

Continuous integration will run markdownlint, a link checker, and traceability scripts that verify the points below.
Task 1.1 in [specs/tasks.md](specs/tasks.md) adds them; until then, check these by hand before opening a pull request:

- every capability F01–F37 that is not retired appears in at least one requirement;
- every requirement criterion is covered by at least one task;
- every correctness property is implemented by a task;
- no requirement depends on a component introduced in a later milestone.

## Tests

Correctness properties in the design are mandatory and implemented with `proptest`.
A milestone is not complete until all of its properties pass.
