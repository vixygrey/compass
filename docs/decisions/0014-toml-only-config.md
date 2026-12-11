<!-- markdownlint-disable MD013 -->

# ADR-0014: All configuration is TOML

**Status:** Accepted

## Context

The original design used YAML for rules, TOML for capabilities, and JSON for state, and had to navigate unmaintained and unsound YAML crates.

## Decision

- Every configuration file is TOML, parsed with the `toml` crate into typed structs with `serde`, and validated against `schemars`-generated schemas.
- Layers, lowest to highest: built-in defaults, user config (`<config dir>/compass/config.toml`), project config (`compass.toml`, committed), project-local config (`.compass/local.toml`, not committed), environment variables (`COMPASS_*`).
- A higher layer overrides only the keys it sets. `compass config explain <key>` names the layer and file that supplied a value.
- Policy packs are TOML files merged under the project config, in the order listed in `extends`.
- Internal event and export formats are JSON or JSON Lines.

## Consequences

- One format, one parser, no YAML hazards.
- Invalid configuration is reported with file, key, and reason, and nothing is partially applied.
