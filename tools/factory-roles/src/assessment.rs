//! M67 assessment ownership, review lineage and retained finding dispositions.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use crate::{
    Admission, Case, Decision, Delivery, Input, Owner, Record, Refusal, admit, issuer, need,
    receive, same,
};

/// Exact Board-scheduled occurrence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Period {
    pub job: Record,
    pub start: u64,
    pub end: u64,
    pub due: u64,
    pub deadline: Record,
}

/// Original Board job and declared assessment metadata at ingress.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Schedule {
    pub period: Period,
    pub kind: Record,
    pub assessment: Record,
    pub assessed: Principal,
}

/// Current assessor or reviewer identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Principal {
    pub identity: String,
    pub session: Record,
    pub grant: Record,
}

/// Exclusive M57 claim for one scheduled assessment kind.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Claim {
    pub period: Period,
    pub run: Record,
    pub claim: Record,
    pub kind: Record,
    pub assessment: Record,
    pub assessor: Principal,
}

/// Owner-specific qualification for a source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourcePolicy {
    pub owner: String,
    pub maximum_age: u64,
    pub minimum_numerator: u64,
    pub denominator: u64,
}

/// A source observation and its coverage, attributed to the original source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Source {
    pub observation: Record,
    pub observed_at: u64,
    pub numerator: u64,
    pub denominator: u64,
}

/// Immutable evidence snapshot for one assessment and period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cut {
    pub identity: Record,
    pub period: Period,
    pub collected_at: u64,
    pub sources: BTreeMap<String, Source>,
    pub gaps: BTreeMap<String, String>,
}

/// A finding binds its original evidence and expresses uncertainty.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finding {
    pub id: String,
    pub support: BTreeSet<Record>,
    pub uncertainty: String,
}

/// E272 lineage on the sealed source snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Draft {
    pub assessment: Record,
    pub record: Record,
    pub cut: Record,
    pub findings: Vec<Finding>,
}

/// Qualified E490 v1 outcomes. The outer wire payload supplies the draft
/// reference, while the owner record provides the cut and exemption reason.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Review {
    Accepted {
        draft: Record,
    },
    ChangesRequested {
        draft: Record,
    },
    NotRequired {
        draft: Record,
        kind: Record,
        policy: Record,
        rule: String,
    },
}

/// Exact E490 owner readback.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewReadback {
    pub outcome: Review,
    pub outer_draft: Record,
    pub cut: Record,
    pub receipt: Record,
    pub reviewer: Option<Principal>,
    pub exemption: Option<Exemption>,
}

/// Current Runtime authority for this reviewer generation and draft cut.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewGrant {
    pub assessment: Record,
    pub draft: Record,
    pub cut: Record,
    pub reviewer: Principal,
    pub role_binding: Record,
}

/// The original controller decision. No wire-only exemption is sufficient.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Exemption {
    pub controller: Record,
    pub draft: Record,
    pub cut: Record,
    pub kind: Record,
    pub policy: Record,
    pub rule: String,
    pub reason: String,
}

/// One attributable disposition in the original order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Action {
    pub finding: String,
    pub disposition: ActionDisposition,
}

/// Each action either references a verifiable owner or records a reason.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActionDisposition {
    Owned { record: Record, responsible: String },
    NoAction(String),
}

/// Original action-owner readback attributed to this finding and review.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionReadback {
    pub assessment: Record,
    pub draft: Record,
    pub cut: Record,
    pub action: Action,
    pub receipt: Record,
}

/// Published assessment with retained action custody.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Publication {
    pub record: Record,
    pub draft: Option<Record>,
    pub cut: Option<Record>,
    pub actions: Vec<Action>,
    pub unresolved_owners: BTreeMap<String, String>,
    pub incomplete_reason: Option<String>,
}

/// M67 lifecycle phases.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Due,
    Collecting,
    Evaluating,
    Drafted,
    Reviewed,
    ActionsRecorded,
    Completed,
    Incomplete,
}

/// Protected assessment state, keyed by one original scheduled period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    pub phase: Phase,
    pub assessment: Record,
    pub period: Period,
    pub kind: Record,
    pub assessed: Principal,
    pub claim: Option<Claim>,
    pub interrupted_claim: Option<Record>,
    pub cut: Option<Cut>,
    pub draft: Option<Draft>,
    pub review: Option<ReviewReadback>,
    pub actions: Vec<Action>,
    pub related: BTreeMap<Record, CutTiming>,
    pub published: Option<Publication>,
}

