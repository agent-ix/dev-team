//! M25 role lane launch and original-resource custody.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use ix_trace_rs::implements;

use crate::{
    Admission, Case, Decision, Delivery, Input, Owner, Record, Refusal, admit, issuer, need,
    receive, same,
};

/// Declared launcher profile and the exact role-private installation.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct Home {
    pub location: String,
    pub sessions: String,
    pub board: String,
    pub relay: String,
    pub hooks: BTreeSet<String>,
    pub generator: Record,
}

/// Exact program, role and protected assignment scope.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct Scope {
    pub program: Record,
    pub role: Record,
    pub profile: Record,
    pub lane: String,
    pub assignment: Assignment,
}

/// Positive assignment or owner-verified joint absence.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub enum Assignment {
    Assigned {
        order: Record,
        epoch: String,
        task_kind: Record,
        case: Record,
    },
    Idle {
        absence: Record,
        infrastructure: Record,
    },
}

/// The provider route selected by the protected claim.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Placement {
    Local,
    Hosted,
}

/// Exact provider binding. An existing attachment keeps the same binding.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct Native {
    pub thread: String,
    pub pane: String,
    pub process: String,
    pub generation: String,
    pub provider_generation: String,
}

/// The designated adapter's M26-delegated M33 claim.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct Claim {
    pub record: Record,
    pub launch: String,
    pub preparation: Record,
    pub reservation: Option<Record>,
    pub grant: Record,
    pub operation: Record,
    pub fence: Record,
    pub native: Native,
    pub placement: Placement,
    pub expires: u64,
}

/// Phase-scoped deadline from the original launcher or Runtime authority.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct Deadline {
    pub record: Record,
    pub launch: String,
    pub phase: Phase,
    pub expires: u64,
}

/// The original K25-2 clock for one native verification attempt.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct VerificationClock {
    pub deadline: Deadline,
    pub attempt: Record,
    pub native: Native,
    pub armed_at: u64,
}

/// Verification clock settlement committed with the launch state.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub enum Verification {
    Armed(VerificationClock),
    Cancelled {
        clock: VerificationClock,
        by: Record,
    },
}

/// The watcher and native probe readback joins E113 to its original attempt.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct VerifiedRegistration {
    pub receipt: Record,
    pub deadline: Record,
    pub attempt: Record,
    pub observed_at: u64,
}

/// Exact resource and its competent owner.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Residue {
    pub resource: Record,
    pub owner: String,
}

/// Attachment resource provenance read from the original launch record.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct AttachmentResources {
    pub launch: String,
    pub native: Native,
    pub existing: BTreeSet<Residue>,
    pub created: BTreeMap<Residue, Record>,
}

/// M25 lifecycle phases.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Declared,
    Prepared,
    Validating,
    Starting,
    Detected,
    Bound,
    Verified,
    Active,
    Failed,
    Cleaning,
    Cleaned,
}

/// Native launch or read-only attachment selected before admission.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Route {
    Start,
    Attach,
}

/// M25-T01 exact launch declaration and its owner policy inputs.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct Declaration {
    pub scope: Scope,
    pub home: Home,
    pub route: Route,
    pub preparation_bound: u64,
}

/// Protected launch state, including the original launch plan.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub struct State {
    pub phase: Phase,
    pub route: Route,
    pub scope: Scope,
    pub home: Home,
    pub native: Option<Native>,
    pub claim: Option<Record>,
    pub verification: Option<Verification>,
    pub residue: BTreeSet<Residue>,
}

