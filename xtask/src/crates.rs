//! Crate layering: every crate declares its milestone, matches the design's workspace table,
//! and depends only on crates from the same or an earlier milestone unless it is a
//! composition crate (`specs/design.md`, "Workspace layout").

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use cargo_metadata::{Metadata, MetadataCommand};

use crate::error::{XtaskError, pattern, read};
use crate::finding::{Check, Finding};

const DESIGN: &str = "specs/design.md";

/// How a workspace crate is classified in its `[package.metadata.hexward]` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Shipped code, first delivered in milestone `M<n>`.
    Shipped { milestone: u8, composition: bool },
    /// Development tooling that is never shipped.
    Tooling,
}

/// One workspace crate and the workspace crates it depends on.
#[derive(Debug, Clone)]
pub struct Crate {
    pub name: String,
    pub kind: Option<Kind>,
    pub dependencies: Vec<String>,
}

/// One row of the design's workspace table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Shipped(u8),
    Tooling,
}

/// Loads `cargo metadata` and the design under `root` and checks them.
pub fn check(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let metadata = MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .no_deps()
        .exec()
        .map_err(|source| XtaskError::Metadata { source })?;
    let crates = workspace_crates(&metadata);
    let design = read(&root.join(DESIGN))?;
    let table = parse_design_table(&design)?;
    let composition = parse_composition_list(&design)?;
    Ok(check_crates(&crates, &table, &composition))
}

fn workspace_crates(metadata: &Metadata) -> Vec<Crate> {
    let members: BTreeSet<String> = metadata
        .workspace_packages()
        .iter()
        .map(|p| p.name.to_string())
        .collect();
    metadata
        .workspace_packages()
        .iter()
        .map(|package| Crate {
            name: package.name.to_string(),
            kind: kind_from_metadata(&package.metadata),
            dependencies: package
                .dependencies
                .iter()
                .filter(|d| members.contains(&d.name))
                .map(|d| d.name.clone())
                .collect(),
        })
        .collect()
}

/// Reads `[package.metadata.hexward]`; `None` when it is missing or malformed.
fn kind_from_metadata(metadata: &serde_json::Value) -> Option<Kind> {
    let table = metadata.get("hexward")?;
    if table.get("tooling").and_then(serde_json::Value::as_bool) == Some(true) {
        return Some(Kind::Tooling);
    }
    let milestone = table
        .get("milestone")?
        .as_str()?
        .strip_prefix('M')?
        .parse()
        .ok()?;
    let composition = table.get("composition")?.as_bool()?;
    Some(Kind::Shipped {
        milestone,
        composition,
    })
}

/// The design's workspace table: crate name to first milestone, or tooling.
pub fn parse_design_table(design: &str) -> Result<BTreeMap<String, Row>, XtaskError> {
    let row = pattern(r"^\| `([a-z0-9-]+)` \| [^|]* \| ([^|]*) \|$")?;
    let first_milestone = pattern(r"^M(\d)")?;
    let mut table = BTreeMap::new();
    for line in design.lines() {
        let Some(caps) = row.captures(line) else {
            continue;
        };
        let column = caps[2].trim();
        let entry = if column == "tooling" {
            Some(Row::Tooling)
        } else {
            first_milestone
                .captures(column)
                .and_then(|m| m[1].parse().ok())
                .map(Row::Shipped)
        };
        if let Some(entry) = entry {
            table.insert(caps[1].to_string(), entry);
        }
    }
    Ok(table)
}

/// The crates named in the design's sentence "The composition crates (…)".
pub fn parse_composition_list(design: &str) -> Result<BTreeSet<String>, XtaskError> {
    let sentence = pattern(r"The composition crates \(([^)]*)\)")?;
    let name = pattern(r"`([a-z0-9-]+)`")?;
    Ok(sentence
        .captures(design)
        .map(|caps| {
            name.captures_iter(&caps[1])
                .map(|n| n[1].to_string())
                .collect()
        })
        .unwrap_or_default())
}

