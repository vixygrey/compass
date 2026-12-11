//! Traceability between the overview, requirements, design, and tasks.
//!
//! Enforces the invariants listed in AGENTS.md that can be checked mechanically:
//! every capability is named by a requirement, every criterion is covered by a task,
//! every property is identical in the design and the tasks, every reference points to
//! something that exists, and no task group depends on a later milestone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::error::{XtaskError, pattern, read};
use crate::finding::{Check, Finding};

const REQUIREMENTS: &str = "specs/requirements.md";
const DESIGN: &str = "specs/design.md";
const TASKS: &str = "specs/tasks.md";
const OVERVIEW: &str = "docs/overview.md";

/// Reads the four documents under `root` and checks them.
pub fn check(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let docs = Documents {
        requirements: read(&root.join(REQUIREMENTS))?,
        design: read(&root.join(DESIGN))?,
        tasks: read(&root.join(TASKS))?,
        overview: read(&root.join(OVERVIEW))?,
    };
    check_documents(&docs)
}

/// The text of the documents the check reads.
pub struct Documents {
    pub requirements: String,
    pub design: String,
    pub tasks: String,
    pub overview: String,
}

/// A requirement heading and what it contains.
#[derive(Debug)]
struct Requirement {
    number: u32,
    retired: bool,
    line: usize,
    capabilities: Vec<String>,
    criteria: Vec<u32>,
}

/// A correctness property as written in one document.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Property {
    title: String,
    validates: Vec<String>,
    line: usize,
}

/// A top-level task group.
#[derive(Debug)]
struct Group {
    number: u32,
    milestone: Option<u8>,
    retired: bool,
    depends: Option<Vec<u32>>,
    line: usize,
}

/// Every check, on already-loaded documents.
pub fn check_documents(docs: &Documents) -> Result<Vec<Finding>, XtaskError> {
    let requirements = parse_requirements(&docs.requirements)?;
    let capabilities = parse_capabilities(&docs.overview)?;
    let design_properties = parse_design_properties(&docs.design)?;
    let task_properties = parse_task_properties(&docs.tasks)?;
    let task_refs = parse_task_references(&docs.tasks)?;
    let groups = parse_groups(&docs.tasks)?;

    let mut findings = Vec::new();
    check_criterion_numbering(&requirements, &mut findings);
    check_capabilities(&requirements, &capabilities, &mut findings);
    check_coverage(&requirements, &task_refs, &mut findings);
    check_properties(
        &design_properties,
        &task_properties,
        &requirements,
        &mut findings,
    );
    for (path, text) in [
        (REQUIREMENTS, &docs.requirements),
        (DESIGN, &docs.design),
        (TASKS, &docs.tasks),
    ] {
        check_prose_references(path, text, &requirements, &design_properties, &mut findings)?;
    }
    check_groups(&groups, &mut findings);
    Ok(findings)
}

fn parse_requirements(text: &str) -> Result<BTreeMap<u32, Requirement>, XtaskError> {
    let heading = pattern(r"^### Requirement (\d+): (.*)$")?;
    let capability_line = pattern(r"^\*\*Capabilities:\*\* (.*)$")?;
    let capability = pattern(r"F\d\d")?;
    let criterion = pattern(r"^(\d+)\. ")?;
    let mut requirements = BTreeMap::new();
    let mut current: Option<Requirement> = None;
    for (index, line) in text.lines().enumerate() {
        if let Some(caps) = heading.captures(line) {
            if let Some(done) = current.take() {
                requirements.insert(done.number, done);
            }
            current = Some(Requirement {
                number: number(&caps[1]),
                retired: caps[2].trim() == "Retired",
                line: index + 1,
                capabilities: Vec::new(),
                criteria: Vec::new(),
            });
        } else if line.starts_with("## ") || line.starts_with("### ") {
            if let Some(done) = current.take() {
                requirements.insert(done.number, done);
            }
        } else if let Some(requirement) = current.as_mut() {
            if let Some(caps) = capability_line.captures(line) {
                requirement.capabilities = capability
                    .find_iter(&caps[1])
                    .map(|m| m.as_str().to_string())
                    .collect();
            } else if let Some(caps) = criterion.captures(line) {
                requirement.criteria.push(number(&caps[1]));
            }
        }
    }
    if let Some(done) = current.take() {
        requirements.insert(done.number, done);
    }
    Ok(requirements)
}

