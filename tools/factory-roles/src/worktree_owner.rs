//! Production composition for M35's Board-owned case binding readback.

use ix_factory_contracts::{
    Validate,
    event::{AssignmentCaseBindingReadbackV2, BuildCaseBindingV2},
    identity::{QualifiedRef, SubjectRevision},
};
use ix_trace_rs::implements;
use std::{path::PathBuf, process::Command};

use crate::{
    Case, Delivery, Input, Occurrence, Owner, Persisted, Receipt, Refusal,
    worktree::{self, Effect, Event, Evidence, State},
};

/// The one M12 readback needed to qualify a managed E163 case binding.
///
/// Implementations must call the Board M12 owner with these exact lookup
/// coordinates. The returned pin is owner evidence; the request's requester
/// and operation remain Build-authenticated and are joined by this adapter.
pub trait CaseBindingReadbackV2 {
    fn case_binding_readback_v2(
        &mut self,
        assignment: &QualifiedRef,
        case: &SubjectRevision,
    ) -> Result<AssignmentCaseBindingReadbackV2, Refusal>;
}

/// Refusing boundary until Board exports the cross-crate M12 owner API.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableCaseBindingReadbackV2;

impl CaseBindingReadbackV2 for UnavailableCaseBindingReadbackV2 {
    fn case_binding_readback_v2(
        &mut self,
        _: &QualifiedRef,
        _: &SubjectRevision,
    ) -> Result<AssignmentCaseBindingReadbackV2, Refusal> {
        Err(Refusal::Unknown)
    }
}

/// Board M12 readback over the authenticated `ix-board` CLI boundary.
///
/// The CLI resolves caller identity from the running protected program and
/// verifies current assignment custody. This adapter supplies only the exact
/// lookup coordinates and never derives owner facts from them.
#[derive(Clone, Debug)]
pub struct BoardCliCaseBindingReadbackV2 {
    program: String,
    executable: PathBuf,
}

impl BoardCliCaseBindingReadbackV2 {
    /// Use the installed `ix-board` executable for this protected program.
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            executable: PathBuf::from("ix-board"),
        }
    }

    /// Select an executable path, primarily for deployments with a pinned
    /// installation location. This still executes the binary directly.
    pub fn with_executable(program: impl Into<String>, executable: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            executable: executable.into(),
        }
    }

    fn arguments(
        &self,
        assignment: &QualifiedRef,
        case: &SubjectRevision,
    ) -> Result<[String; 8], Refusal> {
        let assignment = serde_json::to_string(assignment).map_err(|_| Refusal::Scope)?;
        let case = serde_json::to_string(case).map_err(|_| Refusal::Scope)?;
        Ok([
            "coordinator".into(),
            "case-binding-v2".into(),
            "--program".into(),
            self.program.clone(),
            "--assignment".into(),
            assignment,
            "--case".into(),
            case,
        ])
    }
}

impl CaseBindingReadbackV2 for BoardCliCaseBindingReadbackV2 {
    fn case_binding_readback_v2(
        &mut self,
        assignment: &QualifiedRef,
        case: &SubjectRevision,
    ) -> Result<AssignmentCaseBindingReadbackV2, Refusal> {
        let args = self.arguments(assignment, case)?;
        // Keep each CLI option and value in its own argv entry. In particular,
        // JSON selector strings must never be reinterpreted by a shell.
        let output = Command::new(&self.executable)
            .arg(&args[0])
            .arg(&args[1])
            .arg(&args[2])
            .arg(&args[3])
            .arg(&args[4])
            .arg(&args[5])
            .arg(&args[6])
            .arg(&args[7])
            .output()
            .map_err(|_| Refusal::Unknown)?;
        if !output.status.success() {
            return Err(Refusal::Unknown);
        }
        let binding: AssignmentCaseBindingReadbackV2 =
            serde_json::from_slice(&output.stdout).map_err(|_| Refusal::Unknown)?;
        binding.validate().map_err(|_| Refusal::Scope)?;
        Ok(binding)
    }
}

/// Add exact M12 evidence to the existing protected M35 owner port.
///
/// This wrapper owns no M35 state and has no local persistence. The supplied
/// owner remains responsible for the M35 occurrence, case cut, and commit.
pub struct ProductionOwner<P, B> {
    protected: P,
    board: B,
}

struct BorrowedOwner<'a, P>(&'a mut P);

impl<P> Owner<Event, State, Effect, Evidence> for BorrowedOwner<'_, P>
where
    P: Owner<Event, State, Effect, Evidence>,
{
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<Event, State, Effect>>, Refusal> {
        self.0.original(subject, occurrence)
    }

    fn read(&mut self, input: &Input<Event>) -> Result<(Case<State>, Evidence), Refusal> {
        self.0.read(input)
    }

    fn persist(
        &mut self,
        receipt: Receipt<Event, State, Effect>,
    ) -> Result<Persisted<Event, State, Effect>, Refusal> {
        self.0.persist(receipt)
    }
}

struct BorrowedReadback<'a, B>(&'a mut B);

impl<B: CaseBindingReadbackV2> CaseBindingReadbackV2 for BorrowedReadback<'_, B> {
    fn case_binding_readback_v2(
        &mut self,
        assignment: &QualifiedRef,
        case: &SubjectRevision,
    ) -> Result<AssignmentCaseBindingReadbackV2, Refusal> {
        self.0.case_binding_readback_v2(assignment, case)
    }
}

impl<P, B> ProductionOwner<P, B> {
    pub fn new(protected: P, board: B) -> Self {
        Self { protected, board }
    }
}

