<!-- markdownlint-disable MD013 -->

# Hexward Vision

**Every line warded.**

## The North Star

Hexward exists so that an AI coding agent works from what a repository actually contains, changes it safely, and follows the rules its developer set, whichever agent and model are driving.

> **Make every coding agent grounded, safe, and pleasant to work beside, without replacing the agent you already use.**

## Where Hexward sits

The race to build the agent itself (the loop, the model, the conversation, the sandbox) belongs to the model labs and the large open-source harnesses.
Their harnesses are tuned to their own models, they are free, and they improve monthly.
Hexward does not compete with them.

Hexward is the layer underneath any of them.
It knows the structure of the code, remembers exactly what the agent has seen, refuses edits made against a stale view, applies project rules deterministically, and keeps a record of what happened.
Those are jobs a model cannot do for itself by getting smarter, because they are about the state of the machine, not the quality of the reasoning.

## What We Believe

- **Determinism is the durable part.** A model can get better at reasoning; it cannot promise that an edit was checked against the file on disk, or that a rule ran. Hexward is the part that can make promises, so it never calls a model, and every guarantee is written in Rust and tested.
- **Code is structured data.** An agent should look up a symbol the way a database looks up a row. Structural grounding removes one class of error (invented names and stale views); it does not fix logic errors, and we never claim it does.
- **Safety has to be visible to be trusted.** A caught stale edit, a rule that held, a secret that never left: Hexward makes these moments visible, because a developer who sees the guardrails working trusts the agent more.
- **Personality is a feature.** A tool people spend all day beside should be pleasant. Hexward has a voice: warm, watchful, openly occult, never in the way. Its wards, sigils, tarot, and sabbats are who it is, yet charm never hides information, and `plain` turns it all down.
- **Two audiences, two registers.** Developers get a friendly, readable experience. Models get terse, structured, token-lean output with recovery hints. Neither is ever served the other's register.
- **Local by default.** Hexward runs on the developer's machine and sends nothing anywhere. The one exception is `hexward pack add <git URL>`, which asks the system `git` to fetch a pack the developer named. It cannot control what the host agent sends to its model, so it controls what it serves: secrets are tokenized and local-only files are withheld.
- **Measure, don't assume.** Every claim about saved tokens, fewer failed edits, or faster loops is checked by a benchmark that runs agents with and without Hexward. Features that don't measurably help get cut.
- **Small and complete beats large and partial.** Hexward is useful from its first milestone and stays small enough for one person to understand.

## What Hexward Is Not

- Not an agent, a chat interface, or a model router. It never calls a model.
- Not a sandbox. Command isolation belongs to the host agent.
- Not a memory or skills system. Hosts provide those.
- Not a provenance or compliance-evidence system. [TrueNorth MCP](https://github.com/vixygrey/truenorth-mcp) proves what happened; Hexward helps it happen correctly and reports what it did ([ADR-0017](docs/decisions/0017-compass-and-truenorth-boundary.md)).
- Not a cloud service. There is nothing to sign up for.

## How We Judge Our Work

A change belongs in Hexward if it makes agents measurably better on at least one of these axes, and any cost on another axis is stated and accepted on purpose:

- **Grounded:** fewer invented names, fewer edits against stale content.
- **Safe:** fewer rule violations, secrets, or protected files reaching places they shouldn't.
- **Lean:** fewer tokens, fewer round trips, faster verification.
- **Clear:** the developer can see and understand what the agent did.
- **Delightful:** the experience is something people enjoy, not just tolerate.

## The Outcome We Want

A developer casts the circle with `hexward init`, keeps using the agent they like, and notices that it stops inventing functions, stops overwriting their edits, gets caught by the rules they wrote, and leaves behind a clear record of what it did.
They open `hexward watch` in a side pane because it is genuinely nice to look at.
That is the whole product.
