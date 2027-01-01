//! M35 candidate custody. Board owns the revision compare and record.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use crate::{Case, Decision, Delivery, Input, Owner, Record, Refusal, issuer, need, receive, same};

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
    Possible(BTreeSet<Record>),
}

/// Original build binding. Admission adds an attempt without replacing the request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Build {
    pub request: Record,
    pub owner: String,
    pub operation: Record,
    pub worktree: Binding,
    pub source: String,
    pub execution: Option<(Record, Record)>,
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
    Dispute(Record),
}

/// Ordered scope of a cleanup request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cleanup {
    pub occurrence: Record,
    pub binding: Binding,
    pub authority: ReleaseAuthority,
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
    pub resume_after_build: Option<Phase>,
    pub candidate: Option<Candidate>,
    pub merge: Option<Merge>,
    pub cleanup: Option<Cleanup>,
    pub duty: Option<Duty>,
    pub residue: BTreeSet<Record>,
}

/// Inputs read through the authorized owner ports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    Reserve(Record),
    Created(Checkout),
    CreationExpired(CreationReadback),
    CommitBinding(Record),
    Bound(Record),
    Edit(Record),
    Queue(Build),
    BuildAdmitted(Build),
    BuildEnded(Build),
    Publish(Candidate),
    Freeze(Candidate),
    Supersede(Candidate),
    Refreeze(Candidate),
    ActualMerge(Merge),
    ProtectedMerge(MergeDisposition),
    Obligation(Duty),
    DutyDue(Duty),
    RequestCleanup(Cleanup),
    ConfirmCleanup(Vec<ResourceDisposition>),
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
    pub checkout: Option<Checkout>,
    pub creation: Option<CreationReadback>,
    pub now: Option<u64>,
    pub binding_commit: Option<Record>,
    pub approved_specification: Option<Record>,
    pub verified_editor: Option<Record>,
    pub case_started: Option<Record>,
    pub original_build: Option<Build>,
    pub current_candidate: Option<Candidate>,
    pub protected_freeze: Option<Record>,
    pub merge_readback: Option<Merge>,
    pub merge_disposition: Option<MergeDisposition>,
    pub obligation: Option<Duty>,
    pub clock_due: Option<Duty>,
    pub authorized_cleanup: Option<Cleanup>,
    pub resources: Option<Vec<ResourceDisposition>>,
}

/// Requests Board or a resource owner can apply only after its protected compare.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Effect {
    Reserve(Reservation),
    CommitBinding(Record),
    ReportCreationResidue(CreationReadback),
    InvestigateMerge(Merge),
    DelegateCleanup(Cleanup),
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
    same(build, need(evidence.original_build.as_ref())?)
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
    if state.phase == Phase::DeliveryDisputed
        && !matches!(request.authority, ReleaseAuthority::Dispute(_))
    {
        return Err(Refusal::Authority);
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
) -> Result<Decision<State, Effect>, Refusal> {
    same(attempt, need(evidence.creation.as_ref())?)?;
    same(&attempt.attempt, need(state.creation.as_ref())?)?;
    if attempt.expiry == 0 || *need(evidence.now.as_ref())? < attempt.expiry {
        return Err(Refusal::Stale);
    }
    let mut next = state.clone();
    match &attempt.disposition {
        CreationDisposition::Absent => {
            next.phase = Phase::Released;
            Ok(Decision::new("m35_t05_reserved_2_1", next).cite(&attempt.evidence))
        }
        CreationDisposition::Possible(resources) => {
            next.phase = Phase::Releasing;
            next.residue.clone_from(resources);
            Ok(Decision::new("m35_t35_reserved_2_1", next)
                .cite(&attempt.evidence)
                .effect(Effect::ReportCreationResidue(attempt.clone())))
        }
    }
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
            return creation_expired(state, attempt, evidence);
        }
        (Phase::Created, Event::CommitBinding(binding_request)) => {
            issuer(input, "ix-board/worktree", 1)?;
            same(binding_request, need(evidence.binding_commit.as_ref())?)?;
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
            same(
                &state.binding.editor,
                need(evidence.verified_editor.as_ref())?,
            )?;
            same(
                &state.binding.specification,
                need(evidence.approved_specification.as_ref())?,
            )?;
            next.phase = Phase::Bound;
            return Ok(Decision::new("m35_t06_created_1_1", next).cite(committed));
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
            issuer(input, "ix-build/M36", 2)?;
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
        (Phase::Verifying, Event::BuildEnded(build)) => {
            issuer(input, "ix-build/result", 1)?;
            qualify_build(state, build, evidence)?;
            same(build, need(state.builds.get(&build.request))?)?;
            next.builds.remove(&build.request);
            if next.builds.is_empty() {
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
            }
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
        (Phase::Published, Event::Freeze(candidate))
        | (Phase::Revising, Event::Refreeze(candidate)) => {
            issuer(input, "ix-board/M06", 1)?;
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
            ("m35_t18_frozen_1_1", Phase::Revising)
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
        (
            phase @ (Phase::MergeObserved | Phase::Releasing | Phase::DeliveryDisputed),
            Event::Obligation(duty),
        ) => {
            issuer(input, "ix-board/M14", 1)?;
            same(duty, need(evidence.obligation.as_ref())?)?;
            same(&duty.binding, &state.binding)?;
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
        (phase @ (Phase::Delivered | Phase::DeliveryDisputed), Event::RequestCleanup(request)) => {
            let authority = match &request.authority {
                ReleaseAuthority::CaseRole(authority) | ReleaseAuthority::Dispute(authority) => {
                    &authority.issuer
                }
                ReleaseAuthority::BoardRelease(_) => "ix-board/release",
            };
            issuer(input, authority, 1)?;
            qualify_cleanup(state, request, evidence)?;
            let row = if phase == Phase::Delivered {
                "m35_t23_delivered_1_1"
            } else {
                "m35_t37_deliverydisputed_1_1"
            };
            next.phase = Phase::Releasing;
            next.cleanup = Some(request.clone());
            return Ok(Decision::new(row, next)
                .cite(&request.occurrence)
                .effect(Effect::DelegateCleanup(request.clone())));
        }
        (Phase::Releasing, Event::ConfirmCleanup(resources)) => {
            issuer(input, "ix-board/worktree", 1)?;
            let request = need(state.cleanup.as_ref())?;
            same(resources, need(evidence.resources.as_ref())?)?;
            if resources.is_empty()
                || !resources
                    .iter()
                    .map(ResourceDisposition::resource)
                    .eq(&request.resources)
            {
                return Err(Refusal::Scope);
            }
            if resources
                .iter()
                .any(|item| matches!(item, ResourceDisposition::Preserved { .. }))
            {
                ("m35_t26_releasing_1_1", Phase::Preserved)
            } else {
                ("m35_t25_releasing_1_1", Phase::Released)
            }
        }
        _ => return Err(Refusal::NoMove),
    };
    next.phase = phase;
    Ok(Decision::new(row, next))
}