pub fn check_crates(
    crates: &[Crate],
    table: &BTreeMap<String, Row>,
    composition: &BTreeSet<String>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let kinds: BTreeMap<&str, &Kind> = crates
        .iter()
        .filter_map(|c| c.kind.as_ref().map(|k| (c.name.as_str(), k)))
        .collect();

    for krate in crates {
        let location = format!("crate {}", krate.name);
        let Some(kind) = &krate.kind else {
            findings.push(Finding::new(
                Check::Crates,
                location,
                "has no valid [package.metadata.hexward] table",
                "add `milestone = \"M<n>\"` and `composition = true|false`, or `tooling = true`",
            ));
            continue;
        };
        match (kind, table.get(&krate.name)) {
            (_, None) => findings.push(Finding::new(
                Check::Crates,
                location.clone(),
                "is not listed in the design's workspace table",
                format!("add a row for it in {DESIGN}, or remove the crate"),
            )),
            (Kind::Shipped { milestone, .. }, Some(Row::Shipped(row))) if milestone != row => {
                findings.push(Finding::new(
                    Check::Crates,
                    location.clone(),
                    format!("declares milestone M{milestone}, but the design table says M{row}"),
                    "make the crate metadata and the design table agree",
                ));
            }
            (Kind::Tooling, Some(Row::Shipped(_))) | (Kind::Shipped { .. }, Some(Row::Tooling)) => {
                findings.push(Finding::new(
                    Check::Crates,
                    location.clone(),
                    "is tooling in one of its metadata and the design table but not the other",
                    "make the crate metadata and the design table agree",
                ));
            }
            _ => {}
        }
        let Kind::Shipped {
            milestone,
            composition: is_composition,
        } = kind
        else {
            continue;
        };
        if *is_composition != composition.contains(&krate.name) {
            findings.push(Finding::new(
                Check::Crates,
                location.clone(),
                format!(
                    "metadata says composition = {is_composition}, but the design's list of composition crates {}",
                    if *is_composition { "omits it" } else { "includes it" }
                ),
                "make the crate metadata and the design's composition list agree",
            ));
        }
        for dependency in &krate.dependencies {
            match kinds.get(dependency.as_str()) {
                Some(Kind::Tooling) => findings.push(Finding::new(
                    Check::Crates,
                    location.clone(),
                    format!("depends on tooling crate {dependency}"),
                    "shipped crates must not depend on development tooling",
                )),
                Some(Kind::Shipped {
                    milestone: dependency_milestone,
                    ..
                }) if dependency_milestone > milestone && !is_composition => {
                    findings.push(Finding::new(
                        Check::Crates,
                        location.clone(),
                        format!(
                            "(M{milestone}) depends on {dependency}, first delivered in a later milestone (M{dependency_milestone})"
                        ),
                        "depend on a trait from an earlier crate instead, and let a composition crate register the implementation",
                    ));
                }
                _ => {}
            }
        }
    }

    let names: BTreeSet<&str> = crates.iter().map(|c| c.name.as_str()).collect();
    for listed in table.keys() {
        if !names.contains(listed.as_str()) {
            findings.push(Finding::new(
                Check::Crates,
                DESIGN,
                format!("the workspace table lists {listed}, which is not a workspace crate"),
                "create the crate, or remove the row",
            ));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped(name: &str, milestone: u8, composition: bool, deps: &[&str]) -> Crate {
        Crate {
            name: name.to_string(),
            kind: Some(Kind::Shipped {
                milestone,
                composition,
            }),
            dependencies: deps.iter().map(ToString::to_string).collect(),
        }
    }

    const DESIGN_OK: &str = "\
| Crate | Responsibility | First milestone |
| :--- | :--- | :--- |
| `a-store` | Store | M0 |
| `a-rules` | Rules | M1, M5 |
| `a-daemon` | Daemon | M0 |
| `xtask` | Checks | tooling |

The composition crates (`a-daemon`) are the only crates that may depend on later crates.
";

    fn run(crates: &[Crate]) -> Vec<String> {
        let table = parse_design_table(DESIGN_OK).unwrap();
        let composition = parse_composition_list(DESIGN_OK).unwrap();
        check_crates(crates, &table, &composition)
            .into_iter()
            .map(|f| format!("{}: {}", f.location, f.problem))
            .collect()
    }

    fn base() -> Vec<Crate> {
        vec![
            shipped("a-store", 0, false, &[]),
            shipped("a-rules", 1, false, &["a-store"]),
            shipped("a-daemon", 0, true, &["a-store", "a-rules"]),
            Crate {
                name: "xtask".to_string(),
                kind: Some(Kind::Tooling),
                dependencies: Vec::new(),
            },
        ]
    }

    #[test]
    fn consistent_workspace_passes() {
        assert!(run(&base()).is_empty());
    }

    #[test]
    fn feature_crate_depending_on_later_crate_is_reported() {
        let mut crates = base();
        crates[0].dependencies.push("a-rules".to_string());
        let found = run(&crates);
        assert!(
            found
                .iter()
                .any(|p| p.contains("crate a-store: (M0) depends on a-rules")),
            "{found:?}"
        );
    }

    #[test]
    fn milestone_disagreeing_with_design_is_reported() {
        let mut crates = base();
        crates[1] = shipped("a-rules", 2, false, &["a-store"]);
        let found = run(&crates);
        assert!(
            found.iter().any(|p| p.contains("design table says M1")),
            "{found:?}"
        );
    }

    #[test]
    fn composition_flag_disagreeing_with_design_is_reported() {
        let mut crates = base();
        crates[0] = shipped("a-store", 0, true, &[]);
        let found = run(&crates);
        assert!(
            found.iter().any(|p| p.contains("composition = true")),
            "{found:?}"
        );
    }

    #[test]
    fn missing_metadata_is_reported() {
        let mut crates = base();
        crates[0].kind = None;
        let found = run(&crates);
        assert!(
            found
                .iter()
                .any(|p| p.contains("no valid [package.metadata.hexward]")),
            "{found:?}"
        );
    }

    #[test]
    fn unlisted_and_missing_crates_are_reported() {
        let mut crates = base();
        crates.push(shipped("a-extra", 0, false, &[]));
        crates.retain(|c| c.name != "a-store");
        crates[0].dependencies.clear();
        crates[1].dependencies.retain(|d| d != "a-store");
        let found = run(&crates);
        assert!(
            found.iter().any(|p| p.contains("a-extra: is not listed")),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|p| p.contains("lists a-store, which is not a workspace crate")),
            "{found:?}"
        );
    }

    #[test]
    fn dependency_on_tooling_is_reported() {
        let mut crates = base();
        crates[0].dependencies.push("xtask".to_string());
        let found = run(&crates);
        assert!(
            found
                .iter()
                .any(|p| p.contains("depends on tooling crate xtask")),
            "{found:?}"
        );
    }

    #[test]
    fn metadata_tables_are_read() {
        let shipped: serde_json::Value =
            serde_json::json!({ "hexward": { "milestone": "M2", "composition": false } });
        assert_eq!(
            kind_from_metadata(&shipped),
            Some(Kind::Shipped {
                milestone: 2,
                composition: false
            })
        );
        let tooling = serde_json::json!({ "hexward": { "tooling": true } });
        assert_eq!(kind_from_metadata(&tooling), Some(Kind::Tooling));
        let malformed = serde_json::json!({ "hexward": { "milestone": "two" } });
        assert_eq!(kind_from_metadata(&malformed), None);
    }
}