/// Inputs sourced from authenticated owner adapters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    Claim(Claim),
    Seal(Cut),
    Draft(Draft),
    Review(Review),
    Actions(Vec<Action>),
    ActionsWithImprovement {
        actions: Vec<Action>,
        proposal: Improvement,
    },
    Publish(Publication),
    Overdue(Period),
    RunEnded {
        claim: Claim,
        cause: RunEnd,
    },
    ScheduleReadback {
        claim: Claim,
        observation: RunObservation,
    },
    ScheduleChanged(Record),
    SamePeriodDue(Period),
    ImprovementReadback(ImprovementEvidence),
}

/// Whether M57 observed start or exclusive claim.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunObservation {
    Started,
    Claimed,
}

/// M57 failure and Runtime native exit have different issuance authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunEnd {
    Failed,
    AssessorExited,
}

/// M66's attributable observation kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImprovementEvent {
    Proposed,
    Applied,
    Measured,
    Ended,
}

/// Position of an M66 observation relative to the sealed immutable cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CutTiming {
    BeforeSeal,
    AfterSeal,
}

/// Board-qualified M66 occurrence and its assessment scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImprovementEvidence {
    pub receipt: Record,
    pub assessment: Record,
    pub event: ImprovementEvent,
    pub timing: CutTiming,
}

/// Exact M66 delegated improvement proposal with its original baseline.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Improvement {
    pub original: Record,
    pub hypothesis: String,
    pub scope: Record,
    pub baseline: Record,
}

/// Evidence read from the owners at the current assessment revision.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Evidence {
    pub original_period: Option<Period>,
    pub exclusive_claim: Option<Claim>,
    pub sources: Option<BTreeMap<String, Source>>,
    pub source_policy: Option<BTreeMap<String, SourcePolicy>>,
    pub draft: Option<Draft>,
    pub review: Option<ReviewReadback>,
    pub review_grant: Option<ReviewGrant>,
    pub exemption_policy: Option<(Record, String)>,
    pub actions: Option<Vec<Action>>,
    pub action_readbacks: BTreeMap<String, ActionReadback>,
    pub publication: Option<Publication>,
    pub schedule_due: Option<Period>,
    pub ended_claim: Option<(Claim, RunEnd)>,
    pub run_observation: Option<(Claim, RunObservation)>,
    pub next_period_change: Option<Record>,
    pub improvement: Option<Improvement>,
    pub improvement_readback: Option<ImprovementEvidence>,
}

/// Publication and referral are separate from M68's acceptance record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Effect {
    Publish(Publication),
    OfferToDutyOwner(Record),
    ProposeImprovement(Improvement),
}

/// Admit the original E244. Board checks the unique job/period key at insert.
#[implements("FR-1622-AC-1")]
pub fn due(
    board: &mut impl Admission<Schedule, State, Effect, Schedule>,
    input: &Input<Schedule>,
) -> Result<Delivery<State, Effect>, Refusal> {
    admit(board, input, |input, scheduled| {
        issuer(input, "ix-board/M57", 1)?;
        same(&input.body, scheduled)?;
        if scheduled.period.start >= scheduled.period.end
            || scheduled.period.end > scheduled.period.due
        {
            return Err(Refusal::Scope);
        }
        Ok(Decision::new(
            "M67-T01",
            State {
                phase: Phase::Due,
                assessment: scheduled.assessment.clone(),
                period: scheduled.period.clone(),
                kind: scheduled.kind.clone(),
                assessed: scheduled.assessed.clone(),
                claim: None,
                interrupted_claim: None,
                cut: None,
                draft: None,
                review: None,
                actions: Vec::new(),
                related: BTreeMap::new(),
                published: None,
            },
        )
        .cite(&scheduled.period.job)
        .cite(&scheduled.period.deadline)
        .cite(&scheduled.kind))
    })
}

/// Process a managed assessment through its protected owner port.
pub fn handle(
    board: &mut impl Owner<Event, State, Effect, Evidence>,
    input: &Input<Event>,
) -> Result<Delivery<State, Effect>, Refusal> {
    receive(board, input, transition)
}

