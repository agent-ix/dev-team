//! Stable role and native-capability binding used by the guides and callers.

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
    pub command: Option<NativeCommand>,
}

/// Protected command producer and exact row's required original receipt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeCommand {
    pub owner: String,
    pub row: String,
    pub revision: String,
    pub actor: String,
    pub trigger: String,
    pub receipt: String,
    pub binding: Record,
}

/// Read-only projection of the pinned owner operation, independent of E159.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedOperation {
    pub(crate) role: Role,
    pub(crate) machine: String,
    pub(crate) operation: String,
    pub(crate) model_revision: &'static str,
    pub(crate) actor: String,
    pub(crate) authority: String,
    pub(crate) trigger: String,
    pub(crate) receipt: String,
    pub(crate) mode: BindingMode,
}

/// The accepted source classifies each binding before either consumer uses it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BindingMode {
    Command,
    Observation,
    Unavailable,
}

/// Immutable capability projection constructed by the pinned owner loader.
#[derive(Default)]
pub struct VerifiedOperations(pub(crate) Vec<VerifiedOperation>);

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
pub fn selected_move(
    owner: &mut impl TurnOwner,
    expected: &Turn,
    operations: &VerifiedOperations,
) -> Result<Selection, Refusal> {
    if expected != &owner.current()? {
        return Err(Refusal::Unknown);
    }
    let selection = owner.selected()?.ok_or(Refusal::Unknown)?;
    if &selection.turn != expected {
        return Err(Refusal::Unknown);
    }
    same(selection.permission.issuer.as_str(), "ix-board/M29")?;
    let binding = operations
        .0
        .iter()
        .find(|operation| {
            operation.role == expected.role
                && operation.mode == BindingMode::Command
                && operation.operation == selection.row
        })
        .ok_or(Refusal::NoMove)?;
    let command = need(selection.command.as_ref())?;
    same(command.owner.as_str(), binding.machine.as_str())?;
    same(&command.row, &binding.operation)?;
    same(command.revision.as_str(), binding.model_revision)?;
    same(&command.actor, &binding.actor)?;
    same(&command.trigger, &binding.trigger)?;
    same(&command.receipt, &binding.receipt)?;
    same(&command.binding.issuer, &binding.authority)?;
    if command.binding.id.is_empty() || command.binding.revision.is_empty() {
        return Err(Refusal::Unknown);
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

pub(crate) struct Binding {
    pub role: String,
    pub label: String,
    pub owner: String,
    pub row: String,
    pub kind: String,
    pub receipt: String,
}

#[implements("FR-019-AC-1")]
pub(crate) fn bindings_from(declarations: &str) -> Vec<Binding> {
    declarations
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            let [role, label, owner, row, kind, receipt] = fields.as_slice() else {
                return None;
            };
            Some(Binding {
                role: (*role).to_owned(),
                label: (*label).to_owned(),
                owner: (*owner).to_owned(),
                row: (*row).to_owned(),
                kind: (*kind).to_owned(),
                receipt: (*receipt).to_owned(),
            })
        })
        .collect()
}

pub(crate) fn bindings() -> Vec<Binding> {
    bindings_from(include_str!("../role-bindings.tsv"))
}
