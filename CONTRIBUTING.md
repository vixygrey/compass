<!-- markdownlint-disable MD013 -->

# Contributing to Compass

Compass is built spec-first.
A change to behavior starts as a change to the documents, and code follows.

## How the documents fit together

1. [VISION.md](VISION.md) says why. It changes rarely.
2. [docs/decisions/](docs/decisions/) records each design decision. A decision changes only through a new record that supersedes it.
3. [docs/overview.md](docs/overview.md) and [docs/roadmap.md](docs/roadmap.md) describe what Compass is and when each capability ships.
4. [docs/experience.md](docs/experience.md) governs every user-facing string and interaction.
5. [specs/requirements.md](specs/requirements.md), [specs/design.md](specs/design.md), and [specs/tasks.md](specs/tasks.md) are the build spec, derived from the above.

When a change touches a decision or a capability, update the source document and every derived document in the same pull request, so they never drift apart.

## Writing style

- One sentence per line in Markdown, so diffs show exactly what changed.
- State targets as targets and results as results.
- Name costs and limitations next to the feature they belong to.
- User-facing strings go in the message catalogue and follow the experience guide.

## Checks

Continuous integration runs markdownlint, a link checker, and traceability scripts that verify:

- every capability F01–F37 that is not retired appears in at least one requirement;
- every requirement criterion is covered by at least one task;
- every correctness property is implemented by a task;
- no requirement depends on a component introduced in a later milestone.

## Tests

Correctness properties in the design are mandatory and implemented with `proptest`.
A milestone is not complete until all of its properties pass.
