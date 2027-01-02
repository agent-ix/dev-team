//! Offline generation from immutable owning lifecycle sources.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::implements;
use serde::Deserialize;

use crate::guidance::{
    Binding, BindingMode, Role, VerifiedOperation, VerifiedOperations, bindings, bindings_from,
};

const DEV_TEAM: &str = "f253da83143947cdcf21f562fb2183aa29cd51f0";
const BOARD: &str = "67bd3259f71f5751852d95c5ba3c81a0fbfb67ad";
const RUNTIME: &str = "11f267cda138309d9bdf89db2c7fd4745262e3f3";
const BUILD: &str = "d01deb51af1e252a6a55db0f39308e891e896fbd";
const QUOIN: &str = "602dced53e1b452265ed032e8b205ff858a01176";

#[derive(Clone, Copy)]
struct Source {
    repository: &'static str,
    revision: &'static str,
    path: &'static str,
}

#[derive(Deserialize)]
struct OwnerArtifact {
    id: String,
    operating_contract: OwnerContract,
}

#[derive(Deserialize)]
struct OwnerContract {
    actors: Vec<Actor>,
    transitions: Vec<Operation>,
}

#[derive(Deserialize)]
struct Actor {
    id: String,
    authority: String,
}

#[derive(Deserialize)]
struct Operation {
    operation: String,
    actor: String,
    event: String,
    emitted_events: Vec<String>,
}

macro_rules! board {
    ($path:literal) => {
        Source {
            repository: "ix-board",
            revision: BOARD,
            path: $path,
        }
    };
}

macro_rules! runtime {
    ($path:literal) => {
        Source {
            repository: "ix-runtime",
            revision: RUNTIME,
            path: $path,
        }
    };
}

fn source(machine: &str) -> Option<Source> {
    Some(match machine {
        "M01" => board!("spec/machines/work-intake/machine.md"),
        "M02" => Source {
            repository: "quoin",
            revision: QUOIN,
            path: "spec/machines/design-approval.md",
        },
        "M03" => board!("spec/machines/program-and-scope/machine.md"),
        "M04" => board!("spec/machines/plan-and-dependency-order/machine.md"),
        "M05" => board!("spec/machines/start-and-replenishment-grant/machine.md"),
        "M06" => board!("spec/machines/change/machine.md"),
        "M07" => board!("spec/machines/coordinator-pass/machine.md"),
        "M09" => board!("spec/machines/lane-control/machine.md"),
        "M12" => board!("spec/machines/assignment-ownership-epoch/machine.md"),
        "M14" => board!("spec/machines/operational-intervention/machine.md"),
        "M24" => runtime!("spec/machines/wait-registration/machine.md"),
        "M25" => Source {
            repository: "dev-team",
            revision: DEV_TEAM,
            path: "spec/machines/role-lane-launch/machine_m25.md",
        },
        "M28" => runtime!("spec/machines/child/machine.md"),
        "M29" => runtime!("spec/machines/role-turn/machine.md"),
        "M30" => runtime!("spec/machines/stop-decision/machine.md"),
        "M35" => Source {
            repository: "dev-team",
            revision: DEV_TEAM,
            path: "spec/machines/worktree-candidate/machine_m35.md",
        },
        "M36" => Source {
            repository: "ix-build",
            revision: BUILD,
            path: "spec/machines/M36-logical-build-request.md",
        },
        "M45" => board!("spec/machines/review/machine.md"),
        "M46" => board!("spec/machines/finding/machine.md"),
        "M47" => board!("spec/machines/merge/machine.md"),
        "M48" => board!("spec/machines/closure/machine.md"),
        "M49" => board!("spec/machines/assignment-release/machine.md"),
        "M67" => Source {
            repository: "dev-team",
            revision: DEV_TEAM,
            path: "spec/machines/assessment/machine_m67.md",
        },
        _ => return None,
    })
}

/// Immutable table row and its declared source and destination.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableRow {
    pub id: String,
    pub from: String,
    pub to: String,
    pub guard: String,
}