#[implements("FR-1622-AC-1")]
#[implements("FR-1622-AC-4")]
fn qualify_cut(state: &State, cut: &Cut, evidence: &Evidence) -> Result<(), Refusal> {
    same(&cut.period, &state.period)?;
    same(&cut.sources, need(evidence.sources.as_ref())?)?;
    let policies = need(evidence.source_policy.as_ref())?;
    if policies.is_empty()
        || cut.sources.keys().any(|key| !policies.contains_key(key))
        || cut
            .gaps
            .iter()
            .any(|(key, reason)| !policies.contains_key(key) || reason.is_empty())
    {
        return Err(Refusal::Unknown);
    }
    for (key, policy) in policies {
        let source = need(cut.sources.get(key))?;
        let age = cut
            .collected_at
            .checked_sub(source.observed_at)
            .ok_or(Refusal::Stale)?;
        if policy.maximum_age == 0
            || policy.denominator == 0
            || age > policy.maximum_age
            || source.denominator != policy.denominator
            || source.numerator > source.denominator
            || source.numerator < policy.minimum_numerator
        {
            return Err(Refusal::Unknown);
        }
        same(&policy.owner, &source.observation.issuer)?;
        if source.numerator < source.denominator && !cut.gaps.contains_key(key) {
            return Err(Refusal::Unknown);
        }
    }
    Ok(())
}

#[implements("FR-1622-AC-2")]
fn review(
    state: &State,
    input: &Input<Event>,
    decision: &Review,
    evidence: &Evidence,
) -> Result<(&'static str, Phase), Refusal> {
    if input.version != 1 {
        return Err(Refusal::Version);
    }
    let draft = need(state.draft.as_ref())?;
    let cut = need(state.cut.as_ref())?;
    let proof = need(evidence.review.as_ref())?;
    same(&proof.outer_draft, &draft.record)?;
    same(&proof.cut, &cut.identity)?;
    same(&proof.receipt.issuer, &input.occurrence.issuer)?;
    same(&proof.receipt.id, &input.occurrence.id)?;
    same(decision, &proof.outcome)?;
    match decision {
        Review::Accepted { draft: inner } | Review::ChangesRequested { draft: inner } => {
            same(inner, &draft.record)?;
            same(proof.exemption.as_ref(), None)?;
            let reviewer = need(proof.reviewer.as_ref())?;
            same(&reviewer.identity, &input.occurrence.issuer)?;
            let authority = need(evidence.review_grant.as_ref())?;
            same(&authority.assessment, &state.assessment)?;
            same(&authority.draft, &draft.record)?;
            same(&authority.cut, &cut.identity)?;
            same(&authority.reviewer, reviewer)?;
            if authority.reviewer.grant.issuer != "ix-runtime/M27"
                || authority.role_binding.issuer != "ix-runtime/M29"
            {
                return Err(Refusal::Authority);
            }
            let assessor = &need(state.claim.as_ref())?.assessor;
            if reviewer.identity == assessor.identity
                || reviewer.identity == state.assessed.identity
                || reviewer.session == assessor.session
                || reviewer.session == state.assessed.session
            {
                return Err(Refusal::Authority);
            }
            if matches!(decision, Review::Accepted { .. }) {
                Ok(("m67_t09_drafted_1_1", Phase::Reviewed))
            } else {
                Ok(("m67_t10_drafted_1_1", Phase::Evaluating))
            }
        }
        Review::NotRequired {
            draft: inner,
            kind,
            policy,
            rule,
        } => {
            issuer(input, "ix-board/assessment-controller", 1)?;
            let exemption = need(proof.exemption.as_ref())?;
            same(proof.reviewer.as_ref(), None)?;
            same(&exemption.controller.issuer, &input.occurrence.issuer)?;
            same(inner, &draft.record)?;
            same(&exemption.draft, inner)?;
            same(&exemption.cut, &cut.identity)?;
            same(kind, &state.kind)?;
            same(kind, &exemption.kind)?;
            same(policy, &exemption.policy)?;
            same(rule, &exemption.rule)?;
            let approved = need(evidence.exemption_policy.as_ref())?;
            same((policy, rule), (&approved.0, &approved.1))?;
            if exemption.reason.is_empty() {
                return Err(Refusal::Unknown);
            }
            Ok(("m67_t25_drafted_1_1", Phase::Reviewed))
        }
    }
}