/// Decoded transition inputs. Enter this route only with authenticated owner ingress.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub enum Event {
    HomePrepared(Home),
    AssignedAdmission,
    IdleAdmission,
    SeatReserved(Record),
    NativePrepared(Record),
    Dispatch(Box<Claim>),
    AttachAdmission(Native),
    Attached(Native),
    Bound(Native),
    Registered {
        native: Native,
        home: Home,
        receipt: Record,
    },
    Activated {
        native: Native,
        grant: Record,
    },
    ExistingActivation {
        native: Native,
        grant: Record,
    },
    SessionStart(Native),
    RegistrationChanged {
        receipt: Record,
        change: RegistrationChange,
    },
    Relinked {
        native: Native,
        receipt: Record,
    },
    GrantRefused(Record),
    Failure(Record),
    Cancel(Record),
    Deadline(Deadline),
    CleanupRequested,
    CleanupUnresolved(Record),
    CleanupConfirmed(BTreeSet<Residue>),
}

/// Exact M16 cause of a competing registration.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistrationChange {
    Replaced,
    Claimed,
}

/// Authenticated owner reads used at the current compare cut.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Default, Eq, PartialEq)]
pub struct Evidence {
    pub scope: Option<Scope>,
    pub observed_home: Option<Home>,
    pub preparation: Option<Record>,
    pub seat: Option<Record>,
    pub claim: Option<Claim>,
    pub spent_claim: Option<Record>,
    pub binding: Option<Native>,
    pub active_grant: Option<Record>,
    pub startup: Option<Native>,
    pub registration: Option<Record>,
    pub verification: Option<Verification>,
    pub verified_registration: Option<VerifiedRegistration>,
    pub deadline: Option<Deadline>,
    pub now: Option<u64>,
    pub residue: Option<BTreeSet<Residue>>,
    pub attachment_resources: Option<AttachmentResources>,
    pub dispositions: Option<BTreeSet<Residue>>,
    pub cleanup_authority: Option<Record>,
    pub original_failure: Option<Record>,
    pub cancellation: Option<Record>,
}

/// Intents for the named owner, persisted before any invocation.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Eq, PartialEq)]
pub enum Effect {
    RequestAssignedSeat(Scope),
    Start(Claim),
    RequestRuntimeCleanup {
        native: Native,
        authority: Record,
    },
    RequestOwnerDisposition(Residue),
    SubmitBoardResidue {
        original: Record,
        residue: BTreeSet<Residue>,
    },
}

/// Admit the original E380 using the owner compare and declaration registry.
#[implements("FR-1577-AC-1")]
pub fn declare(
    owner: &mut impl Admission<Declaration, Option<State>, Effect, Declaration>,
    input: &Input<Declaration>,
) -> Result<Delivery<Option<State>, Effect>, Refusal> {
    admit(owner, input, |input, protected| {
        issuer(input, "dev-team/launcher", 1)?;
        if let Err(reason) =
            same(&input.body, protected).and_then(|()| verify_home(&protected.home))
        {
            return Ok(Decision::new("M25-T02", None).emit("E381").refuse(reason));
        }
        if protected.preparation_bound == 0 {
            return Err(Refusal::Unknown);
        }
        if protected.route == Route::Attach
            && matches!(protected.scope.assignment, Assignment::Idle { .. })
        {
            return Ok(Decision::new("M25-T02", None)
                .emit("E381")
                .refuse(Refusal::Scope));
        }
        Ok(Decision::new(
            "M25-T01",
            Some(State {
                phase: Phase::Declared,
                route: protected.route,
                scope: protected.scope.clone(),
                home: protected.home.clone(),
                native: None,
                claim: None,
                verification: None,
                residue: BTreeSet::new(),
            }),
        )
        .cite(&protected.scope.role)
        .cite(&protected.scope.profile)
        .cite(&protected.scope.program))
    })
}

/// Process one managed invocation. A refusal leaves selection with the caller
/// and cannot start or attach through the manual route.
pub fn handle(
    owner: &mut impl Owner<Event, State, Effect, Evidence>,
    input: &Input<Event>,
) -> Result<Delivery<State, Effect>, Refusal> {
    receive(owner, input, transition)
}