/// Failure to resolve or validate an immutable generator input.
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("cannot read {source_path}: {reason}")]
    Source { source_path: String, reason: String },
    #[error("invalid binding: {0}")]
    Binding(String),
    #[error("generated guides differ: {0}")]
    Diff(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Format(#[from] std::fmt::Error),
}

fn read_blob(root: &Path, repos: &Path, source: Source) -> Result<String, RenderError> {
    let repository = if source.repository == "dev-team" {
        root.to_path_buf()
    } else {
        repos.join(source.repository)
    };
    let blob = format!("{}:{}", source.revision, source.path);
    let output = Command::new("git")
        .current_dir(repository)
        .args(["show", &blob])
        .output()?;
    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|error| RenderError::Source {
            source_path: blob,
            reason: error.to_string(),
        })
    } else {
        Err(RenderError::Source {
            source_path: blob,
            reason: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        })
    }
}

#[implements("FR-019-AC-1")]
fn owner_contract(source: &str, machine: &str) -> Result<OwnerContract, RenderError> {
    let frontmatter = source
        .strip_prefix("---\n")
        .and_then(|source| source.split_once("\n---\n"))
        .ok_or_else(|| RenderError::Binding(format!("missing {machine} owner frontmatter")))?;
    let value: serde_json::Value = yaml_serde::from_str(frontmatter.0)
        .map_err(|error| RenderError::Binding(format!("{machine}: {error}")))?;
    let operating = value
        .get("operating_contract")
        .ok_or_else(|| RenderError::Binding(format!("{machine}: missing operating_contract")))?;
    factory_machine::model::validate_operating_contract(operating)
        .map_err(|error| RenderError::Binding(format!("{machine}: {error}")))?;
    let artifact: OwnerArtifact = serde_json::from_value(value)
        .map_err(|error| RenderError::Binding(format!("{machine}: {error}")))?;
    let expected = match machine {
        "M07" => "M07-CoordinatorPass",
        "M09" => "M09-LaneControl",
        "M12" => "M12-AssignmentOwnershipEpoch",
        "M14" => "M14-OperationalIntervention",
        _ => machine,
    };
    if artifact.id != expected {
        return Err(RenderError::Binding(format!(
            "expected {machine}, found {}",
            artifact.id
        )));
    }
    Ok(artifact.operating_contract)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use ix_trace_rs::trace;

    const M25: &str = include_str!("../../../spec/machines/role-lane-launch/machine_m25.md");

    #[test]
    #[trace("FR-019-AC-1", "FR-021-AC-1")]
    fn rejects_operating_contract_fields_the_shared_machine_parser_rejects() {
        let valid = owner_contract(M25, "M25");
        assert!(valid.is_ok());

        let mutated = M25.replacen(
            "operating_contract:\n",
            "operating_contract:\n  renderer_only_field: true\n",
            1,
        );
        assert_ne!(mutated, M25);
        assert!(owner_contract(&mutated, "M25").is_err());
    }

    #[test]
    #[trace("FR-019-AC-1")]
    fn accepted_declaration_change_is_parsed_deterministically() {
        let changed = M25.replacen(
            "    - id: authorized_launcher\n      authority: ix://agent-ix/dev-team/FR-1577",
            "    - id: authorized_launcher\n      authority: ix://agent-ix/dev-team/FR-1630",
            1,
        );
        let first = owner_contract(&changed, "M25").unwrap();
        let second = owner_contract(&changed, "M25").unwrap();
        let authority = |contract: &super::OwnerContract| {
            contract
                .actors
                .iter()
                .find(|actor| actor.id == "authorized_launcher")
                .map(|actor| actor.authority.clone())
        };
        assert_eq!(
            authority(&first).as_deref(),
            Some("ix://agent-ix/dev-team/FR-1630")
        );
        assert_eq!(authority(&first), authority(&second));
    }

    #[test]
    #[ignore = "requires exact pinned owner repositories"]
    #[trace("FR-019-AC-1")]
    fn changing_one_binding_declaration_changes_only_its_role_output() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let repos = std::env::var_os("FACTORY_OWNER_REPOS").expect("owner repositories");
        let repos = Path::new(&repos);
        let original = include_str!("../role-bindings.tsv");
        let changed = original.replace(
            "planner\tClarify intake\tM01\tm01_t03\tmove\tE011",
            "planner\tClarify intake\tM01\tm01_t03\tmove\tE012",
        );
        assert_ne!(original, changed);

        let baseline = render_with_declarations(&root, repos, original).unwrap();
        let repeated = render_with_declarations(&root, repos, original).unwrap();
        let altered = render_with_declarations(&root, repos, &changed).unwrap();
        assert_eq!(baseline, repeated);
        assert_eq!(baseline.len(), Role::ALL.len());

        let planner = Path::new(Role::Planner.installed());
        assert_ne!(baseline[planner], altered[planner]);
        for role in Role::ALL.into_iter().filter(|role| *role != Role::Planner) {
            let path = Path::new(role.installed());
            assert_eq!(
                baseline[path],
                altered[path],
                "{} output changed",
                role.name()
            );
        }

        let before: Vec<_> = baseline[planner].lines().collect();
        let after: Vec<_> = altered[planner].lines().collect();
        assert_eq!(before.len(), after.len());
        let changed: Vec<_> = before
            .iter()
            .zip(&after)
            .enumerate()
            .filter_map(|(index, (old, new))| (old != new).then_some(index))
            .collect();
        assert_eq!(changed.len(), 1, "exactly one ordered row must change");
        let row = changed[0];
        assert!(before[row].starts_with("| Clarify intake |"));
        assert!(before[row].contains("ix://agent-ix/ix-board/E011"));
        assert!(before[row].contains("Use only the current authorized owner command"));
        assert!(after[row].starts_with("| Clarify intake |"));
        assert!(after[row].contains("| — | Owner command or exact receipt unavailable |"));
    }
}

