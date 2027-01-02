//! M35 candidate custody. Board owns the revision compare and record.

use std::collections::{BTreeMap, BTreeSet};

use ix_factory_contracts::{Validate, event::BuildCaseBindingV2, identity::QualifiedRef};
use ix_trace_rs::implements;

use crate::{
    Admission, Case, Decision, Delivery, Input, Owner, Record, Refusal, admit, issuer, need,
    receive, same,
};

/// Original ticket and repository reservation coordinates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Binding {
    pub ticket: String,
    pub tenant: String,
    pub repository: Record,
    pub case: Record,
    pub epoch: String,
    pub generation: String,
    pub path: String,
    pub branch: String,
    pub base: String,
    pub editor: Record,
    pub specification: Record,
}

/// Owner-proved local checkout identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Checkout {
    pub binding: Binding,
    pub original_attempt: Record,
    pub readback: Record,
}

/// E184 resolves to this original owner commit, with the same binding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommittedBinding {
    pub reservation: Record,
    pub receipt: Record,
    pub binding: Binding,
}

/// The exact protected original creation deadline and readback.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreationReadback {
    pub attempt: Record,
    pub evidence: Record,
    pub expiry: u64,
    pub disposition: CreationDisposition,
}

/// Owner conclusion about the original attempt's residue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CreationDisposition {
    Absent,
    /// Exact possibly created resources and their authenticated disposition issuers.
    Possible(BTreeMap<Record, String>),
}

/// Original build binding. Admission adds an attempt without replacing the request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Build {
    pub request: Record,
    /// Exact M36 queue instance that issued the request's event receipts.
    pub owner: String,
    pub operation: Record,
    pub worktree: Binding,
    /// Exact Board M12-backed E163 v2 managed case binding.
    pub case_binding: Option<BuildCaseBindingV2>,
    pub source: String,
    pub execution: Option<(Record, Record)>,
}

/// Original E165, separate from its queued or admitted request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildResult {
    pub build: Build,
    pub receipt: Record,
    pub outcome: BuildOutcome,
}

/// Retain the original terminal classification, including proof of nonexecution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuildOutcome {
    Exited(i32),
    DidNotRun(Record),
    Lost(Record),
}

/// Exact candidate as frozen by Board.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {
    pub tenant: String,
    pub repository: Record,
    pub pull: String,
    pub branch: String,
    pub target: String,
    pub pre_merge_base: String,
    pub head: String,
}

/// The actual original E201 result, held separately from lawful delivery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Merge {
    pub receipt: Record,
    pub candidate: Candidate,
    pub commit: String,
}

/// Board's protected disposition joins the M31-T19 commit and original E161.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MergeDisposition {
    pub commit: Record,
    pub reported: Record,
    pub intent: Record,
    pub binding: Binding,
    pub merged: Merge,
}

/// Exact issuer arm required by the E206 contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReleaseAuthority {
    CaseRole(Record),
    BoardRelease(Record),
}

/// Ordered scope of a cleanup request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cleanup {
    pub occurrence: Record,
    pub binding: Binding,
    pub authority: ReleaseAuthority,
    pub independent_disposition: Option<Record>,
    pub resources: Vec<Record>,
    pub exclusions: Vec<Record>,
}

/// Exact M14 obligation, owner and deadline for the original occurrence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Duty {
    pub obligation: Record,
    pub deadline: Record,
    pub operation: Record,
    pub binding: Binding,
}

/// Ordered recovery custody from the protected E084 for an uncertain create.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreationCleanup {
    pub duty: Duty,
    pub original_readback: Record,
    pub resources: Vec<Record>,
    pub exclusions: Vec<Record>,
}

/// The original E207 joined to the creation recovery's protected scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreationDispositionReceipt {
    pub receipt: Record,
    pub version: u32,
    pub scope: CreationCleanup,
    pub dispositions: Vec<ResourceDisposition>,
}

/// Original M14 cleanup scope, including a positive inapplicability readback.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CleanupDuty {
    Required(Box<Duty>),
    NoDuty(Record),
}

/// Whole resource disposition for one item in the original ordered request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResourceDisposition {
    Removed { resource: Record, receipt: Record },
    Preserved { resource: Record, custody: Record },
}

impl ResourceDisposition {
    fn resource(&self) -> &Record {
        match self {
            Self::Removed { resource, .. } | Self::Preserved { resource, .. } => resource,
        }
    }
}

/// Worktree and candidate lifecycle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Requested,
    Reserved,
    Created,
    Bound,
    Editing,
    Verifying,
    Published,
    Frozen,
    Revising,
    MergeObserved,
    DeliveryDisputed,
    Delivered,
    Releasing,
    Released,
    Preserved,
}

/// Board custody state and exact resources associated with this candidate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    pub phase: Phase,
    pub binding: Binding,
    pub creation: Option<Record>,
    pub builds: BTreeMap<Record, Build>,
    pub terminal_builds: BTreeMap<Record, BuildResult>,
    pub resume_after_build: Option<Phase>,
    pub candidate: Option<Candidate>,
    pub merge: Option<Merge>,
    pub cleanup: Option<Cleanup>,
    pub uncertain_creation: Option<CreationReadback>,
    pub creation_cleanup: Option<CreationCleanup>,
    pub duty: Option<Duty>,
    pub residue: BTreeSet<Record>,
}