/// Capability ids in the overview's tables, mapped to whether they are retired.
fn parse_capabilities(text: &str) -> Result<BTreeMap<String, bool>, XtaskError> {
    let row = pattern(r"^\| (F\d\d) \| ([^|]*) \|")?;
    Ok(text
        .lines()
        .filter_map(|line| row.captures(line))
        .map(|caps| (caps[1].to_string(), caps[2].contains("Retired")))
        .collect())
}

fn parse_design_properties(text: &str) -> Result<BTreeMap<u32, Property>, XtaskError> {
    let heading = pattern(r"^### Property (\d+): (.*)$")?;
    let validates = pattern(r"^\*\*Validates:\*\* Requirements (.*)$")?;
    let criterion = pattern(r"\d+\.\d+")?;
    let mut properties = BTreeMap::new();
    let mut current: Option<(u32, Property)> = None;
    for (index, line) in text.lines().enumerate() {
        if let Some(caps) = heading.captures(line) {
            if let Some((n, p)) = current.take() {
                properties.insert(n, p);
            }
            current = Some((
                number(&caps[1]),
                Property {
                    title: caps[2].trim().to_string(),
                    validates: Vec::new(),
                    line: index + 1,
                },
            ));
        } else if line.starts_with("## ") || line.starts_with("### ") {
            if let Some((n, p)) = current.take() {
                properties.insert(n, p);
            }
        } else if let (Some((_, property)), Some(caps)) =
            (current.as_mut(), validates.captures(line))
        {
            property.validates = criterion
                .find_iter(&caps[1])
                .map(|m| m.as_str().to_string())
                .collect();
        }
    }
    if let Some((n, p)) = current.take() {
        properties.insert(n, p);
    }
    Ok(properties)
}

fn parse_task_properties(text: &str) -> Result<BTreeMap<u32, Vec<Property>>, XtaskError> {
    let task = pattern(r"\*\*Property (\d+): (.*?)\*\*")?;
    let validates = pattern(r"^\s*- _Validates: Requirements ([^_]*)_")?;
    let criterion = pattern(r"\d+\.\d+")?;
    let lines: Vec<&str> = text.lines().collect();
    let mut properties: BTreeMap<u32, Vec<Property>> = BTreeMap::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(caps) = task.captures(line) else {
            continue;
        };
        let listed = lines
            .get(index + 1)
            .and_then(|next| validates.captures(next))
            .map(|v| {
                criterion
                    .find_iter(&v[1])
                    .map(|m| m.as_str().to_string())
                    .collect()
            })
            .unwrap_or_default();
        properties
            .entry(number(&caps[1]))
            .or_default()
            .push(Property {
                title: caps[2].trim().to_string(),
                validates: listed,
                line: index + 1,
            });
    }
    Ok(properties)
}

/// Every criterion cited by a task, with the line that cites it.
fn parse_task_references(text: &str) -> Result<Vec<(String, usize)>, XtaskError> {
    let cited = pattern(r"_(?:Requirements|Validates: Requirements): ([^_]*)_")?;
    let criterion = pattern(r"\d+\.\d+")?;
    let mut references = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for caps in cited.captures_iter(line) {
            for m in criterion.find_iter(&caps[1]) {
                references.push((m.as_str().to_string(), index + 1));
            }
        }
    }
    Ok(references)
}

fn parse_groups(text: &str) -> Result<Vec<Group>, XtaskError> {
    let active = pattern(r"^- \[[ x]\] (\d+)\. .*\(M(\d)\)\s*$")?;
    let retired = pattern(r"^- ~~(\d+)\.")?;
    let depends = pattern(r"^\s+- Depends on: (.*)$")?;
    let parenthesized = pattern(r"\([^)]*\)")?;
    let group_number = pattern(r"\d+")?;
    let lines: Vec<&str> = text.lines().collect();
    let mut groups = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if let Some(caps) = active.captures(line) {
            let listed = lines.get(index + 1).and_then(|next| depends.captures(next));
            let depends = listed.map(|caps| {
                if caps[1].trim() == "nothing" {
                    Vec::new()
                } else {
                    let without_notes = parenthesized.replace_all(&caps[1], "");
                    group_number
                        .find_iter(&without_notes)
                        .map(|m| number(m.as_str()))
                        .collect()
                }
            });
            groups.push(Group {
                number: number(&caps[1]),
                milestone: caps[2].parse().ok(),
                retired: false,
                depends,
                line: index + 1,
            });
        } else if let Some(caps) = retired.captures(line) {
            groups.push(Group {
                number: number(&caps[1]),
                milestone: None,
                retired: true,
                depends: None,
                line: index + 1,
            });
        }
    }
    Ok(groups)
}