// A declared controller/projection actor is never an executable role command.
// Shared case capabilities are constrained by the M29 role profiles and still
// require the current role and owner binding from E158/E159.
fn role_actor(role: Role, machine: &str, actor: &str) -> bool {
    match role {
        Role::Planner => {
            matches!(machine, "M01" | "M02" | "M03" | "M04" | "M05")
                && matches!(
                    actor,
                    "planner" | "planner_or_authorized_controller" | "spec_steward"
                )
        }
        Role::Coordinator => matches!(
            (machine, actor),
            ("M07" | "M12", "coordinator") | ("M09", "operator")
        ),
        Role::CodeLead => matches!(
            (machine, actor),
            (
                "M06",
                "code_lead_through_board" | "authorized_case_owner" | "authorized_lead"
            ) | ("M46", "verification_request")
                | ("M48", "requester")
                | ("M28", "lead_s_native_dispatcher")
        ),
        Role::Coder => matches!(
            (machine, actor),
            ("M06", "authorized_case_owner")
                | ("M46", "proposal_authority")
                | ("M36", "build_requester")
        ),
        Role::Reviewer => matches!((machine, actor), ("M46", "independent_reviewer")),
    }
}

fn verify_operation(
    binding: &Binding,
    role: Role,
    source: Source,
    contract: &OwnerContract,
    events: &BTreeMap<&str, &str>,
) -> Result<VerifiedOperation, RenderError> {
    let mut found = contract
        .transitions
        .iter()
        .filter(|row| row.operation == binding.row);
    let row = found.next().ok_or_else(|| {
        RenderError::Binding(format!(
            "{}/{} has no owning operation",
            binding.owner, binding.row
        ))
    })?;
    if found.next().is_some() {
        return Err(RenderError::Binding(format!(
            "{}/{} is ambiguous",
            binding.owner, binding.row
        )));
    }
    let mut actors = contract.actors.iter().filter(|actor| actor.id == row.actor);
    let actor = actors
        .next()
        .ok_or_else(|| RenderError::Binding(format!("undeclared owner actor {}", row.actor)))?;
    if actors.next().is_some() {
        return Err(RenderError::Binding(format!(
            "ambiguous owner actor {}",
            row.actor
        )));
    }
    let receipt = events
        .get(binding.receipt.as_str())
        .ok_or_else(|| RenderError::Binding(format!("unallocated receipt {}", binding.receipt)))?;
    let exact_receipt =
        *receipt == row.event || row.emitted_events.iter().any(|event| event == receipt);
    let mode = match (binding.kind.as_str(), exact_receipt) {
        ("move", true) if role_actor(role, &binding.owner, &row.actor) => BindingMode::Command,
        ("observed", true) => BindingMode::Observation,
        ("move", true) if binding.owner == "M35" && binding.row == "m35_t06_created_1_1" => {
            BindingMode::Observation
        }
        ("move" | "observed", _) => BindingMode::Unavailable,
        _ => return Err(RenderError::Binding(binding.kind.to_string())),
    };
    Ok(VerifiedOperation {
        role,
        machine: binding.owner.clone(),
        operation: row.operation.clone(),
        model_revision: source.revision,
        actor: actor.id.clone(),
        authority: actor.authority.clone(),
        trigger: row.event.clone(),
        receipt: (*receipt).into(),
        mode,
    })
}