/// Inputs read through the authorized owner ports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    Reserve(Record),
    ReservationRefused(Record),
    Created(Checkout),
    CreationExpired(CreationReadback),
    CreationFailed(CreationReadback),
    CommitBinding(Record),
    Bound(CommittedBinding),
    Edit(Record),
    Queue(Build),
    BuildAdmitted(Build),
    BuildEnded(BuildResult),
    Publish(Candidate),
    ObserveRef(Candidate),
    PullStatus {
        candidate: Candidate,
        readback: Record,
        kind: PullStatus,
    },
    Correction {
        receipt: Record,
        kind: Correction,
    },
    Freeze(Candidate),
    Supersede(Candidate),
    Refreeze(Candidate),
    NewEditor(CommittedBinding),
    ChildEnded {
        child: Record,
        receipt: Record,
        disposition: ChildDisposition,
    },
    GoverningSpec(Record),
    CaseBlocked(Record),
    ActualMerge(Merge),
    ProtectedMerge(MergeDisposition),
    AuthorityDisputed(Record),
    Obligation(Duty),
    DutyDue(Duty),
    RequestCleanup(Cleanup),
    ConfirmCleanup(Vec<ResourceDisposition>),
    CleanupEvidence {
        receipt: Record,
        expired: bool,
    },
}

/// Attributable M28 child outcome while the worktree stays in case custody.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChildDisposition {
    Unresolved,
    Closed,
}

/// Attributable repository status changes retained without advancing a freeze.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PullStatus {
    Draft,
    Status,
}

/// Review findings or governing-design changes on the frozen scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Correction {
    Review,
    Design,
}

/// Positive resource safety readbacks at the exact worktree generation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SafeRemoval {
    pub binding: Binding,
    pub checkout: Record,
    pub no_live_holder: Record,
    pub clean_and_pushed: Record,
    pub path_policy: Record,
}

/// The absence of a conflicting checkout is a positive Board readback.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reservation {
    pub binding: Binding,
    pub operation: Record,
    pub clock_bound: u64,
}

/// Owner evidence on one immutable case revision.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Evidence {
    pub current_binding: Option<Binding>,
    pub reservation: Option<Reservation>,
    pub reservation_refusal: Option<Record>,
    pub checkout: Option<Checkout>,
    pub creation: Option<CreationReadback>,
    pub now: Option<u64>,
    pub binding_request: Option<Record>,
    pub binding_commit: Option<CommittedBinding>,
    pub approved_specification: Option<Record>,
    pub verified_editor: Option<Record>,
    pub case_started: Option<Record>,
    pub child_outcome: Option<(Record, Record, ChildDisposition)>,
    pub successor_binding: Option<CommittedBinding>,
    pub case_blocked: Option<Record>,
    pub original_build: Option<Build>,
    /// M12-qualified v2 binding joined to the original M36 request owner record.
    pub authorized_case_binding: Option<BuildCaseBindingV2>,
    /// Ticket identity independently recovered from the reserved M35 case.
    pub reserved_ticket: Option<QualifiedRef>,
    /// Native worktree identity independently recovered from the reserved M35 case.
    pub reserved_worktree: Option<QualifiedRef>,
    pub terminal_build: Option<BuildResult>,
    pub current_candidate: Option<Candidate>,
    pub protected_freeze: Option<Record>,
    pub pull_status: Option<(Record, PullStatus)>,
    pub freeze_refusal: Option<Record>,
    pub correction: Option<(Record, Correction)>,
    pub merge_readback: Option<Merge>,
    pub merge_disposition: Option<MergeDisposition>,
    pub disputed_authority: Option<Record>,
    pub obligation: Option<Duty>,
    pub clock_due: Option<Duty>,
    pub cleanup_duty: Option<CleanupDuty>,
    pub creation_cleanup: Option<CreationCleanup>,
    /// Original authenticated E207 readbacks, including the received occurrence.
    pub creation_dispositions: Vec<CreationDispositionReceipt>,
    pub authorized_cleanup: Option<Cleanup>,
    pub cancellation: Option<Record>,
    pub authorized_build_cancellations: Option<BTreeMap<Record, Record>>,
    pub dispute_clearance: Option<Record>,
    pub resources: Option<Vec<ResourceDisposition>>,
    pub safe_removal: Option<SafeRemoval>,
    pub cleanup_evidence: Option<(Record, bool)>,
}

/// Requests Board or a resource owner can apply only after its protected compare.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Effect {
    Reserve(Reservation),
    CommitBinding(Record),
    ReportCreationResidue(CreationReadback),
    InvestigateMerge(Merge),
    DelegateCleanup(Cleanup),
    SupersedeFreeze(Record),
    DelegateBuildCancellation { original: Build, authority: Record },
}