#[implements("FR-1577-AC-1")]
fn prepared(state: &State, supplied: &Home, evidence: &Evidence) -> Result<(), Refusal> {
    same(supplied, &state.home)?;
    same(supplied, need(evidence.observed_home.as_ref())?)?;
    same(&state.scope, need(evidence.scope.as_ref())?)?;
    verify_home(supplied)
}

fn verify_home(home: &Home) -> Result<(), Refusal> {
    for entry in [&home.location, &home.sessions, &home.board, &home.relay] {
        let path = Path::new(entry);
        if !path.is_absolute()
            || path
                .components()
                .any(|component| component == Component::ParentDir)
        {
            return Err(Refusal::Scope);
        }
    }
    same(
        Path::new(&home.location).join("sessions").as_path(),
        Path::new(&home.sessions),
    )
}

#[implements("FR-1577-AC-2")]
#[implements("FR-1577-AC-6")]
fn dispatch(
    subject: &str,
    state: &State,
    evidence: &Evidence,
    claim: &Claim,
) -> Result<(), Refusal> {
    same(claim, need(evidence.claim.as_ref())?)?;
    same(subject, claim.launch.as_str())?;
    same(&state.scope, need(evidence.scope.as_ref())?)?;
    same(&claim.preparation, need(evidence.preparation.as_ref())?)?;
    match state.scope.assignment {
        Assignment::Assigned { .. } => {
            same(
                need(claim.reservation.as_ref())?,
                need(evidence.seat.as_ref())?,
            )?;
        }
        Assignment::Idle { .. } => same(claim.reservation.as_ref(), None)?,
    }
    if !matches!(state.route, Route::Start)
        || state.claim.is_some()
        || evidence.spent_claim.is_some()
        || *need(evidence.now.as_ref())? >= claim.expires
    {
        return Err(Refusal::Stale);
    }
    Ok(())
}

#[implements("FR-1577-AC-3")]
#[implements("FR-1577-AC-7")]
fn native_match(state: &State, native: &Native, evidence: &Evidence) -> Result<(), Refusal> {
    same(native, need(state.native.as_ref())?)?;
    same(native, need(evidence.binding.as_ref())?)?;
    same(&state.scope, need(evidence.scope.as_ref())?)
}

#[implements("FR-1577-AC-4")]
#[implements("FR-1577-AC-5")]
fn uncertain(
    subject: &str,
    state: &State,
    deadline: &Deadline,
    evidence: &Evidence,
) -> Result<Decision<State, Effect>, Refusal> {
    same(deadline, need(evidence.deadline.as_ref())?)?;
    same(subject, deadline.launch.as_str())?;
    same(deadline.phase, state.phase)?;
    if *need(evidence.now.as_ref())? < deadline.expires {
        return Err(Refusal::Stale);
    }
    let mut next = state.clone();
    next.phase = Phase::Failed;
    next.residue =
        qualified_residue(subject, state, evidence, need(evidence.residue.as_ref())?)?.clone();
    let row = match state.phase {
        Phase::Declared => "m25_t04_declared_1_1",
        Phase::Prepared => "m25_t25_prepared_1_1",
        Phase::Validating => "m25_t25_validating_1_1",
        Phase::Starting => "m25_t10_starting_1_1",
        Phase::Detected => "m25_t25_detected_1_1",
        Phase::Bound => {
            let clock = armed_verification(subject, state, evidence)?;
            same(deadline, &clock.deadline)?;
            "m25_t14_bound_1_1"
        }
        Phase::Verified => "m25_t25_verified_1_1",
        _ => return Err(Refusal::NoMove),
    };
    let mut decision = Decision::new(row, next).cite(&deadline.record);
    if row.starts_with("m25_t25_") {
        decision.effects.push(Effect::SubmitBoardResidue {
            original: deadline.record.clone(),
            residue: decision.state.residue.clone(),
        });
    }
    Ok(decision)
}