/// Load transition IDs from an accepted immutable Markdown machine artifact.
pub fn table_rows(
    root: &Path,
    repos: &Path,
    machine: &str,
) -> Result<BTreeMap<String, TableRow>, RenderError> {
    let source = source(machine).ok_or_else(|| RenderError::Binding(machine.to_string()))?;
    let text = read_blob(root, repos, source)?;
    let mut rows = BTreeMap::new();
    for line in text
        .lines()
        .skip_while(|line| *line != "## Transitions")
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
    {
        let fields: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        let [from, to, id, guard, _] = fields.as_slice() else {
            continue;
        };
        if *from == "From" || from.starts_with('-') {
            continue;
        }
        let row = TableRow {
            id: id.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            guard: guard.to_string(),
        };
        if rows.insert(id.to_string(), row).is_some() {
            return Err(RenderError::Binding(format!("{machine}/{id} is ambiguous")));
        }
    }
    if rows.is_empty() {
        return Err(RenderError::Binding(format!(
            "{machine} has no transition rows"
        )));
    }
    Ok(rows)
}

fn check_protocol(root: &Path, repos: &Path) -> Result<(), RenderError> {
    let required = [
        (
            "M25",
            &["m25_t06_validating_1_1", "m25_t28_prepared_1_1"][..],
        ),
        ("M29", &["E158", "E159", "E160", "E161", "E105", "E126"][..]),
        (
            "M30",
            &["E209", "E210", "AllowComplete", "AllowWait", "AllowHandoff"][..],
        ),
    ];
    for (machine, terms) in required {
        let source = source(machine).ok_or_else(|| RenderError::Binding(machine.to_string()))?;
        let text = read_blob(root, repos, source)?;
        for term in terms {
            if !text.contains(term) {
                return Err(RenderError::Binding(format!(
                    "{machine}/{term} is unavailable"
                )));
            }
        }
    }
    Ok(())
}

/// Verify renderable owner bindings from their exact immutable operations.
pub fn verified_operations(root: &Path, repos: &Path) -> Result<VerifiedOperations, RenderError> {
    verified_operations_for(root, repos, &bindings())
}

fn verified_operations_for(
    root: &Path,
    repos: &Path,
    declared: &[Binding],
) -> Result<VerifiedOperations, RenderError> {
    check_protocol(root, repos)?;
    let catalog = read_blob(
        root,
        repos,
        Source {
            repository: "dev-team",
            revision: DEV_TEAM,
            path: "spec/functional/FR-1546-factory-event-catalogue.md",
        },
    )?;
    let events: BTreeMap<_, _> = catalog
        .lines()
        .filter_map(|line| {
            let event = line.strip_prefix("| ")?.split_once(' ')?.0;
            event.strip_prefix('E')?.parse::<u16>().ok()?;
            let canonical = line
                .split('|')
                .map(|cell| cell.trim().trim_matches('`'))
                .find(|cell| {
                    cell.starts_with("ix://agent-ix/") && cell.rsplit('/').next() == Some(event)
                })?;
            Some((event, canonical))
        })
        .collect();
    let mut contracts = BTreeMap::new();
    let mut unique = BTreeSet::new();
    let mut operations = Vec::new();
    for binding in declared {
        let role = Role::ALL
            .into_iter()
            .find(|role| role.name() == binding.role)
            .ok_or_else(|| RenderError::Binding(format!("unknown role {}", binding.role)))?;
        if !unique.insert((
            binding.role.clone(),
            binding.owner.clone(),
            binding.row.clone(),
        )) {
            return Err(RenderError::Binding(format!(
                "duplicate role row {}",
                binding.row
            )));
        }
        let owner = source(&binding.owner)
            .ok_or_else(|| RenderError::Binding(binding.owner.to_string()))?;
        let contract = match contracts.entry(binding.owner.clone()) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => entry.insert(owner_contract(
                &read_blob(root, repos, owner)?,
                &binding.owner,
            )?),
        };
        operations.push(verify_operation(&binding, role, owner, contract, &events)?);
    }
    Ok(VerifiedOperations(operations))
}