fn edit_row(phase: Phase, rows: [&'static str; 6]) -> Result<&'static str, Refusal> {
    let index = match phase {
        Phase::Bound => 0,
        Phase::Editing => 1,
        Phase::Verifying => 2,
        Phase::Published => 3,
        Phase::Frozen => 4,
        Phase::Revising => 5,
        _ => return Err(Refusal::NoMove),
    };
    Ok(rows[index])
}

/// Admit an original E400. Board atomically checks the single protected record
/// per ticket and immutable repository and stores the authorized request.
#[implements("FR-1596-AC-1")]
pub fn request_worktree(
    board: &mut impl Admission<Binding, State, Effect, Binding>,
    input: &Input<Binding>,
) -> Result<Delivery<State, Effect>, Refusal> {
    admit(board, input, |input, verified| {
        issuer(input, "ix-board/worktree-manager", 1)?;
        same(&input.body, verified)?;
        if verified.repository.id.is_empty()
            || verified.ticket.is_empty()
            || verified.epoch.is_empty()
            || verified.generation.is_empty()
        {
            return Err(Refusal::Unknown);
        }
        Ok(Decision::new(
            "M35-T01",
            State {
                phase: Phase::Requested,
                binding: verified.clone(),
                creation: None,
                builds: BTreeMap::new(),
                terminal_builds: BTreeMap::new(),
                resume_after_build: None,
                candidate: None,
                merge: None,
                cleanup: None,
                uncertain_creation: None,
                creation_cleanup: None,
                duty: None,
                residue: BTreeSet::new(),
            },
        )
        .cite(&verified.case)
        .cite(&verified.specification))
    })
}

/// Run the M35 role route with the sole Board custody port.
pub fn handle(
    board: &mut impl Owner<Event, State, Effect, Evidence>,
    input: &Input<Event>,
) -> Result<Delivery<State, Effect>, Refusal> {
    receive(board, input, transition)
}

#[implements("FR-1596-AC-1")]
fn binding(state: &State, evidence: &Evidence) -> Result<(), Refusal> {
    same(&state.binding, need(evidence.current_binding.as_ref())?)
}

#[implements("FR-1596-AC-2")]
fn qualify_build(state: &State, build: &Build, evidence: &Evidence) -> Result<(), Refusal> {
    same(&build.worktree, &state.binding)?;
    let case_binding = need(build.case_binding.as_ref())?;
    case_binding.validate().map_err(|_| Refusal::Scope)?;
    same(
        case_binding,
        need(evidence.authorized_case_binding.as_ref())?,
    )?;
    same(case_binding.assignment.kind.as_str(), "assignment")?;
    same(
        case_binding.assignment_epoch.assignment.kind.as_str(),
        "assignment",
    )?;
    same(case_binding.role_definition.kind.as_str(), "RoleDefinition")?;
    same(
        case_binding.task_kind_definition.kind.as_str(),
        "TaskKindDefinition",
    )?;
    same(case_binding.requester.kind.as_str(), "Principal")?;
    same(case_binding.case.kind.as_str(), "case")?;
    same(
        case_binding.case.issuer.as_str(),
        state.binding.case.issuer.as_str(),
    )?;
    same(
        case_binding.case.issued_id.as_str(),
        state.binding.case.id.as_str(),
    )?;
    same(
        case_binding.case_revision.as_str(),
        state.binding.case.revision.as_str(),
    )?;
    same(case_binding.operation.kind.as_str(), "Operation")?;
    same(
        case_binding.operation.issuer.as_str(),
        build.operation.issuer.as_str(),
    )?;
    same(
        case_binding.operation.issued_id.as_str(),
        build.operation.id.as_str(),
    )?;
    let ticket = need(case_binding.ticket.as_ref())?;
    same(ticket.kind.as_str(), "ticket")?;
    same(ticket.issued_id.as_str(), state.binding.ticket.as_str())?;
    let worktree = need(case_binding.worktree.as_ref())?;
    same(worktree.kind.as_str(), "worktree")?;
    same(ticket, need(evidence.reserved_ticket.as_ref())?)?;
    same(worktree, need(evidence.reserved_worktree.as_ref())?)?;
    same(build, need(evidence.original_build.as_ref())?)
}

#[implements("FR-1596-AC-2")]
fn build_event_identity(
    input: &Input<Event>,
    build: &Build,
    authority: &str,
    event_suffix: &str,
    version: u32,
) -> Result<(), Refusal> {
    if build.owner.is_empty() || build.request.id.is_empty() {
        return Err(Refusal::Unknown);
    }
    let expected_issuer = format!("ix-build:{}/{authority}", build.owner);
    if input.occurrence.issuer != expected_issuer {
        return Err(Refusal::Authority);
    }
    if input.version != version {
        return Err(Refusal::Version);
    }
    let expected_id = format!("{}/{}", build.request.id, event_suffix);
    same(input.occurrence.id.as_str(), expected_id.as_str())
}

#[implements("FR-1596-AC-3")]
fn qualify_delivery(
    state: &State,
    given: &MergeDisposition,
    evidence: &Evidence,
) -> Result<(), Refusal> {
    same(given, need(evidence.merge_disposition.as_ref())?)?;
    same(&given.binding, &state.binding)?;
    same(&given.merged, need(state.merge.as_ref())?)?;
    same(&given.merged, need(evidence.merge_readback.as_ref())?)?;
    same(&given.merged.candidate, need(state.candidate.as_ref())?)?;
    same(given.commit.issuer.as_str(), "ix-board/M31")?;
    same(given.reported.issuer.as_str(), "ix-board/M29")?;
    same(given.intent.issuer.as_str(), "ix-board/M31")
}

#[implements("FR-1596-AC-4")]
fn qualify_cleanup(state: &State, request: &Cleanup, evidence: &Evidence) -> Result<(), Refusal> {
    same(&request.binding, &state.binding)?;
    same(request, need(evidence.authorized_cleanup.as_ref())?)?;
    if let ReleaseAuthority::BoardRelease(cause) = &request.authority
        && !matches!(cause.issuer.as_str(), "ix-board/M06" | "ix-board/M49")
    {
        return Err(Refusal::Authority);
    }
    if state.phase == Phase::DeliveryDisputed {
        same(
            need(request.independent_disposition.as_ref())?,
            need(evidence.dispute_clearance.as_ref())?,
        )?;
    }
    let mut unique = BTreeSet::new();
    if request
        .resources
        .iter()
        .any(|resource| !unique.insert(resource) || request.exclusions.contains(resource))
    {
        return Err(Refusal::Scope);
    }
    Ok(())
}

#[implements("FR-1596-AC-5")]
fn creation_expired(
    state: &State,
    attempt: &CreationReadback,
    evidence: &Evidence,
    expired: bool,
) -> Result<Decision<State, Effect>, Refusal> {
    same(attempt, need(evidence.creation.as_ref())?)?;
    same(&attempt.attempt, need(state.creation.as_ref())?)?;
    if expired && (attempt.expiry == 0 || *need(evidence.now.as_ref())? < attempt.expiry) {
        return Err(Refusal::Stale);
    }
    let mut next = state.clone();
    match &attempt.disposition {
        CreationDisposition::Absent => {
            next.phase = Phase::Released;
            let row = if expired {
                "m35_t05_reserved_2_1"
            } else {
                "m35_t05_reserved_1_1"
            };
            Ok(Decision::new(row, next).cite(&attempt.evidence))
        }
        CreationDisposition::Possible(owners) => {
            next.phase = Phase::Releasing;
            next.residue = owners.keys().cloned().collect();
            next.uncertain_creation = Some(attempt.clone());
            let row = if expired {
                "m35_t35_reserved_2_1"
            } else {
                "m35_t35_reserved_1_1"
            };
            Ok(Decision::new(row, next)
                .cite(&attempt.evidence)
                .effect(Effect::ReportCreationResidue(attempt.clone())))
        }
    }
}

#[implements("FR-1596-AC-4")]
fn creation_cleanup<'a>(
    state: &State,
    duty: &Duty,
    evidence: &'a Evidence,
) -> Result<&'a CreationCleanup, Refusal> {
    let original = need(state.uncertain_creation.as_ref())?;
    let scope = need(evidence.creation_cleanup.as_ref())?;
    same(&scope.duty, duty)?;
    same(&scope.duty.operation, &original.attempt)?;
    same(&scope.original_readback, &original.evidence)?;
    same(&scope.duty.binding, &state.binding)?;
    let listed: BTreeSet<_> = scope.resources.iter().cloned().collect();
    same(&listed, &state.residue)?;
    if scope.resources.len() != listed.len()
        || scope
            .exclusions
            .iter()
            .any(|excluded| listed.contains(excluded))
    {
        return Err(Refusal::Scope);
    }
    Ok(scope)
}