#[implements("FR-1622-AC-3")]
fn actions(state: &State, supplied: &[Action], evidence: &Evidence) -> Result<(), Refusal> {
    same(supplied, need(evidence.actions.as_ref())?.as_slice())?;
    let draft = need(state.draft.as_ref())?;
    let all: BTreeSet<_> = draft.findings.iter().map(|finding| &finding.id).collect();
    let mut accounted = BTreeSet::new();
    for action in supplied {
        if !accounted.insert(&action.finding) {
            return Err(Refusal::Conflict);
        }
        match &action.disposition {
            ActionDisposition::Owned { responsible, .. } if responsible.is_empty() => {
                return Err(Refusal::Unknown);
            }
            ActionDisposition::NoAction(reason) if reason.is_empty() => {
                return Err(Refusal::Unknown);
            }
            _ => {}
        }
    }
    same(all, accounted)
}

#[implements("FR-1622-AC-3")]
fn action_receipts<'a>(state: &State, evidence: &'a Evidence) -> Result<Vec<&'a Record>, Refusal> {
    let draft = need(state.draft.as_ref())?;
    let cut = need(state.cut.as_ref())?;
    actions(state, &state.actions, evidence)?;
    let mut receipts = Vec::new();
    for action in &state.actions {
        let ActionDisposition::Owned { record, .. } = &action.disposition else {
            continue;
        };
        let readback = need(evidence.action_readbacks.get(&action.finding))?;
        same(&readback.assessment, &state.assessment)?;
        same(&readback.draft, &draft.record)?;
        same(&readback.cut, &cut.identity)?;
        same(&readback.action, action)?;
        if !matches!(
            readback.receipt.issuer.as_str(),
            "ix-board/M01" | "ix-board/M66" | "ix-relay/M23"
        ) {
            return Err(Refusal::Authority);
        }
        same(&readback.receipt.issuer, &record.issuer)?;
        receipts.push(&readback.receipt);
    }
    Ok(receipts)
}