/// Render all installed role references from the pinned owner tables.
#[implements("FR-019-AC-1")]
pub fn render(root: &Path, repos: &Path) -> Result<BTreeMap<PathBuf, String>, RenderError> {
    render_with_declarations(root, repos, include_str!("../role-bindings.tsv"))
}

#[implements("FR-019-AC-1")]
fn render_with_declarations(
    root: &Path,
    repos: &Path,
    declarations: &str,
) -> Result<BTreeMap<PathBuf, String>, RenderError> {
    let parsed = bindings_from(declarations);
    let verified = verified_operations_for(root, repos, &parsed)?;
    let mut owners = BTreeMap::new();
    let mut output = BTreeMap::new();
    for role in Role::ALL {
        let path = PathBuf::from(role.installed());
        let mut guide = format!("# Managed factory guidance for {}\n\n", role.name());
        guide.push_str("Use this guide once the owning service verifies the exact role, native profile, session generation, assignment and case. Unavailable or refused managed authority ends the invocation. The separately selected manual route uses the instructions in the parent skill.\n\n");
        guide.push_str("Board E158 reads the protected case and E159 selects one move on its immutable revision. A qualified command records the original E160 attempt and reads back its provider effect before Board E161 records the move. The table identifies the owning operation or receipt. A row supplies no command until the owning adapter returns its current authorized binding.\n\n");
        guide.push_str("| Role binding | Owner row | State change | Original receipt | Managed use |\n|---|---|---|---|---|\n");
        let mut count = 0;
        for (binding, operation) in parsed
            .iter()
            .zip(&verified.0)
            .filter(|(_, operation)| operation.role == role)
        {
            if !owners.contains_key(&binding.owner) {
                owners.insert(
                    binding.owner.clone(),
                    table_rows(root, repos, &binding.owner)?,
                );
            }
            let owner = source(&binding.owner)
                .ok_or_else(|| RenderError::Binding(binding.owner.to_string()))?;
            let row = owners
                .get(&binding.owner)
                .and_then(|rows| rows.get(&binding.row))
                .ok_or_else(|| {
                    RenderError::Binding(format!(
                        "{}/{} is unavailable",
                        binding.owner, binding.row
                    ))
                })?;
            let (receipt, mode) = match operation.mode {
                BindingMode::Command => (
                    operation.receipt.as_str(),
                    "Use only the current authorized owner command",
                ),
                BindingMode::Observation => (operation.receipt.as_str(), "Observe only"),
                BindingMode::Unavailable => ("—", "Owner command or exact receipt unavailable"),
            };
            writeln!(
                guide,
                "| {} | [{} / {}](https://github.com/agent-ix/{}/blob/{}/{}) | {} → {} | {} | {} |",
                binding.label,
                binding.owner,
                row.id,
                owner.repository,
                owner.revision,
                owner.path,
                row.from,
                row.to,
                receipt,
                mode
            )?;
            count += 1;
        }
        if count == 0 {
            return Err(RenderError::Binding(format!(
                "{} has no bindings",
                role.name()
            )));
        }
        guide.push_str("\nA wait requires the original registered E122 for the exact obligation, provider and generation and verified wake coverage. On E126, re-read both the original provider request and the current case. Verified recipient E105 and exact Board adoption E075 cover only the corresponding handoff. Managed Stop sends the exact E209 and holds until its allowing Runtime E210 covers outstanding custody. HALT and ROLE_STATE can summarize the recorded result.\n");
        output.insert(path, guide);
    }
    Ok(output)
}

/// Compare the committed guide bytes against regenerated output.
pub fn check(root: &Path, repos: &Path) -> Result<(), RenderError> {
    let different: Vec<_> = render(root, repos)?
        .into_iter()
        .filter_map(|(path, content)| match fs::read(root.join(&path)) {
            Ok(existing) if existing == content.as_bytes() => None,
            _ => Some(path.display().to_string()),
        })
        .collect();
    if different.is_empty() {
        Ok(())
    } else {
        Err(RenderError::Diff(different.join(", ")))
    }
}

/// Materialize the five guidance files under the explicit repository root.
pub fn write(root: &Path, repos: &Path) -> Result<(), RenderError> {
    for (path, content) in render(root, repos)? {
        let path = root.join(path);
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(path, content)?;
    }
    Ok(())
}
