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
    pub outer_draft: Record,
    pub cut: Record,
    pub receipt: Record,
    pub reviewer: Option<Principal>,
    pub exemption: Option<Exemption>,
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
    pub cut: Option<Cut>,
    pub draft: Option<Draft>,
    pub review: Option<ReviewReadback>,
    pub actions: Vec<Action>,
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
    RunEnded(Claim),
    ScheduleReadback(Claim),
    ImprovementReadback(Record),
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
    pub exemption_policy: Option<(Record, String)>,
    pub actions: Option<Vec<Action>>,
    pub publication: Option<Publication>,
    pub schedule_due: Option<Period>,
    pub ended_claim: Option<Claim>,
    pub improvement: Option<Improvement>,
    pub improvement_readback: Option<Record>,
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
                cut: None,
                draft: None,
                review: None,
                actions: Vec::new(),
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
    match decision {
        Review::Accepted { draft: inner } | Review::ChangesRequested { draft: inner } => {
            same(inner, &draft.record)?;
            same(proof.exemption.as_ref(), None)?;
            let reviewer = need(proof.reviewer.as_ref())?;
            same(&reviewer.identity, &input.occurrence.issuer)?;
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
                return Err(Refusal::Authority);
            }
            next.claim = Some(claim.clone());
            next.phase = Phase::Collecting;
            return Ok(Decision::new("m67_t02_due_1_1", next).cite(&claim.claim));
        }
        (Phase::Collecting, Event::Seal(cut)) => {
            issuer(input, &need(state.claim.as_ref())?.assessor.identity, 1)?;
            qualify_cut(state, cut, evidence)?;
            next.cut = Some(cut.clone());
            next.phase = Phase::Evaluating;
            return Ok(Decision::new("m67_t04_collecting_1_1", next).cite(&cut.identity));
        }
        (Phase::Evaluating, Event::Draft(draft)) => {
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
                    return Err(Refusal::Scope);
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
            return Ok(Decision::new(row, next)
                .cite(&proof.receipt)
                .cite(&proof.cut));
        }
        (Phase::Reviewed, Event::Actions(supplied)) => {
            issuer(input, "ix-board/assessment-owner", 1)?;
            actions(state, supplied, evidence)?;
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
            if proposal.hypothesis.is_empty() || proposal.baseline.id.is_empty() {
                return Err(Refusal::Unknown);
            }
            next.actions.clone_from(supplied);
            next.phase = Phase::ActionsRecorded;
            return Ok(Decision::new("m67_t12_reviewed_2_1", next)
                .effect(Effect::ProposeImprovement(proposal.clone()))
                .cite(&proposal.original)
                .cite(&proposal.baseline));
        }
        (phase @ (Phase::Collecting | Phase::Evaluating), Event::ImprovementReadback(receipt)) => {
            issuer(input, "ix-board/M66", 1)?;
            same(receipt, need(evidence.improvement_readback.as_ref())?)?;
            let row = if phase == Phase::Collecting {
                "m67_t18_collecting_1_1"
            } else {
                "m67_t18_evaluating_1_1"
            };
            return Ok(Decision::new(row, next).cite(receipt));
        }
        (phase, Event::ScheduleReadback(claim)) => {
            issuer(input, "ix-board/M57", 1)?;
            same(claim, need(evidence.exclusive_claim.as_ref())?)?;
            same(&claim.period, &state.period)?;
            same(&claim.assessment, &state.assessment)?;
            let row = match phase {
                Phase::Due => "m67_t24_due_2_1",
                Phase::Collecting => "m67_t24_collecting_2_1",
                Phase::Evaluating => "m67_t24_evaluating_2_1",
                Phase::Drafted => "m67_t24_drafted_2_1",
                Phase::Reviewed => "m67_t24_reviewed_2_1",
                Phase::ActionsRecorded => "m67_t24_actionsrecorded_2_1",
                _ => return Err(Refusal::NoMove),
            };
            return Ok(Decision::new(row, next).cite(&claim.claim));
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
            same(&publication.actions, &state.actions)?;
            match publication.incomplete_reason.as_deref() {
                None if phase == Phase::ActionsRecorded
                    && publication.unresolved_owners.is_empty() =>
                {
                    need(state.review.as_ref())?;
                    next.phase = Phase::Completed;
                    next.published = Some(publication.clone());
                    return Ok(Decision::new("m67_t14_actionsrecorded_1_1", next)
                        .cite(&publication.record)
                        .effect(Effect::Publish(publication.clone()))
                        .effect(Effect::OfferToDutyOwner(publication.record.clone())));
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
        (phase, Event::RunEnded(claim)) => {
            issuer(input, "ix-board/M57", 1)?;
            same(claim, need(state.claim.as_ref())?)?;
            same(claim, need(evidence.ended_claim.as_ref())?)?;
            let row = match phase {
                Phase::Collecting => "m67_t19_collecting_1_1",
                Phase::Evaluating => "m67_t19_evaluating_1_1",
                Phase::Drafted => "m67_t19_drafted_1_1",
                Phase::Reviewed => "m67_t19_reviewed_1_1",
                Phase::ActionsRecorded => "m67_t19_actionsrecorded_1_1",
                _ => return Err(Refusal::NoMove),
            };
            return Ok(Decision::new(row, next).cite(&claim.claim));
        }
        _ => return Err(Refusal::NoMove),
    };
    next.phase = phase;
    Ok(Decision::new(row, next))
}