#[implements("FR-1577-AC-4")]
fn qualified_residue<'a>(
    subject: &str,
    state: &State,
    evidence: &Evidence,
    resources: &'a BTreeSet<Residue>,
) -> Result<&'a BTreeSet<Residue>, Refusal> {
    if state.route != Route::Attach || resources.is_empty() {
        return Ok(resources);
    }
    let provenance = need(evidence.attachment_resources.as_ref())?;
    same(subject, provenance.launch.as_str())?;
    same(need(state.native.as_ref())?, &provenance.native)?;
    for resource in resources {
        if provenance.existing.iter().any(|original| {
            original.resource.issuer == resource.resource.issuer
                && original.resource.id == resource.resource.id
        }) {
            return Err(Refusal::Scope);
        }
        need(provenance.created.get(resource))?;
    }
    Ok(resources)
}

fn verify_clock(subject: &str, native: &Native, clock: &VerificationClock) -> Result<(), Refusal> {
    same(subject, clock.deadline.launch.as_str())?;
    same(Phase::Bound, clock.deadline.phase)?;
    same(native, &clock.native)?;
    if clock.deadline.record.issuer != "dev-team/launcher"
        || clock.armed_at >= clock.deadline.expires
    {
        return Err(Refusal::Authority);
    }
    Ok(())
}

#[implements("FR-1577-AC-5")]
#[implements("FR-1577-AC-7")]
fn armed_verification<'a>(
    subject: &str,
    state: &State,
    evidence: &'a Evidence,
) -> Result<&'a VerificationClock, Refusal> {
    let authoritative = need(evidence.verification.as_ref())?;
    same(need(state.verification.as_ref())?, authoritative)?;
    let Verification::Armed(clock) = authoritative else {
        return Err(Refusal::Stale);
    };
    verify_clock(subject, need(state.native.as_ref())?, clock)?;
    Ok(clock)
}

