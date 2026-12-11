<!-- markdownlint-disable MD013 -->

# ADR-0024: Secret tokens carry a session tag, and literal token text is escaped

**Status:** Accepted (supersedes [ADR-0008](0008-reversible-secret-tokenization.md))

## Context

ADR-0008 tokenizes secrets as `⟦secret:N⟧`, numbering from 1 in each session.
A session can resume by label after a reconnect, while the model's context still holds tokens from before.
If the new vault numbers secrets differently, `⟦secret:7⟧` can mean a different secret, and an edit would silently write the wrong value.
ADR-0008 also rejects any inbound token-shaped text that is not in the vault, so a file that contains such text literally (this project's own documentation does) could never be edited.
Finally, a multi-line secret replaced by one token would change the line count of the served view, so anchors would no longer match disk.

## Decision

Everything in ADR-0008 stands, with these changes:

- Tokens have the form `⟦secret:TAG:N⟧`, where `TAG` is a short random tag chosen when a vault is created.
- A vault belongs to a session label. When a session ends, its vault stays in daemon memory for the ledger resume window, so a resumed session keeps its tag and numbering. It is never written to disk, and it is lost when the daemon exits.
- Inbound text that contains a token with an unknown tag, or an unknown number for a known tag, is rejected. A token never resolves to a different secret.
- Literal token-shaped text in a file is escaped when served, by doubling the opening bracket (`⟦⟦secret:`), and unescaped inbound, so it round-trips byte-exactly.
- A secret that spans several lines is tokenized line by line, one token per line, so served line numbers always equal disk line numbers.

The rest of ADR-0008 restated: detectors replace secrets in all text before it leaves the daemon; the same secret gets the same token within a vault; inbound tokens are detokenized before the rules step; `privacy.local` files are never served; a project allowlist suppresses false positives; detection is best-effort.

## Consequences

- Reconnects and daemon restarts can make old tokens unusable, but never wrong.
- Files that mention the token syntax can be read and edited.
- Tokens are a few characters longer.