fn check_criterion_numbering(
    requirements: &BTreeMap<u32, Requirement>,
    findings: &mut Vec<Finding>,
) {
    for requirement in requirements.values().filter(|r| !r.retired) {
        let expected: Vec<u32> = (1..).take(requirement.criteria.len()).collect();
        if requirement.criteria != expected {
            findings.push(Finding::new(
                Check::Specs,
                format!("{REQUIREMENTS}:{}", requirement.line),
                format!(
                    "Requirement {} numbers its criteria {:?}, not 1 to {}",
                    requirement.number,
                    requirement.criteria,
                    requirement.criteria.len()
                ),
                "number the acceptance criteria consecutively from 1, and append new criteria instead of renumbering",
            ));
        }
        if requirement.criteria.is_empty() {
            findings.push(Finding::new(
                Check::Specs,
                format!("{REQUIREMENTS}:{}", requirement.line),
                format!(
                    "Requirement {} has no acceptance criteria",
                    requirement.number
                ),
                "add numbered criteria, or mark the requirement retired",
            ));
        }
    }
}

fn check_capabilities(
    requirements: &BTreeMap<u32, Requirement>,
    capabilities: &BTreeMap<String, bool>,
    findings: &mut Vec<Finding>,
) {
    let mut named = BTreeSet::new();
    for requirement in requirements.values().filter(|r| !r.retired) {
        if requirement.capabilities.is_empty() {
            findings.push(Finding::new(
                Check::Specs,
                format!("{REQUIREMENTS}:{}", requirement.line),
                format!("Requirement {} names no capability", requirement.number),
                "add a **Capabilities:** line naming the overview capabilities it implements",
            ));
        }
        for id in &requirement.capabilities {
            named.insert(id.clone());
            match capabilities.get(id) {
                None => findings.push(Finding::new(
                    Check::Specs,
                    format!("{REQUIREMENTS}:{}", requirement.line),
                    format!(
                        "Requirement {} names {id}, which the overview does not define",
                        requirement.number
                    ),
                    format!("add {id} to {OVERVIEW} or fix the capability id"),
                )),
                Some(true) => findings.push(Finding::new(
                    Check::Specs,
                    format!("{REQUIREMENTS}:{}", requirement.line),
                    format!(
                        "Requirement {} names retired capability {id}",
                        requirement.number
                    ),
                    "remove the retired capability from the requirement",
                )),
                Some(false) => {}
            }
        }
    }
    for (id, retired) in capabilities {
        if !retired && !named.contains(id) {
            findings.push(Finding::new(
                Check::Specs,
                OVERVIEW,
                format!("capability {id} is not named by any requirement"),
                "name it in the **Capabilities:** line of the requirement that implements it",
            ));
        }
    }
}

fn check_coverage(
    requirements: &BTreeMap<u32, Requirement>,
    task_refs: &[(String, usize)],
    findings: &mut Vec<Finding>,
) {
    let covered: BTreeSet<&str> = task_refs.iter().map(|(c, _)| c.as_str()).collect();
    for requirement in requirements.values().filter(|r| !r.retired) {
        for criterion in &requirement.criteria {
            let id = format!("{}.{criterion}", requirement.number);
            if !covered.contains(id.as_str()) {
                findings.push(Finding::new(
                    Check::Specs,
                    format!("{REQUIREMENTS}:{}", requirement.line),
                    format!("criterion {id} is not covered by any task"),
                    format!(
                        "cite {id} in a task's _Requirements:_ or _Validates:_ line in {TASKS}"
                    ),
                ));
            }
        }
    }
    for (id, line) in task_refs {
        if !criterion_exists(requirements, id) {
            findings.push(Finding::new(
                Check::Specs,
                format!("{TASKS}:{line}"),
                format!("task cites criterion {id}, which does not exist or is retired"),
                "cite an existing criterion, or remove the reference",
            ));
        }
    }
}