#[implements("FR-1622-AC-3")]
fn transition(
    case: &Case<State>,
    input: &Input<Event>,
    evidence: &Evidence,
) -> Result<Decision<State, Effect>, Refusal> {
    let state = &case.state;
    if matches!(state.phase, Phase::Completed | Phase::Incomplete) {
        return Err(Refusal::NoMove);
    }
    same(&state.period, need(evidence.original_period.as_ref())?)?;
    let mut next = state.clone();
    let (row, phase) = match (state.phase, &input.body) {
        (Phase::Due, Event::Claim(claim)) => {
            issuer(input, "ix-board/assessment-owner", 1)?;
            same(claim, need(evidence.exclusive_claim.as_ref())?)?;
            same(&claim.period, &state.period)?;
            same(&claim.kind, &state.kind)?;
            same(&claim.assessment, &state.assessment)?;
            if claim.period.start >= claim.period.end || claim.period.end > claim.period.due {
                return Err(Refusal::Scope);
            }
            if claim.assessor.identity == state.assessed.identity
                || claim.assessor.session == state.assessed.session
            {
                return Ok(Decision::new("m67_t03_due_1_1", next)
                    .cite(&claim.claim)
                    .refuse(Refusal::Authority));
            }
            next.claim = Some(claim.clone());
            next.phase = Phase::Collecting;
            return Ok(Decision::new("m67_t02_due_1_1", next).cite(&claim.claim));
        }
        (Phase::Collecting, Event::Seal(cut)) => {
            same(state.interrupted_claim.as_ref(), None)?;
            issuer(input, &need(state.claim.as_ref())?.assessor.identity, 1)?;
            if let Err(reason) = qualify_cut(state, cut, evidence) {
                let row = if reason == Refusal::Scope {
                    "m67_t05_collecting_1_1"
                } else {
                    "m67_t06_collecting_1_1"
                };
                return Ok(Decision::new(row, next).cite(&cut.identity).refuse(reason));
            }
            next.cut = Some(cut.clone());
            next.phase = Phase::Evaluating;
            return Ok(Decision::new("m67_t04_collecting_1_1", next).cite(&cut.identity));
        }
        (Phase::Evaluating, Event::Draft(draft)) => {
            same(state.interrupted_claim.as_ref(), None)?;
            issuer(input, &need(state.claim.as_ref())?.assessor.identity, 1)?;
            same(draft, need(evidence.draft.as_ref())?)?;
            same(&draft.assessment, &state.assessment)?;
            let cut = need(state.cut.as_ref())?;
            same(&draft.cut, &cut.identity)?;
            let mut findings = BTreeSet::new();
            for finding in &draft.findings {
                if !findings.insert(&finding.id)
                    || finding.support.is_empty()
                    || finding.uncertainty.is_empty()
                    || finding.support.iter().any(|support| {
                        !cut.sources
                            .values()
                            .any(|source| &source.observation == support)
                    })
                {
                    return Ok(Decision::new("m67_t08_evaluating_1_1", next)
                        .cite(&draft.record)
                        .refuse(Refusal::Scope));
                }
            }
            next.draft = Some(draft.clone());
            next.phase = Phase::Drafted;
            return Ok(Decision::new("m67_t07_evaluating_1_1", next).cite(&draft.record));
        }
        (Phase::Drafted, Event::Review(decision)) => {
            let (row, phase) = review(state, input, decision, evidence)?;
            let proof = need(evidence.review.as_ref())?;
            next.review = Some(proof.clone());
            next.phase = phase;
            let mut decision = Decision::new(row, next)
                .cite(&proof.receipt)
                .cite(&proof.cut);
            if proof.reviewer.is_some() {
                let grant = need(evidence.review_grant.as_ref())?;
                decision = decision
                    .cite(&grant.reviewer.grant)
                    .cite(&grant.role_binding);
            }
            return Ok(decision);
        }
        (Phase::Reviewed, Event::Actions(supplied)) => {
            issuer(input, "ix-board/assessment-owner", 1)?;
            if let Err(reason) = actions(state, supplied, evidence) {
                return Ok(Decision::new("m67_t13_reviewed_1_1", next).refuse(reason));
            }
            next.actions.clone_from(supplied);
            ("m67_t12_reviewed_1_1", Phase::ActionsRecorded)
        }
        (
            Phase::Reviewed,
            Event::ActionsWithImprovement {
                actions: supplied,
                proposal,
            },
        ) => {
            issuer(input, "ix-board/assessment-owner", 1)?;
            actions(state, supplied, evidence)?;
            same(proposal, need(evidence.improvement.as_ref())?)?;
            same(&proposal.scope, &state.assessment)?;
            if proposal.hypothesis.is_empty()
                || proposal.baseline.issuer.is_empty()
                || proposal.baseline.id.is_empty()
                || proposal.baseline.revision.is_empty()
            {
                return Err(Refusal::Unknown);
            }
            next.actions.clone_from(supplied);
            next.phase = Phase::ActionsRecorded;
            return Ok(Decision::new("m67_t12_reviewed_2_1", next)
                .effect(Effect::ProposeImprovement(proposal.clone()))
                .cite(&proposal.original)
                .cite(&proposal.baseline));
        }
        (
            phase @ (Phase::Collecting | Phase::Evaluating),
            Event::ImprovementReadback(observation),
        ) => {
            issuer(input, "ix-board/M66", 1)?;
            same(observation, need(evidence.improvement_readback.as_ref())?)?;
            same(&observation.assessment, &state.assessment)?;
            let row = match (phase, observation.event) {
                (Phase::Collecting, ImprovementEvent::Proposed) => "m67_t18_collecting_1_1",
                (Phase::Collecting, ImprovementEvent::Applied) => "m67_t18_collecting_2_1",
                (Phase::Collecting, ImprovementEvent::Measured) => "m67_t18_collecting_3_1",
                (Phase::Collecting, ImprovementEvent::Ended) => "m67_t18_collecting_4_1",
                (Phase::Evaluating, ImprovementEvent::Proposed) => "m67_t18_evaluating_1_1",
                (Phase::Evaluating, ImprovementEvent::Applied) => "m67_t18_evaluating_2_1",
                (Phase::Evaluating, ImprovementEvent::Measured) => "m67_t18_evaluating_3_1",
                (Phase::Evaluating, ImprovementEvent::Ended) => "m67_t18_evaluating_4_1",
                _ => return Err(Refusal::NoMove),
            };
            let timing = if state.cut.is_some() {
                CutTiming::AfterSeal
            } else {
                CutTiming::BeforeSeal
            };
            same(observation.timing, timing)?;
            next.related
                .insert(observation.receipt.clone(), observation.timing);
            return Ok(Decision::new(row, next).cite(&observation.receipt));
        }
        (phase, Event::ScheduleReadback { claim, observation }) => {
            let source = if *observation == RunObservation::Claimed {
                "ix-board/M57"
            } else {
                "assessment/scheduled-worker"
            };
            issuer(input, source, 1)?;
            let protected = need(evidence.run_observation.as_ref())?;
            same((claim, observation), (&protected.0, &protected.1))?;
            same(&claim.period, &state.period)?;
            same(&claim.assessment, &state.assessment)?;
            same(&claim.kind, &state.kind)?;
            if claim.assessor.identity == state.assessed.identity
                || claim.assessor.session == state.assessed.session
            {
                return Err(Refusal::Authority);
            }
            if let Some(prior) = &state.interrupted_claim {
                if *observation == RunObservation::Claimed {
                    if &claim.claim == prior {
                        return Err(Refusal::Stale);
                    }
                    next.claim = Some(claim.clone());
                    next.interrupted_claim = None;
                }
            } else if let Some(current) = &state.claim {
                same(claim, current)?;
            }
            let row = match (phase, observation) {
                (Phase::Due, RunObservation::Started) => "m67_t24_due_1_1",
                (Phase::Collecting, RunObservation::Started) => "m67_t24_collecting_1_1",
                (Phase::Evaluating, RunObservation::Started) => "m67_t24_evaluating_1_1",
                (Phase::Drafted, RunObservation::Started) => "m67_t24_drafted_1_1",
                (Phase::Reviewed, RunObservation::Started) => "m67_t24_reviewed_1_1",
                (Phase::ActionsRecorded, RunObservation::Started) => "m67_t24_actionsrecorded_1_1",
                (Phase::Due, RunObservation::Claimed) => "m67_t24_due_2_1",
                (Phase::Collecting, RunObservation::Claimed) => "m67_t24_collecting_2_1",
                (Phase::Evaluating, RunObservation::Claimed) => "m67_t24_evaluating_2_1",
                (Phase::Drafted, RunObservation::Claimed) => "m67_t24_drafted_2_1",
                (Phase::Reviewed, RunObservation::Claimed) => "m67_t24_reviewed_2_1",
                (Phase::ActionsRecorded, RunObservation::Claimed) => "m67_t24_actionsrecorded_2_1",
                _ => return Err(Refusal::NoMove),
            };
            return Ok(Decision::new(row, next).cite(&claim.claim));
        }
        (Phase::Due, Event::SamePeriodDue(period)) => {
            issuer(input, "ix-board/M57", 1)?;
            same(period, &state.period)?;
            return Ok(Decision::new("m67_t20_due_1_1", next).cite(&period.deadline));
        }
        (phase, Event::ScheduleChanged(next_job)) => {
            issuer(input, "assessment/job-owner", 1)?;
            same(next_job, need(evidence.next_period_change.as_ref())?)?;
            let row = match phase {
                Phase::Due => "m67_t23_due_1_1",
                Phase::Collecting => "m67_t23_collecting_1_1",
                Phase::Evaluating => "m67_t23_evaluating_1_1",
                Phase::Drafted => "m67_t23_drafted_1_1",
                Phase::Reviewed => "m67_t23_reviewed_1_1",
                Phase::ActionsRecorded => "m67_t23_actionsrecorded_1_1",
                _ => return Err(Refusal::NoMove),
            };
            return Ok(Decision::new(row, next).cite(next_job));
        }
        (phase, Event::Publish(publication)) => {
            issuer(input, "ix-board/assessment-owner", 1)?;
            same(publication, need(evidence.publication.as_ref())?)?;
            same(
                publication.draft.as_ref(),
                state.draft.as_ref().map(|draft| &draft.record),
            )?;
            same(
                publication.cut.as_ref(),
                state.cut.as_ref().map(|cut| &cut.identity),
            )?;
            if phase == Phase::ActionsRecorded
                && publication.incomplete_reason.is_some()
                && publication.actions != state.actions
            {
                return Ok(Decision::new("m67_t16_actionsrecorded_1_1", next)
                    .cite(&publication.record)
                    .refuse(Refusal::Scope));
            }
            same(&publication.actions, &state.actions)?;
            match publication.incomplete_reason.as_deref() {
                None if phase == Phase::ActionsRecorded
                    && publication.unresolved_owners.is_empty() =>
                {
                    need(state.review.as_ref())?;
                    let action_receipts = action_receipts(state, evidence)?;
                    next.phase = Phase::Completed;
                    next.published = Some(publication.clone());
                    let mut decision = Decision::new("m67_t14_actionsrecorded_1_1", next)
                        .cite(&publication.record)
                        .effect(Effect::Publish(publication.clone()))
                        .effect(Effect::OfferToDutyOwner(publication.record.clone()));
                    for receipt in action_receipts {
                        decision = decision.cite(receipt);
                    }
                    return Ok(decision);
                }
                Some(reason) if !reason.is_empty() => {
                    if publication.unresolved_owners.values().any(String::is_empty) {
                        return Err(Refusal::Unknown);
                    }
                    let accounted: BTreeSet<_> =
                        state.actions.iter().map(|action| &action.finding).collect();
                    if let Some(draft) = &state.draft {
                        for finding in &draft.findings {
                            if !accounted.contains(&finding.id)
                                && !publication.unresolved_owners.contains_key(&finding.id)
                            {
                                return Err(Refusal::Unknown);
                            }
                        }
                    }
                    let row = match phase {
                        Phase::Due => "m67_t15_due_1_1",
                        Phase::Collecting => "m67_t15_collecting_1_1",
                        Phase::Evaluating => "m67_t15_evaluating_1_1",
                        Phase::Drafted => "m67_t15_drafted_1_1",
                        Phase::Reviewed => "m67_t15_reviewed_1_1",
                        Phase::ActionsRecorded => "m67_t26_actionsrecorded_1_1",
                        _ => return Err(Refusal::NoMove),
                    };
                    next.phase = Phase::Incomplete;
                    next.published = Some(publication.clone());
                    return Ok(Decision::new(row, next)
                        .cite(&publication.record)
                        .effect(Effect::Publish(publication.clone())));
                }
                _ => return Err(Refusal::NoMove),
            }
        }
        (phase, Event::Overdue(period)) => {
            issuer(input, "ix-board/M57", 1)?;
            same(period, &state.period)?;
            same(period, need(evidence.schedule_due.as_ref())?)?;
            let row = match phase {
                Phase::Due => "m67_t17_due_1_1",
                Phase::Collecting => "m67_t17_collecting_1_1",
                Phase::Evaluating => "m67_t17_evaluating_1_1",
                Phase::Drafted => "m67_t17_drafted_1_1",
                Phase::Reviewed => "m67_t17_reviewed_1_1",
                Phase::ActionsRecorded => "m67_t17_actionsrecorded_1_1",
                _ => return Err(Refusal::NoMove),
            };
            return Ok(Decision::new(row, next).cite(&period.deadline));
        }
        (phase, Event::RunEnded { claim, cause }) => {
            let source = match cause {
                RunEnd::Failed => "assessment/scheduled-worker",
                RunEnd::AssessorExited => "ix-runtime/M26",
            };
            issuer(input, source, 1)?;
            same(claim, need(state.claim.as_ref())?)?;
            let observed = need(evidence.ended_claim.as_ref())?;
            same((claim, cause), (&observed.0, &observed.1))?;
            next.interrupted_claim = Some(claim.claim.clone());
            let row = match (phase, cause) {
                (Phase::Collecting, RunEnd::Failed) => "m67_t19_collecting_1_1",
                (Phase::Evaluating, RunEnd::Failed) => "m67_t19_evaluating_1_1",
                (Phase::Drafted, RunEnd::Failed) => "m67_t19_drafted_1_1",
                (Phase::Reviewed, RunEnd::Failed) => "m67_t19_reviewed_1_1",
                (Phase::ActionsRecorded, RunEnd::Failed) => "m67_t19_actionsrecorded_1_1",
                (Phase::Collecting, RunEnd::AssessorExited) => "m67_t19_collecting_2_1",
                (Phase::Evaluating, RunEnd::AssessorExited) => "m67_t19_evaluating_2_1",
                (Phase::Drafted, RunEnd::AssessorExited) => "m67_t19_drafted_2_1",
                (Phase::Reviewed, RunEnd::AssessorExited) => "m67_t19_reviewed_2_1",
                (Phase::ActionsRecorded, RunEnd::AssessorExited) => "m67_t19_actionsrecorded_2_1",
                _ => return Err(Refusal::NoMove),
            };
            return Ok(Decision::new(row, next).cite(&claim.claim));
        }
        _ => return Err(Refusal::NoMove),
    };
    next.phase = phase;
    Ok(Decision::new(row, next))
}