fn transition(
    case: &Case<State>,
    input: &Input<Event>,
    evidence: &Evidence,
) -> Result<Decision<State, Effect>, Refusal> {
    let state = &case.state;
    let mut next = state.clone();
    let idle = matches!(state.scope.assignment, Assignment::Idle { .. });
    let (row, phase) = match (state.phase, &input.body) {
        (Phase::Declared, Event::HomePrepared(home)) => {
            issuer(input, "dev-team/launcher", 1)?;
            prepared(state, home, evidence)?;
            ("m25_t03_declared_1_1", Phase::Prepared)
        }
        (Phase::Prepared, Event::AssignedAdmission) if !idle && state.route == Route::Start => {
            issuer(input, "dev-team/launcher", 1)?;
            prepared(state, &state.home, evidence)?;
            return Ok(Decision::new(
                "m25_t05_prepared_1_1",
                State {
                    phase: Phase::Validating,
                    ..next
                },
            )
            .effect(Effect::RequestAssignedSeat(state.scope.clone())));
        }
        (Phase::Prepared, Event::IdleAdmission) if idle && state.route == Route::Start => {
            issuer(input, "ix-runtime/M26", 1)?;
            prepared(state, &state.home, evidence)?;
            ("m25_t32_prepared_1_1", Phase::Validating)
        }
        (Phase::Validating, Event::SeatReserved(seat)) if !idle && state.route == Route::Start => {
            issuer(input, "ix-runtime/M26", 1)?;
            same(seat, need(evidence.seat.as_ref())?)?;
            return Ok(Decision::new("m25_t27_validating_1_1", next).cite(seat));
        }
        (Phase::Validating, Event::NativePrepared(preparation)) if state.route == Route::Start => {
            issuer(input, "ix-runtime/M26", 1)?;
            same(preparation, need(evidence.preparation.as_ref())?)?;
            prepared(state, &state.home, evidence)?;
            return Ok(Decision::new("m25_t27_validating_2_1", next).cite(preparation));
        }
        (Phase::Validating, Event::Dispatch(claim)) => {
            issuer(input, "ix-runtime/M26", 1)?;
            dispatch(&case.subject, state, evidence, claim)?;
            let row = match (idle, claim.placement) {
                (false, Placement::Local) => "m25_t06_validating_1_1",
                (false, Placement::Hosted) => "m25_t06_validating_2_1",
                (true, Placement::Local) => "m25_t33_validating_1_1",
                (true, Placement::Hosted) => "m25_t33_validating_2_1",
            };
            next.phase = Phase::Starting;
            next.native = Some(claim.native.clone());
            next.claim = Some(claim.record.clone());
            return Ok(Decision::new(row, next)
                .effect(Effect::Start(claim.as_ref().clone()))
                .cite(&claim.record)
                .cite(&claim.grant)
                .cite(&claim.preparation));
        }
        (Phase::Prepared, Event::AttachAdmission(native))
            if !idle && state.route == Route::Attach =>
        {
            issuer(input, "dev-team/launcher", 1)?;
            prepared(state, &state.home, evidence)?;
            same(native, need(evidence.binding.as_ref())?)?;
            need(evidence.active_grant.as_ref())?;
            next.native = Some(native.clone());
            ("m25_t28_prepared_1_1", Phase::Validating)
        }
        (Phase::Validating, Event::Attached(native)) if state.route == Route::Attach => {
            issuer(input, "ix-runtime/M26", 1)?;
            native_match(state, native, evidence)?;
            ("m25_t29_validating_1_1", Phase::Detected)
        }
        (Phase::Starting, Event::SessionStart(native)) => {
            issuer(input, "ix-relay/session-start", 1)?;
            same(native, need(state.native.as_ref())?)?;
            same(native, need(evidence.startup.as_ref())?)?;
            same(
                need(state.claim.as_ref())?,
                need(evidence.spent_claim.as_ref())?,
            )?;
            ("m25_t09_starting_1_1", Phase::Detected)
        }
        (phase @ (Phase::Starting | Phase::Detected), Event::Relinked { native, receipt }) => {
            issuer(input, "ix-relay/M16", 1)?;
            same(receipt, need(evidence.registration.as_ref())?)?;
            same(native, need(evidence.binding.as_ref())?)?;
            let original = need(state.native.as_ref())?;
            let relinked = Native {
                pane: native.pane.clone(),
                ..original.clone()
            };
            same(native, &relinked)?;
            next.native = Some(native.clone());
            let row = if phase == Phase::Starting {
                "m25_t18_starting_1_1"
            } else {
                "m25_t18_detected_1_1"
            };
            return Ok(Decision::new(row, next).cite(receipt));
        }
        (
            phase @ (Phase::Starting | Phase::Detected | Phase::Bound | Phase::Verified),
            Event::RegistrationChanged { receipt, change },
        ) => {
            issuer(input, "ix-relay/M16", 1)?;
            same(receipt, need(evidence.registration.as_ref())?)?;
            let successor = need(evidence.binding.as_ref())?;
            let original = need(state.native.as_ref())?;
            if successor.generation == original.generation {
                return Err(Refusal::Scope);
            }
            let row = match (phase, change) {
                (Phase::Starting, RegistrationChange::Replaced) => "m25_t17_starting_1_1",
                (Phase::Detected, RegistrationChange::Replaced) => "m25_t17_detected_1_1",
                (Phase::Bound, RegistrationChange::Replaced) => "m25_t17_bound_1_1",
                (Phase::Verified, RegistrationChange::Replaced) => "m25_t17_verified_1_1",
                (Phase::Starting, RegistrationChange::Claimed) => "m25_t17_starting_2_1",
                (Phase::Detected, RegistrationChange::Claimed) => "m25_t17_detected_2_1",
                (Phase::Bound, RegistrationChange::Claimed) => "m25_t17_bound_2_1",
                (Phase::Verified, RegistrationChange::Claimed) => "m25_t17_verified_2_1",
                _ => return Err(Refusal::NoMove),
            };
            next.phase = Phase::Failed;
            next.residue = qualified_residue(
                &case.subject,
                state,
                evidence,
                need(evidence.residue.as_ref())?,
            )?
            .clone();
            return Ok(Decision::new(row, next).emit("E381").cite(receipt));
        }
        (Phase::Detected, Event::Bound(native)) => {
            issuer(input, "ix-runtime/M26", 1)?;
            native_match(state, native, evidence)?;
            let row = match (state.route, idle) {
                (Route::Attach, _) => "m25_t30_detected_1_1",
                (Route::Start, true) => "m25_t34_detected_1_1",
                (Route::Start, false) => "m25_t11_detected_1_1",
            };
            let verification = need(evidence.verification.as_ref())?;
            let Verification::Armed(clock) = verification else {
                return Err(Refusal::Stale);
            };
            verify_clock(&case.subject, native, clock)?;
            next.verification = Some(verification.clone());
            next.phase = Phase::Bound;
            return Ok(Decision::new(row, next).cite(&clock.deadline.record));
        }
        (
            Phase::Bound,
            Event::Registered {
                native,
                home,
                receipt,
            },
        ) => {
            issuer(input, "ix-relay/M16", 1)?;
            native_match(state, native, evidence)?;
            prepared(state, home, evidence)?;
            same(receipt, need(evidence.registration.as_ref())?)?;
            let clock = armed_verification(&case.subject, state, evidence)?;
            let registration = need(evidence.verified_registration.as_ref())?;
            same(receipt, &registration.receipt)?;
            same(&clock.deadline.record, &registration.deadline)?;
            same(&clock.attempt, &registration.attempt)?;
            let now = *need(evidence.now.as_ref())?;
            if registration.observed_at < clock.armed_at
                || now < registration.observed_at
                || now >= clock.deadline.expires
            {
                return Err(Refusal::Stale);
            }
            next.verification = Some(Verification::Cancelled {
                clock: clock.clone(),
                by: receipt.clone(),
            });
            next.phase = Phase::Verified;
            return Ok(Decision::new("m25_t13_bound_1_1", next)
                .cite(receipt)
                .cite(&clock.deadline.record)
                .cite(&clock.attempt));
        }
        (Phase::Verified, Event::ExistingActivation { native, grant })
            if state.route == Route::Attach =>
        {
            issuer(input, "ix-runtime/M26", 1)?;
            native_match(state, native, evidence)?;
            same(grant, need(evidence.active_grant.as_ref())?)?;
            next.phase = Phase::Active;
            return Ok(Decision::new("m25_t31_verified_1_1", next).cite(grant));
        }
        (Phase::Verified, Event::Activated { native, grant }) if state.route == Route::Start => {
            issuer(input, "ix-runtime/M26", 1)?;
            native_match(state, native, evidence)?;
            same(grant, need(evidence.active_grant.as_ref())?)?;
            if idle {
                let Verification::Cancelled { .. } = need(state.verification.as_ref())? else {
                    return Err(Refusal::Unknown);
                };
                same(
                    need(state.claim.as_ref())?,
                    need(evidence.spent_claim.as_ref())?,
                )?;
            }
            let row = if idle {
                "m25_t35_verified_1_1"
            } else {
                "m25_t15_verified_1_1"
            };
            next.phase = Phase::Active;
            return Ok(Decision::new(row, next).cite(grant));
        }
        (_, Event::Deadline(deadline)) => {
            issuer(input, "dev-team/launcher", 1)?;
            return uncertain(&case.subject, state, deadline, evidence);
        }
        (phase @ (Phase::Validating | Phase::Verified), Event::GrantRefused(receipt)) => {
            issuer(input, "ix-runtime/M27", 1)?;
            same(receipt, need(evidence.original_failure.as_ref())?)?;
            next.phase = Phase::Failed;
            next.residue = qualified_residue(
                &case.subject,
                state,
                evidence,
                need(evidence.residue.as_ref())?,
            )?
            .clone();
            let row = if phase == Phase::Validating {
                "m25_t07_validating_1_1"
            } else {
                "m25_t16_verified_1_1"
            };
            return Ok(Decision::new(row, next).emit("E381").cite(receipt));
        }
        (phase, Event::Failure(receipt)) => {
            issuer(input, "dev-team/launcher", 1)?;
            same(receipt, need(evidence.original_failure.as_ref())?)?;
            next.phase = Phase::Failed;
            next.residue = qualified_residue(
                &case.subject,
                state,
                evidence,
                need(evidence.residue.as_ref())?,
            )?
            .clone();
            let row = match phase {
                Phase::Declared => "m25_t04_declared_1_1",
                Phase::Validating => "m25_t08_validating_1_1",
                Phase::Detected => "m25_t12_detected_1_1",
                Phase::Bound => "m25_t14_bound_1_1",
                _ => return Err(Refusal::NoMove),
            };
            return Ok(Decision::new(row, next).cite(receipt));
        }
        (phase, Event::Cancel(request)) => {
            issuer(input, "dev-team/launcher", 1)?;
            same(request, need(evidence.cancellation.as_ref())?)?;
            next.phase = Phase::Failed;
            let row = match phase {
                Phase::Declared => "m25_t22_declared_1_1",
                Phase::Prepared => "m25_t22_prepared_1_1",
                Phase::Validating if state.native.is_some() => "m25_t22_validating_2_1",
                Phase::Validating => "m25_t22_validating_1_1",
                Phase::Starting => "m25_t23_starting_1_1",
                Phase::Detected => "m25_t23_detected_1_1",
                Phase::Bound => "m25_t23_bound_1_1",
                Phase::Verified => "m25_t23_verified_1_1",
                _ => return Err(Refusal::NoMove),
            };
            next.residue = qualified_residue(
                &case.subject,
                state,
                evidence,
                need(evidence.residue.as_ref())?,
            )?
            .clone();
            return Ok(Decision::new(row, next).emit("E381").cite(request));
        }
        (Phase::Failed, Event::CleanupRequested) => {
            issuer(input, "dev-team/launcher", 1)?;
            let authorization = need(evidence.cleanup_authority.as_ref())?;
            qualified_residue(&case.subject, state, evidence, &state.residue)?;
            next.phase = Phase::Cleaning;
            let mut decision = Decision::new(
                if state.native.is_some() {
                    "m25_t19_failed_1_1"
                } else {
                    "m25_t19_failed_2_1"
                },
                next,
            )
            .cite(authorization);
            if state.route == Route::Start
                && let Some(native) = &state.native
            {
                decision.effects.push(Effect::RequestRuntimeCleanup {
                    native: native.clone(),
                    authority: authorization.clone(),
                });
            }
            decision.effects.extend(
                state
                    .residue
                    .iter()
                    .cloned()
                    .map(Effect::RequestOwnerDisposition),
            );
            return Ok(decision);
        }
        (Phase::Cleaning, Event::CleanupUnresolved(receipt)) => {
            issuer(input, "dev-team/launcher", 1)?;
            same(receipt, need(evidence.cleanup_authority.as_ref())?)?;
            qualified_residue(&case.subject, state, evidence, &state.residue)?;
            return Ok(Decision::new("m25_t21_cleaning_1_1", next)
                .cite(receipt)
                .effect(Effect::SubmitBoardResidue {
                    original: receipt.clone(),
                    residue: state.residue.clone(),
                }));
        }
        (Phase::Cleaning, Event::CleanupConfirmed(resources)) => {
            issuer(input, "dev-team/launcher", 1)?;
            same(resources, &state.residue)?;
            qualified_residue(&case.subject, state, evidence, resources)?;
            same(resources, need(evidence.dispositions.as_ref())?)?;
            next.residue.clear();
            ("m25_t20_cleaning_1_1", Phase::Cleaned)
        }
        _ => return Err(Refusal::NoMove),
    };
    next.phase = phase;
    Ok(Decision::new(row, next))
}