fn check_properties(
    design: &BTreeMap<u32, Property>,
    tasks: &BTreeMap<u32, Vec<Property>>,
    requirements: &BTreeMap<u32, Requirement>,
    findings: &mut Vec<Finding>,
) {
    for (n, property) in design {
        let retired = property.title == "Retired";
        let in_tasks = tasks.get(n);
        let location = format!("{DESIGN}:{}", property.line);
        match (retired, in_tasks) {
            (true, None) => continue,
            (true, Some(_)) => findings.push(Finding::new(
                Check::Specs,
                location,
                format!("Property {n} is retired in the design but still has a task"),
                "remove the property task, or restore the property in the design",
            )),
            (false, None) => findings.push(Finding::new(
                Check::Specs,
                location,
                format!("Property {n} has no property-test task"),
                format!(
                    "add a task `Property test: **Property {n}: {}**` in {TASKS}",
                    property.title
                ),
            )),
            (false, Some(entries)) => {
                if entries.len() > 1 {
                    findings.push(Finding::new(
                        Check::Specs,
                        format!("{TASKS}:{}", entries[1].line),
                        format!("Property {n} has {} property-test tasks", entries.len()),
                        "keep exactly one property-test task per property",
                    ));
                }
                for entry in entries {
                    if entry.title != property.title || entry.validates != property.validates {
                        findings.push(Finding::new(
                            Check::Specs,
                            format!("{TASKS}:{}", entry.line),
                            format!(
                                "Property {n} differs from the design: task has \"{}\" validating {:?}, design has \"{}\" validating {:?}",
                                entry.title, entry.validates, property.title, property.validates
                            ),
                            "make the title and Validates list identical in the design and the tasks",
                        ));
                    }
                }
            }
        }
        if !retired && property.validates.is_empty() {
            findings.push(Finding::new(
                Check::Specs,
                format!("{DESIGN}:{}", property.line),
                format!("Property {n} has no **Validates:** line"),
                "list the requirement criteria the property validates",
            ));
        }
        for id in &property.validates {
            if !criterion_exists(requirements, id) {
                findings.push(Finding::new(
                    Check::Specs,
                    format!("{DESIGN}:{}", property.line),
                    format!("Property {n} validates {id}, which does not exist or is retired"),
                    "validate an existing criterion",
                ));
            }
        }
    }
    for (n, entries) in tasks {
        if !design.contains_key(n) {
            for entry in entries {
                findings.push(Finding::new(
                    Check::Specs,
                    format!("{TASKS}:{}", entry.line),
                    format!("task tests Property {n}, which the design does not define"),
                    format!("add Property {n} to {DESIGN} or fix the number"),
                ));
            }
        }
    }
}

/// References such as "Requirement 12.8", "Requirements 30–34", and "Property 23" in prose.
fn check_prose_references(
    path: &str,
    text: &str,
    requirements: &BTreeMap<u32, Requirement>,
    properties: &BTreeMap<u32, Property>,
    findings: &mut Vec<Finding>,
) -> Result<(), XtaskError> {
    let requirement_list =
        pattern(r"Requirements?\s+(\d+(?:\.\d+)?(?:\s*(?:,|and|–)\s*\d+(?:\.\d+)?)*)")?;
    let property_list = pattern(r"Propert(?:y|ies)\s+(\d+(?:\s*(?:,|and|–)\s*\d+)*)")?;
    let item = pattern(r"\d+(?:\.\d+)?")?;
    for (index, line) in text.lines().enumerate() {
        let location = format!("{path}:{}", index + 1);
        for caps in requirement_list.captures_iter(line) {
            for m in item.find_iter(&caps[1]) {
                let id = m.as_str();
                let exists = if id.contains('.') {
                    criterion_exists(requirements, id)
                } else {
                    requirements.contains_key(&number(id))
                };
                if !exists {
                    findings.push(Finding::new(
                        Check::Specs,
                        location.clone(),
                        format!(
                            "reference to Requirement {id}, which does not exist or is retired"
                        ),
                        "point the reference at an existing requirement or criterion",
                    ));
                }
            }
        }
        for caps in property_list.captures_iter(line) {
            for m in item.find_iter(&caps[1]) {
                if !properties.contains_key(&number(m.as_str())) {
                    findings.push(Finding::new(
                        Check::Specs,
                        location.clone(),
                        format!(
                            "reference to Property {}, which the design does not define",
                            m.as_str()
                        ),
                        "point the reference at an existing property",
                    ));
                }
            }
        }
    }
    Ok(())
}