#[implements("FR-1596-AC-4")]
fn creation_dispositions<'a>(
    original: &CreationReadback,
    scope: &CreationCleanup,
    input: &Input<Event>,
    received: &[ResourceDisposition],
    complete: &[ResourceDisposition],
    evidence: &'a Evidence,
) -> Result<Vec<&'a Record>, Refusal> {
    let CreationDisposition::Possible(owners) = &original.disposition else {
        return Err(Refusal::Scope);
    };
    let ordered: BTreeMap<_, _> = complete
        .iter()
        .enumerate()
        .map(|(position, item)| (item.resource(), (position, item)))
        .collect();
    let mut accounted = BTreeSet::new();
    let mut occurrences = BTreeSet::new();
    let mut receipts = Vec::new();
    let mut received_original = false;
    for readback in &evidence.creation_dispositions {
        same(scope, &readback.scope)?;
        let receipt = &readback.receipt;
        if readback.version != 1 {
            return Err(Refusal::Version);
        }
        if !occurrences.insert((&receipt.issuer, &receipt.id)) || readback.dispositions.is_empty() {
            return Err(Refusal::Scope);
        }
        if receipt.issuer == input.occurrence.issuer && receipt.id == input.occurrence.id {
            if input.version != readback.version {
                return Err(Refusal::Version);
            }
            same(received, readback.dispositions.as_slice())?;
            received_original = true;
        }
        let mut prior_position = None;
        for item in &readback.dispositions {
            let resource = item.resource();
            let owner = owners.get(resource).ok_or(Refusal::Scope)?;
            if owner != &receipt.issuer || owner.is_empty() {
                return Err(Refusal::Authority);
            }
            if let ResourceDisposition::Removed { receipt, .. } = item
                && &receipt.issuer != owner
            {
                return Err(Refusal::Authority);
            }
            let (position, expected) = ordered.get(resource).ok_or(Refusal::Scope)?;
            same(item, *expected)?;
            if prior_position.is_some_and(|prior| prior >= *position) || !accounted.insert(resource)
            {
                return Err(Refusal::Scope);
            }
            prior_position = Some(*position);
        }
        receipts.push(receipt);
    }
    if !received_original {
        return Err(Refusal::Unknown);
    }
    if accounted.len() != scope.resources.len() {
        return Err(Refusal::Scope);
    }
    Ok(receipts)
}

