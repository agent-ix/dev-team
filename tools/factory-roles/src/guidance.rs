//! Stable role and native-capability binding used by the guides and callers.

use std::collections::BTreeSet;

use ix_trace_rs::implements;

use crate::{Record, Refusal, need, same};

/// A role reference has one installed location.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    Planner,
    Coordinator,
    CodeLead,
    Coder,
    Reviewer,
}

impl Role {
    /// All generated roles in installation order.
    pub const ALL: [Self; 5] = [
        Self::Planner,
        Self::Coordinator,
        Self::CodeLead,
        Self::Coder,
        Self::Reviewer,
    ];

    /// The role's registered name in the binding manifest.
    pub fn name(self) -> &'static str {
        match self {
            Self::Planner => "planner",
            Self::Coordinator => "coordinator",
            Self::CodeLead => "code-lead",
            Self::Coder => "coder",
            Self::Reviewer => "reviewer",
        }
    }

    /// The repository and installed bundle path for this exact role.
    pub fn installed(self) -> &'static str {
        match self {
            Self::Planner => "skills/team-planner/references/factory.md",
            Self::Coordinator => "skills/coordinator/references/factory.md",
            Self::CodeLead => "skills/code-lead/references/factory.md",
            Self::Coder => "skills/coder/references/factory.md",
            Self::Reviewer => "skills/reviewer/references/factory.md",
        }
    }
}

/// One verified M29/M30 execution binding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Turn {
    pub role: Role,
    pub profile: Record,
    pub case: Record,
    pub assignment: Record,
    pub generation: Record,
}

/// M29's exact move selection at one protected cut.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Selection {
    pub turn: Turn,
    pub row: String,
    pub permission: Record,
}

/// Runtime's protected Stop decision and exact custody release disposition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stop {
    pub turn: Turn,
    pub request: Record,
    pub decision: Record,
    pub disposition: StopDisposition,
}

/// Runtime dispositions from the accepted M30 contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopDisposition {
    AllowComplete,
    AllowWait,
    AllowHandoff,
    AllowException,
    Continue,
    Refused,
    CannotDecide,
}

/// Authenticated current Board/Runtime reads. Implementations belong at the
/// native service boundary. A user-supplied declaration cannot implement it.
pub trait TurnOwner {
    /// Obtain the current protected role and exact native profile.
    fn current(&mut self) -> Result<Turn, Refusal>;

    /// Obtain the exact original E159 move selection from Board.
    fn selected(&mut self) -> Result<Option<Selection>, Refusal>;

    /// Obtain the original authenticated E210 for the exact request.
    fn stop(&mut self, request: &Record) -> Result<Option<Stop>, Refusal>;
}

/// Choose a generated guide from authenticated runtime scope.
#[implements("FR-019-AC-1")]
pub fn installed_guide(
    owner: &mut impl TurnOwner,
    expected: &Turn,
) -> Result<&'static str, Refusal> {
    same(expected, &owner.current()?)?;
    Ok(expected.role.installed())
}

/// Require both exact M29 selection and a role binding for that owner row.
#[implements("FR-019-AC-2")]
pub fn selected_move(owner: &mut impl TurnOwner, expected: &Turn) -> Result<Selection, Refusal> {
    same(expected, &owner.current()?)?;
    let selection = owner.selected()?.ok_or(Refusal::Unknown)?;
    same(&selection.turn, expected)?;
    same(selection.permission.issuer.as_str(), "ix-board/M29")?;
    if !executable_rows(expected.role).contains(selection.row.as_str()) {
        return Err(Refusal::NoMove);
    }
    Ok(selection)
}

/// Only an exact allowing E210 supplies managed Stop release.
#[implements("FR-019-AC-6")]
pub fn allow_stop(
    owner: &mut impl TurnOwner,
    expected: &Turn,
    request: &Record,
) -> Result<StopDisposition, Refusal> {
    same(expected, &owner.current()?)?;
    let result = owner.stop(request)?;
    let result = need(result.as_ref())?;
    same(&result.turn, expected)?;
    same(&result.request, request)?;
    same(result.decision.issuer.as_str(), "ix-runtime/M30")?;
    match result.disposition {
        StopDisposition::AllowComplete
        | StopDisposition::AllowWait
        | StopDisposition::AllowHandoff
        | StopDisposition::AllowException => Ok(result.disposition),
        _ => Err(Refusal::NoMove),
    }
}

pub(crate) fn executable_rows(role: Role) -> BTreeSet<&'static str> {
    bindings()
        .filter(|binding| binding.role == role.name() && binding.kind == "move")
        .map(|binding| binding.row)
        .collect()
}

pub(crate) struct Binding {
    pub role: &'static str,
    pub label: &'static str,
    pub owner: &'static str,
    pub row: &'static str,
    pub kind: &'static str,
    pub receipt: &'static str,
}

pub(crate) fn bindings() -> impl Iterator<Item = Binding> {
    include_str!("../role-bindings.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            let [role, label, owner, row, kind, receipt] = fields.as_slice() else {
                return None;
            };
            Some(Binding {
                role,
                label,
                owner,
                row,
                kind,
                receipt,
            })
        })
}