fn check_groups(groups: &[Group], findings: &mut Vec<Finding>) {
    let by_number: BTreeMap<u32, &Group> = groups.iter().map(|g| (g.number, g)).collect();
    for group in groups.iter().filter(|g| !g.retired) {
        let location = format!("{TASKS}:{}", group.line);
        let Some(depends) = &group.depends else {
            findings.push(Finding::new(
                Check::Specs,
                location,
                format!("task group {} has no \"Depends on:\" line", group.number),
                "add `  - Depends on: …` directly under the group, or `nothing`",
            ));
            continue;
        };
        for dependency in depends {
            match by_number.get(dependency) {
                None => findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("task group {} depends on group {dependency}, which does not exist", group.number),
                    "fix the group number",
                )),
                Some(dep) if dep.retired => findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("task group {} depends on retired group {dependency}", group.number),
                    "remove the dependency on the retired group",
                )),
                Some(dep) if dep.milestone > group.milestone => findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!(
                        "task group {} (M{}) depends on group {dependency} from a later milestone (M{})",
                        group.number,
                        group.milestone.unwrap_or_default(),
                        dep.milestone.unwrap_or_default()
                    ),
                    "move the work, or depend only on groups from the same or an earlier milestone",
                )),
                Some(_) => {}
            }
        }
    }
}

fn criterion_exists(requirements: &BTreeMap<u32, Requirement>, id: &str) -> bool {
    let Some((requirement, criterion)) = id.split_once('.') else {
        return false;
    };
    requirements
        .get(&number(requirement))
        .is_some_and(|r| !r.retired && r.criteria.contains(&number(criterion)))
}