impl<P, B> Owner<Event, State, Effect, Evidence> for ProductionOwner<P, B>
where
    P: Owner<Event, State, Effect, Evidence>,
    B: CaseBindingReadbackV2,
{
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<Event, State, Effect>>, Refusal> {
        self.protected.original(subject, occurrence)
    }

    #[implements("FR-1596-AC-2")]
    fn read(&mut self, input: &Input<Event>) -> Result<(Case<State>, Evidence), Refusal> {
        let (case, mut evidence) = self.protected.read(input)?;
        evidence.authorized_case_binding = None;
        if !matches!(
            &input.body,
            Event::Queue(_) | Event::BuildAdmitted(_) | Event::BuildEnded(_)
        ) {
            return Ok((case, evidence));
        }
        let Some(build) = evidence.original_build.as_ref() else {
            return Ok((case, evidence));
        };
        let Some(request_binding) = build.case_binding.as_ref() else {
            return Ok((case, evidence));
        };

        let selector_case = SubjectRevision {
            subject: request_binding.case.clone(),
            revision: request_binding.case_revision.clone(),
        };
        let board_binding = self
            .board
            .case_binding_readback_v2(&request_binding.assignment, &selector_case)?;
        board_binding.validate().map_err(|_| Refusal::Scope)?;
        // FR-1546 canonicalizes Assignment to `assignment`. Preserve the
        // owner's identity exactly; never repair a mismatched owner response.
        if board_binding.assignment.kind != "assignment"
            || request_binding.assignment != board_binding.assignment
            || request_binding.case != board_binding.case
            || request_binding.case_revision != board_binding.case_revision
        {
            return Err(Refusal::Scope);
        }

        let authorized = BuildCaseBindingV2 {
            assignment: board_binding.assignment,
            assignment_revision: board_binding.assignment_revision,
            case: board_binding.case,
            case_revision: board_binding.case_revision,
            role_definition: board_binding.role_definition,
            role_definition_revision: board_binding.role_definition_revision,
            task_kind_definition: board_binding.task_kind_definition,
            task_kind_definition_revision: board_binding.task_kind_definition_revision,
            assignment_epoch: board_binding.assignment_epoch,
            requester: request_binding.requester.clone(),
            operation: request_binding.operation.clone(),
            program_revision: board_binding.program_revision,
            ticket: evidence.reserved_ticket.clone(),
            worktree: evidence.reserved_worktree.clone(),
        };
        authorized.validate().map_err(|_| Refusal::Scope)?;
        evidence.authorized_case_binding = Some(authorized);
        Ok((case, evidence))
    }

    fn persist(
        &mut self,
        receipt: Receipt<Event, State, Effect>,
    ) -> Result<Persisted<Event, State, Effect>, Refusal> {
        self.protected.persist(receipt)
    }
}

/// The production M35 entry: Board-backed owner evidence and the M35 reducer
/// use the same caller path as the managed build-result consumer.
#[implements("FR-1596-AC-2")]
pub fn handle(
    protected: &mut impl Owner<Event, State, Effect, Evidence>,
    board: &mut impl CaseBindingReadbackV2,
    input: &Input<Event>,
) -> Result<Delivery<State, Effect>, Refusal> {
    worktree::handle(
        &mut ProductionOwner::new(BorrowedOwner(protected), BorrowedReadback(board)),
        input,
    )
}

#[cfg(test)]
mod board_cli_tests {
    use super::*;

    fn selector() -> (QualifiedRef, SubjectRevision) {
        let assignment = QualifiedRef {
            kind: "assignment".into(),
            issuer: "ix-board/M12".into(),
            issued_id: "assignment-7".into(),
        };
        let case = SubjectRevision {
            subject: QualifiedRef {
                kind: "case".into(),
                issuer: "ix-board/M12".into(),
                issued_id: "case-9".into(),
            },
            revision: "rev-3".into(),
        };
        (assignment, case)
    }

    #[test]
    fn board_cli_arguments_preserve_exact_selector_json() {
        let cli = BoardCliCaseBindingReadbackV2::new("protected-program");
        let (assignment, case) = selector();

        assert_eq!(
            cli.arguments(&assignment, &case).unwrap(),
            [
                "coordinator",
                "case-binding-v2",
                "--program",
                "protected-program",
                "--assignment",
                r#"{"kind":"assignment","issuer":"ix-board/M12","issued_id":"assignment-7"}"#,
                "--case",
                r#"{"subject":{"kind":"case","issuer":"ix-board/M12","issued_id":"case-9"},"revision":"rev-3"}"#,
            ]
        );
    }

    #[test]
    fn board_cli_refuses_missing_binary_nonzero_exit_and_malformed_output() {
        let (assignment, case) = selector();
        let missing = BoardCliCaseBindingReadbackV2::with_executable(
            "protected-program",
            "/missing/ix-board-test-binary",
        );
        assert_eq!(
            missing.clone().case_binding_readback_v2(&assignment, &case),
            Err(Refusal::Unknown)
        );

        let nonzero =
            BoardCliCaseBindingReadbackV2::with_executable("protected-program", "/usr/bin/false");
        assert_eq!(
            nonzero.clone().case_binding_readback_v2(&assignment, &case),
            Err(Refusal::Unknown)
        );

        let mut malformed =
            BoardCliCaseBindingReadbackV2::with_executable("protected-program", "/usr/bin/echo");
        assert_eq!(
            malformed.case_binding_readback_v2(&assignment, &case),
            Err(Refusal::Unknown)
        );
    }
}
