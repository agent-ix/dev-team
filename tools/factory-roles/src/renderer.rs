//! Offline generation from immutable owning lifecycle sources.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::implements;

use crate::guidance::{Role, bindings};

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

/// Render all installed role references from the pinned owner tables.
#[implements("FR-019-AC-1")]
pub fn render(root: &Path, repos: &Path) -> Result<BTreeMap<PathBuf, String>, RenderError> {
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
    let events: BTreeSet<_> = catalog
        .lines()
        .filter_map(|line| {
            let item = line.strip_prefix("| E")?.split_once(' ')?.0;
            item.parse::<u16>().ok()
        })
        .collect();
    let mut owners = BTreeMap::new();
    let mut unique = BTreeSet::new();
    let mut output = BTreeMap::new();
    let parsed: Vec<_> = bindings().collect();
    for role in Role::ALL {
        let path = PathBuf::from(role.installed());
        let mut guide = format!("# Managed factory guidance for {}\n\n", role.name());
        guide.push_str("Use this guide once the owning service verifies the exact role, native profile, session generation, assignment and case. Unavailable or refused managed authority ends the invocation. The separately selected manual route uses the instructions in the parent skill.\n\n");
        guide.push_str("Board E158 reads the protected case and E159 selects one move on its immutable revision. A qualified command records the original E160 attempt and reads back its provider effect before Board E161 records the move. The table identifies the owning operation or receipt. A row supplies no command until the owning adapter returns its current authorized binding.\n\n");
        guide.push_str("| Role binding | Owner row | State change | Original receipt | Managed use |\n|---|---|---|---|---|\n");
        let mut count = 0;
        for binding in parsed.iter().filter(|binding| binding.role == role.name()) {
            if !unique.insert((binding.role, binding.owner, binding.row)) {
                return Err(RenderError::Binding(format!(
                    "duplicate role row {}",
                    binding.row
                )));
            }
            if !owners.contains_key(binding.owner) {
                owners.insert(binding.owner, table_rows(root, repos, binding.owner)?);
            }
            let owner = source(binding.owner)
                .ok_or_else(|| RenderError::Binding(binding.owner.to_string()))?;
            let row = owners
                .get(binding.owner)
                .and_then(|rows| rows.get(binding.row))
                .ok_or_else(|| {
                    RenderError::Binding(format!(
                        "{}/{} is unavailable",
                        binding.owner, binding.row
                    ))
                })?;
            let number = binding
                .receipt
                .strip_prefix('E')
                .and_then(|id| id.parse::<u16>().ok());
            if !number.is_some_and(|number| events.contains(&number)) {
                return Err(RenderError::Binding(format!(
                    "unallocated receipt {}",
                    binding.receipt
                )));
            }
            let mode = match binding.kind {
                "move" => "Use only the current authorized owner command",
                "observed" => "Observe only",
                _ => return Err(RenderError::Binding(binding.kind.to_string())),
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
                binding.receipt,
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
    if unique.len() != parsed.len() {
        return Err(RenderError::Binding(
            "unknown role or unmatched role binding".into(),
        ));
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