/// Parses digits the patterns already matched. Values outside `u32` cannot occur in the
/// documents; if one did, it maps to `u32::MAX`, which never matches a real item and is
/// reported as a missing reference.
fn number(digits: &str) -> u32 {
    digits.parse().unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERVIEW_OK: &str = "| F01 | Daemon | M0 | x |\n| F02 | *Retired* | n/a | x |\n";
    const REQUIREMENTS_OK: &str = "\
### Requirement 1: Daemon (M0)

**Capabilities:** F01

1. THE Daemon SHALL run.
2. THE Daemon SHALL stop (Requirement 1.1).

### Requirement 2: Retired

Retired.
";
    const DESIGN_OK: &str = "\
### Property 1: Daemon runs

_For any_ start, it runs.

**Validates:** Requirements 1.1, 1.2

### Property 2: Retired

Retired.
";
    const TASKS_OK: &str = "\
- [ ] 1. Daemon (M0)
  - Depends on: nothing
  - [ ] 1.1 Implement it
    - _Requirements: 1.1, 1.2_
  - [ ] 1.2 Property test: **Property 1: Daemon runs**
    - _Validates: Requirements 1.1, 1.2_
- ~~2. Old~~ Retired.
- [ ] 3. Later (M1)
  - Depends on: 1
";

    fn docs(requirements: &str, design: &str, tasks: &str, overview: &str) -> Documents {
        Documents {
            requirements: requirements.to_string(),
            design: design.to_string(),
            tasks: tasks.to_string(),
            overview: overview.to_string(),
        }
    }

    fn problems(d: &Documents) -> Vec<String> {
        check_documents(d)
            .unwrap()
            .into_iter()
            .map(|f| f.problem)
            .collect()
    }

    #[test]
    fn consistent_documents_pass() {
        assert!(problems(&docs(REQUIREMENTS_OK, DESIGN_OK, TASKS_OK, OVERVIEW_OK)).is_empty());
    }

    #[test]
    fn uncovered_criterion_is_reported() {
        let tasks = TASKS_OK
            .replace("_Requirements: 1.1, 1.2_", "_Requirements: 1.1_")
            .replace(
                "_Validates: Requirements 1.1, 1.2_",
                "_Validates: Requirements 1.1_",
            );
        let design = DESIGN_OK.replace("Requirements 1.1, 1.2", "Requirements 1.1");
        let found = problems(&docs(REQUIREMENTS_OK, &design, &tasks, OVERVIEW_OK));
        assert!(
            found
                .iter()
                .any(|p| p.contains("criterion 1.2 is not covered")),
            "{found:?}"
        );
    }

    #[test]
    fn missing_criterion_reference_is_reported() {
        let tasks = TASKS_OK.replace("_Requirements: 1.1, 1.2_", "_Requirements: 1.1, 1.2, 1.9_");
        let found = problems(&docs(REQUIREMENTS_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(
            found
                .iter()
                .any(|p| p.contains("criterion 1.9, which does not exist")),
            "{found:?}"
        );
    }

    #[test]
    fn property_title_mismatch_is_reported() {
        let tasks = TASKS_OK.replace(
            "**Property 1: Daemon runs**",
            "**Property 1: Daemon starts**",
        );
        let found = problems(&docs(REQUIREMENTS_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(
            found
                .iter()
                .any(|p| p.contains("Property 1 differs from the design")),
            "{found:?}"
        );
    }

    #[test]
    fn property_validates_mismatch_is_reported() {
        let tasks = TASKS_OK.replace(
            "_Validates: Requirements 1.1, 1.2_",
            "_Validates: Requirements 1.2, 1.1_",
        );
        let found = problems(&docs(REQUIREMENTS_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(
            found
                .iter()
                .any(|p| p.contains("Property 1 differs from the design")),
            "{found:?}"
        );
    }

    #[test]
    fn property_without_task_is_reported() {
        let design =
            format!("{DESIGN_OK}\n### Property 3: Extra\n\n**Validates:** Requirements 1.1\n");
        let found = problems(&docs(REQUIREMENTS_OK, &design, TASKS_OK, OVERVIEW_OK));
        assert!(
            found
                .iter()
                .any(|p| p.contains("Property 3 has no property-test task")),
            "{found:?}"
        );
    }

    #[test]
    fn unnamed_capability_is_reported() {
        let overview = format!("{OVERVIEW_OK}| F03 | New | M0 | x |\n");
        let found = problems(&docs(REQUIREMENTS_OK, DESIGN_OK, TASKS_OK, &overview));
        assert!(
            found
                .iter()
                .any(|p| p.contains("capability F03 is not named")),
            "{found:?}"
        );
    }

    #[test]
    fn retired_capability_in_requirement_is_reported() {
        let requirements =
            REQUIREMENTS_OK.replace("**Capabilities:** F01", "**Capabilities:** F01, F02");
        let found = problems(&docs(&requirements, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert!(
            found.iter().any(|p| p.contains("retired capability F02")),
            "{found:?}"
        );
    }

    #[test]
    fn dangling_prose_reference_is_reported() {
        let requirements =
            REQUIREMENTS_OK.replace("(Requirement 1.1)", "(Requirement 4.1 and Property 7)");
        let found = problems(&docs(&requirements, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert!(
            found.iter().any(|p| p.contains("Requirement 4.1")),
            "{found:?}"
        );
        assert!(found.iter().any(|p| p.contains("Property 7")), "{found:?}");
    }

    #[test]
    fn reference_to_retired_criterion_is_reported() {
        let tasks = TASKS_OK.replace("_Requirements: 1.1, 1.2_", "_Requirements: 1.1, 1.2, 2.1_");
        let found = problems(&docs(REQUIREMENTS_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(
            found.iter().any(|p| p.contains("criterion 2.1")),
            "{found:?}"
        );
    }

    #[test]
    fn dependency_on_later_milestone_is_reported() {
        let tasks = TASKS_OK.replace("  - Depends on: nothing", "  - Depends on: 3");
        let found = problems(&docs(REQUIREMENTS_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(
            found.iter().any(|p| p.contains("from a later milestone")),
            "{found:?}"
        );
    }

    #[test]
    fn dependency_on_retired_group_is_reported() {
        let tasks = TASKS_OK.replace("  - Depends on: 1\n", "  - Depends on: 1, 2\n");
        let found = problems(&docs(REQUIREMENTS_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(
            found.iter().any(|p| p.contains("retired group 2")),
            "{found:?}"
        );
    }

    #[test]
    fn missing_depends_line_is_reported() {
        let tasks = TASKS_OK.replace("  - Depends on: 1\n", "");
        let found = problems(&docs(REQUIREMENTS_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(
            found.iter().any(|p| p.contains("no \"Depends on:\" line")),
            "{found:?}"
        );
    }

    #[test]
    fn dependency_notes_in_parentheses_are_ignored() {
        let tasks = TASKS_OK.replace("  - Depends on: 1\n", "  - Depends on: 1 (3.1–3.4)\n");
        assert!(problems(&docs(REQUIREMENTS_OK, DESIGN_OK, &tasks, OVERVIEW_OK)).is_empty());
    }

    #[test]
    fn gap_in_criterion_numbers_is_reported() {
        let requirements =
            REQUIREMENTS_OK.replace("2. THE Daemon SHALL stop", "3. THE Daemon SHALL stop");
        let found = problems(&docs(&requirements, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert!(
            found.iter().any(|p| p.contains("numbers its criteria")),
            "{found:?}"
        );
    }
}
