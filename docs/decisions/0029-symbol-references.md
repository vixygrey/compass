<!-- markdownlint-disable MD013 -->

# ADR-0029: Models name symbols with a served text reference

**Status:** Accepted

## Context

ADR-0003 gives every symbol a stable key `(file_id, kind, qualified_path, ordinal)`.
That key identifies rows inside the daemon, but a model cannot write it: `file_id` is an internal number, and `qualified_path` had no defined text form.
Tools such as `read`, `refs`, and the symbol-level edits still need the model to name a symbol, and the README already showed a made-up form (`Invoice::apply_discount`).
Grounding only works if the model copies names it was given rather than composing them.

## Decision

- Every symbol has a **reference**, a text form of its key: `PATH#SCOPE.NAME`, for example `src/billing/invoice.rs#Invoice.apply_discount`.
  - `PATH` is the repository-relative path with `/` separators.
  - The part after `#` is the names of the enclosing named scopes in source order, then the symbol's name, joined by `.`. An implementation of a trait or interface for a type is written `Type<Trait>`, for example `Invoice<Display>.fmt`.
  - When the ordinal is not zero (overloads, or duplicate names in one scope), `[n]` follows the name, for example `Parser.parse[1]`.
  - Each language's mapping from syntax to scopes lives with its grammar queries and is documented per language.
- Every tool result that mentions a symbol (outlines, `find_symbol`, `refs`, impact, review, diagnostics) includes its reference, and the model is told to copy references exactly, as with anchors.
- Tools accept a full reference, or a shorter form (the part after `#`, or just the name) when exactly one symbol matches. An ambiguous or unknown short form returns a typed error listing every candidate's full reference.
- References follow the symbol: a moved file or renamed symbol gets a new reference, and its stable key (ADR-0003) is unchanged.

## Consequences

- Models never need to invent a symbol name; they copy one they were served.
- References are readable in transcripts and reviews.
- A reference can go stale when code moves; the error names the closest current references.