fn transition(
    case: &Case<State>,
    input: &Input<Event>,
    evidence: &Evidence,
) -> Result<Decision<State, Effect>, Refusal> {
    let state = &case.state;
    binding(state, evidence)?;
    let mut next = state.clone();
    let (row, phase) = match (state.phase, &input.body) {
        (Phase::Requested, Event::Reserve(operation)) => {
            issuer(input, "ix-board/worktree", 1)?;
            let reservation = need(evidence.reservation.as_ref())?;
            same(&reservation.binding, &state.binding)?;
            same(&reservation.operation, operation)?;
            if reservation.clock_bound == 0 {
                return Err(Refusal::Unknown);
            }
            next.phase = Phase::Reserved;
            next.creation = Some(operation.clone());
            return Ok(Decision::new("m35_t02_requested_1_1", next)
                .cite(operation)
                .effect(Effect::Reserve(reservation.clone())));
        }
        (Phase::Requested, Event::ReservationRefused(receipt)) => {
            issuer(input, "ix-board/worktree", 1)?;
            same(receipt, need(evidence.reservation_refusal.as_ref())?)?;
            same(state.creation.as_ref(), None)?;
            next.phase = Phase::Released;
            return Ok(Decision::new("m35_t03_requested_1_1", next)
                .cite(receipt)
                .refuse(Refusal::Scope));
        }
        (Phase::Reserved, Event::Created(checkout)) => {
            issuer(input, "ix-board/worktree", 1)?;
            same(checkout, need(evidence.checkout.as_ref())?)?;
            same(&checkout.binding, &state.binding)?;
            same(&checkout.original_attempt, need(state.creation.as_ref())?)?;
            next.phase = Phase::Created;
            return Ok(Decision::new("m35_t04_reserved_1_1", next).cite(&checkout.readback));
        }
        (Phase::Reserved, Event::CreationExpired(attempt)) => {
            issuer(input, "ix-board/worktree", 1)?;
            return creation_expired(state, attempt, evidence, true);
        }
        (Phase::Reserved, Event::CreationFailed(attempt)) => {
            issuer(input, "ix-board/worktree", 1)?;
            return creation_expired(state, attempt, evidence, false);
        }
        (Phase::Created, Event::CommitBinding(binding_request)) => {
            issuer(input, "ix-board/worktree", 1)?;
            same(binding_request, need(evidence.binding_request.as_ref())?)?;
            same(
                &state.binding.editor,
                need(evidence.verified_editor.as_ref())?,
            )?;
            return Ok(Decision::new("m35_t41_created_1_1", next)
                .cite(binding_request)
                .effect(Effect::CommitBinding(binding_request.clone()))
                .emit("E184"));
        }
        (Phase::Created, Event::Bound(committed)) => {
            issuer(input, "ix-board/worktree", 1)?;
            same(committed, need(evidence.binding_commit.as_ref())?)?;
            same(&committed.binding, &state.binding)?;
            same(&committed.reservation, need(state.creation.as_ref())?)?;
            same(
                &state.binding.editor,
                need(evidence.verified_editor.as_ref())?,
            )?;
            same(
                &state.binding.specification,
                need(evidence.approved_specification.as_ref())?,
            )?;
            next.phase = Phase::Bound;
            return Ok(Decision::new("m35_t06_created_1_1", next).cite(&committed.receipt));
        }
        (Phase::Bound, Event::Edit(start)) => {
            issuer(input, "ix-board/M06", 1)?;
            same(start, need(evidence.case_started.as_ref())?)?;
            ("m35_t07_bound_1_1", Phase::Editing)
        }
        (
            phase @ (Phase::Editing | Phase::Published | Phase::Revising | Phase::Verifying),
            Event::Queue(build),
        ) => {
            build_event_identity(input, build, "queue-controller", "E163", 2)?;
            qualify_build(state, build, evidence)?;
            same(build.execution.as_ref(), None)?;
            if next
                .builds
                .insert(build.request.clone(), build.clone())
                .is_some()
            {
                return Err(Refusal::Conflict);
            }
            if phase != Phase::Verifying {
                next.resume_after_build = Some(phase);
            }
            let row = match phase {
                Phase::Editing => "m35_t08_editing_1_1",
                Phase::Published => "m35_t08_published_1_1",
                Phase::Revising => "m35_t08_revising_1_1",
                _ => "m35_t09_verifying_1_1",
            };
            (row, Phase::Verifying)
        }
        (Phase::Verifying, Event::BuildAdmitted(build)) => {
            issuer(input, "ix-build/scheduler", 1)?;
            qualify_build(state, build, evidence)?;
            need(build.execution.as_ref())?;
            let mut original = build.clone();
            original.execution = None;
            same(&original, need(state.builds.get(&build.request))?)?;
            next.builds.insert(build.request.clone(), build.clone());
            ("m35_t09_verifying_2_1", Phase::Verifying)
        }
        (Phase::Verifying, Event::BuildEnded(terminal)) => {
            build_event_identity(input, &terminal.build, "result-authority", "result/E165", 1)?;
            same(terminal, need(evidence.terminal_build.as_ref())?)?;
            same(&terminal.receipt.issuer, &input.occurrence.issuer)?;
            same(&terminal.receipt.id, &input.occurrence.id)?;
            let build = &terminal.build;
            qualify_build(state, build, evidence)?;
            same(build, need(state.builds.get(&build.request))?)?;
            if let BuildOutcome::Exited(_) = terminal.outcome
                && build.execution.is_none()
            {
                return Err(Refusal::Scope);
            }
            next.builds.remove(&build.request);
            next.terminal_builds
                .insert(build.request.clone(), terminal.clone());
            let (row, phase) = if next.builds.is_empty() {
                let phase = next.resume_after_build.take().ok_or(Refusal::Unknown)?;
                let row = match phase {
                    Phase::Editing => "m35_t10editing_verifying_1_1",
                    Phase::Published => "m35_t10published_verifying_1_1",
                    Phase::Revising => "m35_t10revising_verifying_1_1",
                    _ => return Err(Refusal::Scope),
                };
                (row, phase)
            } else {
                ("m35_t11_verifying_1_1", Phase::Verifying)
            };
            next.phase = phase;
            return Ok(Decision::new(row, next)
                .cite(&build.request)
                .cite(&terminal.receipt));
        }
        (phase @ (Phase::Editing | Phase::Verifying), Event::Publish(candidate)) => {
            issuer(input, "ix-board/github", 1)?;
            same(candidate, need(evidence.current_candidate.as_ref())?)?;
            same(&candidate.repository, &state.binding.repository)?;
            same(&candidate.tenant, &state.binding.tenant)?;
            same(&candidate.branch, &state.binding.branch)?;
            next.candidate = Some(candidate.clone());
            if phase == Phase::Editing {
                ("m35_t12editing_editing_1_1", Phase::Published)
            } else {
                ("m35_t12verifying_verifying_1_1", Phase::Verifying)
            }
        }
        (phase, Event::ObserveRef(candidate)) => {
            issuer(input, "ix-board/github", 1)?;
            same(candidate, need(evidence.current_candidate.as_ref())?)?;
            same(&candidate.repository, &state.binding.repository)?;
            same(&candidate.tenant, &state.binding.tenant)?;
            same(&candidate.branch, &state.binding.branch)?;
            next.candidate = Some(candidate.clone());
            match phase {
                Phase::Editing => ("m35_t12editing_editing_2_1", Phase::Published),
                Phase::Verifying => ("m35_t12verifying_verifying_2_1", Phase::Verifying),
                Phase::Published => ("m35_t13_published_1_1", Phase::Published),
                Phase::Revising => ("m35_t19_revising_1_1", Phase::Revising),
                _ => return Err(Refusal::NoMove),
            }
        }
        (
            Phase::Published,
            Event::PullStatus {
                candidate,
                readback,
                kind,
            },
        ) => {
            issuer(input, "ix-board/github", 1)?;
            same(candidate, need(state.candidate.as_ref())?)?;
            let proof = need(evidence.pull_status.as_ref())?;
            same((readback, kind), (&proof.0, &proof.1))?;
            let row = if *kind == PullStatus::Draft {
                "m35_t14_published_1_1"
            } else {
                "m35_t14_published_2_1"
            };
            return Ok(Decision::new(row, next).cite(readback));
        }
        (Phase::Published, Event::Freeze(candidate))
        | (Phase::Revising, Event::Refreeze(candidate)) => {
            issuer(input, "ix-board/M06", 1)?;
            if state.phase == Phase::Published
                && let Some(refusal) = &evidence.freeze_refusal
            {
                same(&refusal.id, &input.occurrence.id)?;
                return Ok(Decision::new("m35_t16_published_1_1", next)
                    .cite(refusal)
                    .refuse(Refusal::Scope));
            }
            same(candidate, need(evidence.current_candidate.as_ref())?)?;
            same(candidate, need(state.candidate.as_ref())?)?;
            same(
                &state.binding.specification,
                need(evidence.approved_specification.as_ref())?,
            )?;
            if !state.builds.is_empty() {
                return Err(Refusal::Unknown);
            }
            next.phase = Phase::Frozen;
            let row = if state.phase == Phase::Published {
                "m35_t15_published_1_1"
            } else {
                "m35_t20_revising_1_1"
            };
            return Ok(Decision::new(row, next).cite(need(evidence.protected_freeze.as_ref())?));
        }
        (Phase::Frozen, Event::Supersede(candidate)) => {
            issuer(input, "ix-board/github", 1)?;
            same(candidate, need(evidence.current_candidate.as_ref())?)?;
            let prior = need(state.candidate.as_ref())?;
            same(
                (&candidate.tenant, &candidate.repository, &candidate.pull),
                (&prior.tenant, &prior.repository, &prior.pull),
            )?;
            if prior.head == candidate.head {
                return Err(Refusal::NoMove);
            }
            next.candidate = Some(candidate.clone());
            next.phase = Phase::Revising;
            let prior = need(evidence.protected_freeze.as_ref())?;
            return Ok(Decision::new("m35_t18_frozen_1_1", next)
                .cite(prior)
                .effect(Effect::SupersedeFreeze(prior.clone())));
        }
        (Phase::Frozen, Event::Correction { receipt, kind }) => {
            let source = if *kind == Correction::Design {
                "quoin/M02"
            } else {
                "ix-board/M45"
            };
            issuer(input, source, 1)?;
            let protection = need(evidence.correction.as_ref())?;
            same((receipt, kind), (&protection.0, &protection.1))?;
            let row = if *kind == Correction::Review {
                "m35_t17_frozen_1_1"
            } else {
                "m35_t17_frozen_2_1"
            };
            next.phase = Phase::Revising;
            return Ok(Decision::new(row, next).cite(receipt));
        }
        (phase, Event::NewEditor(committed)) => {
            issuer(input, "ix-board/worktree", 1)?;
            same(committed, need(evidence.successor_binding.as_ref())?)?;
            same(&committed.reservation, need(state.creation.as_ref())?)?;
            same(
                &committed.binding.editor,
                need(evidence.verified_editor.as_ref())?,
            )?;
            let mut next_binding = state.binding.clone();
            if committed.binding.generation == next_binding.generation {
                return Err(Refusal::Stale);
            }
            next_binding
                .generation
                .clone_from(&committed.binding.generation);
            next_binding.editor.clone_from(&committed.binding.editor);
            same(&next_binding, &committed.binding)?;
            let row = edit_row(
                phase,
                [
                    "m35_t29_bound_1_1",
                    "m35_t29_editing_1_1",
                    "m35_t29_verifying_1_1",
                    "m35_t29_published_1_1",
                    "m35_t29_frozen_1_1",
                    "m35_t29_revising_1_1",
                ],
            )?;
            next.binding = next_binding;
            return Ok(Decision::new(row, next).cite(&committed.receipt));
        }
        (
            phase,
            Event::ChildEnded {
                child,
                receipt,
                disposition,
            },
        ) => {
            issuer(input, "ix-runtime/M28", 1)?;
            same(child, &state.binding.editor)?;
            let exact = need(evidence.child_outcome.as_ref())?;
            same(
                (child, receipt, disposition),
                (&exact.0, &exact.1, &exact.2),
            )?;
            let rows = match disposition {
                ChildDisposition::Unresolved => [
                    "m35_t30_bound_1_1",
                    "m35_t30_editing_1_1",
                    "m35_t30_verifying_1_1",
                    "m35_t30_published_1_1",
                    "m35_t30_frozen_1_1",
                    "m35_t30_revising_1_1",
                ],
                ChildDisposition::Closed => [
                    "m35_t30_bound_2_1",
                    "m35_t30_editing_2_1",
                    "m35_t30_verifying_2_1",
                    "m35_t30_published_2_1",
                    "m35_t30_frozen_2_1",
                    "m35_t30_revising_2_1",
                ],
            };
            return Ok(Decision::new(edit_row(phase, rows)?, next).cite(receipt));
        }
        (phase, Event::GoverningSpec(specification)) => {
            issuer(input, "quoin/M02", 1)?;
            same(
                specification,
                need(evidence.approved_specification.as_ref())?,
            )?;
            if specification == &state.binding.specification {
                return Err(Refusal::NoMove);
            }
            let row = edit_row(
                phase,
                [
                    "m35_t31_bound_1_1",
                    "m35_t31_editing_1_1",
                    "m35_t31_verifying_1_1",
                    "m35_t31_published_1_1",
                    "m35_t31_frozen_1_1",
                    "m35_t31_revising_1_1",
                ],
            )?;
            next.binding.specification.clone_from(specification);
            return Ok(Decision::new(row, next).cite(specification));
        }
        (phase, Event::CaseBlocked(block)) => {
            issuer(input, "ix-board/M06", 1)?;
            same(block, need(evidence.case_blocked.as_ref())?)?;
            let row = edit_row(
                phase,
                [
                    "m35_t31_bound_2_1",
                    "m35_t31_editing_2_1",
                    "m35_t31_verifying_2_1",
                    "m35_t31_published_2_1",
                    "m35_t31_frozen_2_1",
                    "m35_t31_revising_2_1",
                ],
            )?;
            return Ok(Decision::new(row, next).cite(block));
        }
        (
            phase @ (Phase::Published
            | Phase::Frozen
            | Phase::Revising
            | Phase::MergeObserved
            | Phase::DeliveryDisputed),
            Event::ActualMerge(merged),
        ) => {
            issuer(input, "ix-board/github", 1)?;
            same(merged, need(evidence.merge_readback.as_ref())?)?;
            let candidate = need(state.candidate.as_ref())?;
            let original = &merged.candidate;
            let same_pull = (&original.tenant, &original.repository, &original.pull)
                == (&candidate.tenant, &candidate.repository, &candidate.pull);
            if !same_pull {
                let row = match phase {
                    Phase::Published => "m35_t36_published_1_1",
                    Phase::Frozen => "m35_t36_frozen_1_1",
                    Phase::Revising => "m35_t36_revising_1_1",
                    Phase::MergeObserved => "m35_t36_mergeobserved_1_1",
                    _ => "m35_t36_deliverydisputed_1_1",
                };
                return Ok(Decision::new(row, next).cite(&merged.receipt));
            }
            if matches!(phase, Phase::MergeObserved | Phase::DeliveryDisputed) {
                return Err(Refusal::NoMove);
            }
            next.merge = Some(merged.clone());
            if phase == Phase::Frozen && original == candidate {
                next.phase = Phase::MergeObserved;
                return Ok(Decision::new("m35_t39_frozen_1_1", next).cite(&merged.receipt));
            }
            let row = match phase {
                Phase::Published => "m35_t22_published_1_1",
                Phase::Frozen => "m35_t22_frozen_1_1",
                _ => "m35_t22_revising_1_1",
            };
            next.phase = Phase::DeliveryDisputed;
            return Ok(Decision::new(row, next)
                .cite(&merged.receipt)
                .effect(Effect::InvestigateMerge(merged.clone())));
        }
        (Phase::MergeObserved, Event::ProtectedMerge(disposition)) => {
            issuer(input, "ix-board/delivery", 1)?;
            qualify_delivery(state, disposition, evidence)?;
            next.phase = Phase::Delivered;
            return Ok(Decision::new("m35_t21_mergeobserved_1_1", next)
                .cite(&disposition.merged.receipt)
                .cite(&disposition.commit)
                .cite(&disposition.reported)
                .cite(&disposition.intent));
        }
        (Phase::MergeObserved, Event::AuthorityDisputed(receipt)) => {
            issuer(input, "ix-board/delivery", 1)?;
            same(receipt, need(evidence.disputed_authority.as_ref())?)?;
            let original = need(state.merge.as_ref())?;
            same(original, need(evidence.merge_readback.as_ref())?)?;
            next.phase = Phase::DeliveryDisputed;
            return Ok(Decision::new("m35_t22_mergeobserved_1_1", next)
                .cite(receipt)
                .cite(&original.receipt)
                .effect(Effect::InvestigateMerge(original.clone())));
        }
        (
            phase @ (Phase::MergeObserved | Phase::Releasing | Phase::DeliveryDisputed),
            Event::Obligation(duty),
        ) => {
            issuer(input, "ix-board/M14", 1)?;
            same(duty, need(evidence.obligation.as_ref())?)?;
            same(&duty.binding, &state.binding)?;
            if phase == Phase::Releasing && state.uncertain_creation.is_some() {
                let scope = creation_cleanup(state, duty, evidence)?;
                if let Some(saved) = &state.creation_cleanup {
                    same(saved, scope)?;
                }
                next.creation_cleanup = Some(scope.clone());
            }
            next.duty = Some(duty.clone());
            let row = match phase {
                Phase::MergeObserved => "m35_t40_mergeobserved_1_1",
                Phase::Releasing => "m35_t40_releasing_1_1",
                _ => "m35_t40_deliverydisputed_1_1",
            };
            return Ok(Decision::new(row, next).cite(&duty.obligation));
        }
        (phase @ (Phase::MergeObserved | Phase::Releasing), Event::DutyDue(duty)) => {
            issuer(input, "ix-board/M14", 1)?;
            same(duty, need(state.duty.as_ref())?)?;
            same(duty, need(evidence.clock_due.as_ref())?)?;
            if phase == Phase::MergeObserved {
                next.phase = Phase::DeliveryDisputed;
                return Ok(Decision::new("m35_t22_mergeobserved_2_1", next)
                    .cite(&duty.deadline)
                    .effect(Effect::InvestigateMerge(
                        need(state.merge.as_ref())?.clone(),
                    )));
            }
            return Ok(Decision::new("m35_t28_releasing_1_1", next).cite(&duty.deadline));
        }
        (phase, Event::RequestCleanup(request)) => {
            let authority = match &request.authority {
                ReleaseAuthority::CaseRole(authority) => &authority.issuer,
                ReleaseAuthority::BoardRelease(_) => "ix-board/release",
            };
            issuer(input, authority, 1)?;
            same(&request.binding, &state.binding)?;
            same(request, need(evidence.authorized_cleanup.as_ref())?)?;
            if phase == Phase::MergeObserved
                || (phase == Phase::DeliveryDisputed
                    && (request.independent_disposition.is_none()
                        || evidence.dispute_clearance.is_none()))
            {
                let row = if phase == Phase::MergeObserved {
                    "m35_t38_mergeobserved_1_1"
                } else {
                    "m35_t38_deliverydisputed_1_1"
                };
                return Ok(Decision::new(row, next)
                    .cite(&request.occurrence)
                    .refuse(Refusal::Unknown));
            }
            qualify_cleanup(state, request, evidence)?;
            let row = match phase {
                Phase::Delivered => "m35_t23_delivered_1_1",
                Phase::DeliveryDisputed => "m35_t37_deliverydisputed_1_1",
                Phase::Reserved => "m35_t24_reserved_1_1",
                Phase::Created => "m35_t24_created_1_1",
                Phase::Bound => "m35_t24_bound_1_1",
                Phase::Editing => "m35_t24_editing_1_1",
                Phase::Verifying => "m35_t24_verifying_1_1",
                Phase::Published => "m35_t24_published_1_1",
                Phase::Frozen => "m35_t24_frozen_1_1",
                Phase::Revising => "m35_t24_revising_1_1",
                _ => return Err(Refusal::NoMove),
            };
            if row.starts_with("m35_t24_") {
                let causality = need(evidence.cancellation.as_ref())?;
                next.phase = Phase::Releasing;
                next.cleanup = Some(request.clone());
                let mut decision = Decision::new(row, next)
                    .cite(causality)
                    .cite(&request.occurrence);
                let cancellations = need(evidence.authorized_build_cancellations.as_ref())?;
                for (request, authority) in cancellations {
                    same(authority.issuer.as_str(), "ix-build/M36")?;
                    let original = need(state.builds.get(request))?;
                    decision.effects.push(Effect::DelegateBuildCancellation {
                        original: original.clone(),
                        authority: authority.clone(),
                    });
                }
                return Ok(decision);
            }
            next.phase = Phase::Releasing;
            next.cleanup = Some(request.clone());
            return Ok(Decision::new(row, next)
                .cite(&request.occurrence)
                .effect(Effect::DelegateCleanup(request.clone())));
        }
        (Phase::Releasing, Event::ConfirmCleanup(received)) => {
            let original = state.uncertain_creation.as_ref();
            let (operation, expected) = if original.is_some() {
                let saved = need(state.creation_cleanup.as_ref())?;
                (&saved.duty.operation, &saved.resources)
            } else {
                issuer(input, "ix-board/worktree", 1)?;
                let request = need(state.cleanup.as_ref())?;
                (&request.occurrence, &request.resources)
            };
            match need(evidence.cleanup_duty.as_ref())? {
                CleanupDuty::Required(duty) => {
                    same(duty.as_ref(), need(state.duty.as_ref())?)?;
                    same(&duty.operation, operation)?;
                    same(&duty.binding, &state.binding)?;
                }
                CleanupDuty::NoDuty(receipt) => {
                    if original.is_some() {
                        return Err(Refusal::Scope);
                    }
                    same(state.duty.as_ref(), None)?;
                    same(receipt.issuer.as_str(), "ix-board/M14")?;
                }
            }
            let complete = need(evidence.resources.as_ref())?;
            if original.is_none() {
                same(received, complete)?;
            }
            let resources = complete;
            if resources.is_empty()
                || !resources
                    .iter()
                    .map(ResourceDisposition::resource)
                    .eq(expected)
            {
                return Err(Refusal::Scope);
            }
            if resources
                .iter()
                .any(|item| matches!(item, ResourceDisposition::Removed { .. }))
            {
                let safe = need(evidence.safe_removal.as_ref())?;
                same(&safe.binding, &state.binding)?;
            }
            let (row, phase) = if resources
                .iter()
                .any(|item| matches!(item, ResourceDisposition::Preserved { .. }))
            {
                ("m35_t26_releasing_1_1", Phase::Preserved)
            } else {
                ("m35_t25_releasing_1_1", Phase::Released)
            };
            next.phase = phase;
            let mut decision = Decision::new(row, next).cite(operation);
            if let Some(duty) = &state.duty {
                decision = decision.cite(&duty.obligation);
            }
            if let Some(original) = original {
                let scope = need(state.creation_cleanup.as_ref())?;
                decision = decision.cite(&scope.duty.deadline);
                for receipt in
                    creation_dispositions(original, scope, input, received, resources, evidence)?
                {
                    decision = decision.cite(receipt);
                }
            }
            for resource in resources {
                let receipt = match resource {
                    ResourceDisposition::Removed { receipt, .. } => receipt,
                    ResourceDisposition::Preserved { custody, .. } => custody,
                };
                decision = decision.cite(receipt);
            }
            return Ok(decision);
        }
        (Phase::Releasing, Event::CleanupEvidence { receipt, expired }) => {
            issuer(input, &receipt.issuer, 1)?;
            let proof = need(evidence.cleanup_evidence.as_ref())?;
            same((receipt, expired), (&proof.0, &proof.1))?;
            let row = if *expired {
                "m35_t27_releasing_2_1"
            } else {
                "m35_t27_releasing_1_1"
            };
            return Ok(Decision::new(row, next)
                .cite(receipt)
                .refuse(Refusal::Unknown));
        }
        _ => return Err(Refusal::NoMove),
    };
    next.phase = phase;
    Ok(Decision::new(row, next))
}
