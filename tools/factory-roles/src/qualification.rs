//! M76's dev-team-owned qualification record transitions.
//!
//! Inputs are issuer-qualified references resolved by the owner's protected
//! read. This module does not construct Runtime, Quoin, or source-adapter facts.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use crate::{Case, Decision, Delivery, Input, Owner, Record, Refusal, receive, same};

/// Protected M76 lifecycle phase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Defined,
    Prepared,
    Executing,
    Comparing,
    Passed,
    Failed,
    Inconclusive,
    Recorded,
}

/// Immutable identity and pins fixed by the original Quoin E281 admission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Run {
    pub id: Record,
    pub plan: Record,
    pub subject: Record,
    pub model: Record,
    pub implementation: Record,
    pub generator: Record,
    pub suite: Record,
    pub fixtures: Record,
    pub deadline: Record,
}

/// Qualified original E316 preparation joined to the run's exact pinned inputs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Preparation {
    pub original: Record,
    pub run: Record,
    pub model: Record,
    pub source_revision: Record,
    pub fixtures: Record,
    pub generated_manifest: Record,
    pub isolation: Record,
    pub cases: BTreeSet<Record>,
}

/// Qualified original E511 and the exact prepared fixture execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionStart {
    pub original: Record,
    pub run: Record,
    pub preparation: Record,
    pub fixtures: Record,
    pub case_count: u64,
}

/// Original owner event to qualify. Payloads remain those of their declared
/// owner; this enum selects the M76 transition and carries only its occurrence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    BindPreparation(Record),
    BindExecutionStart(Record),
    RetainObservation {
        original: Record,
        kind: ObservationKind,
    },
    SealObservations(Record),
    Compare(Record),
    RecordResult(Record),
}

/// Verified original M76 state and its retained evidence references.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    pub phase: Phase,
    pub run: Run,
    pub prepared: Option<Record>,
    pub generated_manifest: Option<Record>,
    pub generated_cases: BTreeSet<Record>,
    pub start: Option<Record>,
    pub observations: BTreeMap<Record, Observation>,
    pub seal: Option<Record>,
    pub comparison: Option<Comparison>,
    pub result: Option<ResultRecord>,
    pub e319: Option<Record>,
}

/// Comparator's original classified outcome, after its typed E318/cut has
/// been authenticated by the owner reader.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Comparison {
    pub record: Record,
    pub run: Record,
    pub plan: Record,
    pub subject: Record,
    pub model: Record,
    pub implementation: Record,
    pub generator: Record,
    pub fixtures: Record,
    pub sealed_observations: Record,
    pub comparator_cut: Record,
    pub outcome: Outcome,
    pub on_time: bool,
    pub complete: bool,
    pub attributable_mismatches: BTreeSet<Record>,
    pub evidence: BTreeSet<Record>,
}

/// One authenticated M75 original linked to its generated case.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Observation {
    pub kind: ObservationKind,
    pub original: Record,
    pub case: Record,
    pub run: Record,
}

/// Original E317 and complete case disposition at its compare revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservationSeal {
    pub original: Record,
    pub run: Record,
    pub observations: BTreeMap<Record, Observation>,
    pub not_run: BTreeMap<Record, Record>,
    pub cases: BTreeSet<Record>,
}

/// M75 originals consumed by M76-T07/T08.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObservationKind {
    E305,
    E306,
    E307,
    E308,
    E309,
    E310,
    E311,
    E312,
    E313,
    E314,
    E315,
}

/// Frozen qualification outcome from the accepted M76 contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Passed,
    Failed,
    Inconclusive,
}

/// Original result-ready fact and settled custody references from E001.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResultRecord {
    pub fact: Record,
    pub fact_key: String,
    /// Authenticated adapter binding returned by the protected owner read.
    pub source_adapter: Record,
    pub run: Record,
    pub plan: Record,
    pub subject: Record,
    pub expected_revision: String,
    pub outcome: Outcome,
    pub limits: BTreeSet<Record>,
    pub custody: Record,
    pub evidence: BTreeSet<Record>,
}

/// Authenticated source-owner cut. Missing external records are represented as
/// `None`; callers cannot satisfy a guard with a local assertion.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Evidence {
    pub prepared: Option<Preparation>,
    pub execution_start: Option<ExecutionStart>,
    pub observations: BTreeMap<Record, Observation>,
    pub sealed_observations: Option<ObservationSeal>,
    pub comparison: Option<Comparison>,
    pub result_ready: Option<ResultRecord>,
    pub current_journal: Option<Record>,
    pub unfenced_journal: Option<Record>,
    pub now: Option<u64>,
    pub run_deadline: Option<u64>,
    pub deadline: Option<Record>,
}

/// Outputs committed with an M76 original receipt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Effect {
    /// E319 is allocated only in the same owner transaction that records the
    /// result and fixture disposition. The owner supplies its stable identity.
    RecordE319 {
        result: ResultRecord,
        comparison: Option<Record>,
    },
}

fn suite_owner(record: &Record, state: &State) -> Result<(), Refusal> {
    same(record.issuer.as_str(), state.run.suite.issuer.as_str())
}

fn run_record(state: &State, record: &Record) -> Result<(), Refusal> {
    same(record, &state.run.id)
}

fn includes_all(have: &BTreeSet<Record>, expected: &[&Record]) -> Result<(), Refusal> {
    if expected.iter().all(|record| have.contains(*record)) {
        Ok(())
    } else {
        Err(Refusal::Unknown)
    }
}

/// Run one M76 operation through the protected owner port. The owner reader
/// must authenticate original external facts and return one coherent cut;
/// persistence compares the exact occurrence and run revision atomically.
#[implements("FR-1630-AC-1", "FR-1630-AC-2", "FR-1630-AC-3", "FR-1630-AC-5")]
pub fn handle(
    owner_port: &mut impl Owner<Event, State, Effect, Evidence>,
    input: &Input<Event>,
) -> Result<Delivery<State, Effect>, Refusal> {
    let record = match &input.body {
        Event::BindPreparation(record)
        | Event::BindExecutionStart(record)
        | Event::RetainObservation {
            original: record, ..
        }
        | Event::SealObservations(record)
        | Event::Compare(record)
        | Event::RecordResult(record) => record,
    };
    same(&input.occurrence.issuer, &record.issuer)?;
    same(&input.occurrence.id, &record.id)?;
    receive(owner_port, input, select)
}

fn select(
    case: &Case<State>,
    input: &Input<Event>,
    evidence: &Evidence,
) -> Result<Decision<State, Effect>, Refusal> {
    let mut next = case.state.clone();
    match (&case.state.phase, &input.body) {
        (Phase::Defined, Event::BindPreparation(original)) => {
            suite_owner(original, &case.state)?;
            let prepared = evidence.prepared.as_ref().ok_or(Refusal::Unknown)?;
            same(&prepared.original, original)?;
            run_record(&case.state, &prepared.run)?;
            same(&prepared.model, &case.state.run.model)?;
            same(&prepared.source_revision, &case.state.run.implementation)?;
            same(&prepared.fixtures, &case.state.run.fixtures)?;
            let manifest = &prepared.generated_manifest;
            let isolation = &prepared.isolation;
            if prepared.cases.is_empty() {
                return Err(Refusal::Unknown);
            }
            let journal = evidence.current_journal.as_ref().ok_or(Refusal::Unknown)?;
            let unfenced = evidence.unfenced_journal.as_ref().ok_or(Refusal::Unknown)?;
            same(journal, unfenced)?;
            next.phase = Phase::Prepared;
            next.prepared = Some(original.clone());
            next.generated_manifest = Some(manifest.clone());
            next.generated_cases = prepared.cases.clone();
            Ok(Decision::new("M76-T03-bind-preparation", next)
                .cite(original)
                .cite(&prepared.original)
                .cite(manifest)
                .cite(isolation)
                .cite(journal))
        }
        (Phase::Prepared, Event::BindExecutionStart(original)) => {
            suite_owner(original, &case.state)?;
            let start = evidence.execution_start.as_ref().ok_or(Refusal::Unknown)?;
            same(&start.original, original)?;
            run_record(&case.state, &start.run)?;
            same(&start.fixtures, &case.state.run.fixtures)?;
            same(&case.state.prepared, &Some(start.preparation.clone()))?;
            same(
                &start.case_count,
                &(case.state.generated_cases.len() as u64),
            )?;
            let journal = evidence.current_journal.as_ref().ok_or(Refusal::Unknown)?;
            let unfenced = evidence.unfenced_journal.as_ref().ok_or(Refusal::Unknown)?;
            same(journal, unfenced)?;
            let now = evidence.now.ok_or(Refusal::Unknown)?;
            let deadline = evidence.run_deadline.ok_or(Refusal::Unknown)?;
            same(&Some(case.state.run.deadline.clone()), &evidence.deadline)?;
            if now >= deadline {
                return Err(Refusal::Stale);
            }
            next.phase = Phase::Executing;
            next.start = Some(original.clone());
            Ok(Decision::new("M76-T06-bind-execution-start", next)
                .cite(original)
                .cite(&start.original)
                .cite(journal))
        }
        (Phase::Executing, Event::RetainObservation { original, kind }) => {
            let observation = evidence
                .observations
                .values()
                .find(|observation| &observation.original == original)
                .ok_or(Refusal::Unknown)?;
            same(original.issuer.as_str(), "ix-runtime/M75")?;
            same(&observation.kind, kind)?;
            same(&observation.run, &case.state.run.id)?;
            if !case.state.generated_cases.contains(&observation.case) {
                return Err(Refusal::Scope);
            }
            if let Some(previous) = next.observations.get(&observation.case) {
                same(previous, observation)?;
            } else {
                next.observations
                    .insert(observation.case.clone(), observation.clone());
            }
            Ok(Decision::new("M76-T07-T08-retain-original-observation", next).cite(original))
        }
        (Phase::Executing, Event::SealObservations(original)) => {
            suite_owner(original, &case.state)?;
            let seal = evidence
                .sealed_observations
                .as_ref()
                .ok_or(Refusal::Unknown)?;
            same(&seal.original, original)?;
            run_record(&case.state, &seal.run)?;
            same(&case.state.observations, &seal.observations)?;
            same(&seal.cases, &case.state.generated_cases)?;
            let covered: BTreeSet<_> = seal
                .observations
                .keys()
                .chain(seal.not_run.keys())
                .cloned()
                .collect();
            same(&covered, &seal.cases)?;
            if seal
                .observations
                .keys()
                .any(|case| seal.not_run.contains_key(case))
            {
                return Err(Refusal::Conflict);
            }
            let journal = evidence.current_journal.as_ref().ok_or(Refusal::Unknown)?;
            let unfenced = evidence.unfenced_journal.as_ref().ok_or(Refusal::Unknown)?;
            same(journal, unfenced)?;
            next.phase = Phase::Comparing;
            next.observations = evidence.observations.clone();
            next.seal = Some(original.clone());
            Ok(Decision::new("M76-T09-seal-original-observations", next)
                .cite(original)
                .cite(&seal.original)
                .cite(journal))
        }
        (Phase::Comparing, Event::Compare(original)) => {
            suite_owner(original, &case.state)?;
            let comparison = evidence.comparison.as_ref().ok_or(Refusal::Unknown)?;
            same(&comparison.record, original)?;
            run_record(&case.state, &comparison.run)?;
            same(&comparison.plan, &case.state.run.plan)?;
            same(&comparison.subject, &case.state.run.subject)?;
            same(&comparison.model, &case.state.run.model)?;
            same(&comparison.implementation, &case.state.run.implementation)?;
            same(&comparison.generator, &case.state.run.generator)?;
            same(&comparison.fixtures, &case.state.run.fixtures)?;
            if !comparison.on_time {
                return Err(Refusal::Stale);
            }
            if let Some(seal) = &case.state.seal {
                same(seal, &comparison.sealed_observations)?;
            } else {
                return Err(Refusal::Unknown);
            }
            if comparison.comparator_cut.id.is_empty() {
                return Err(Refusal::Unknown);
            }
            let journal = evidence.current_journal.as_ref().ok_or(Refusal::Unknown)?;
            let unfenced = evidence.unfenced_journal.as_ref().ok_or(Refusal::Unknown)?;
            same(journal, unfenced)?;
            let manifest = case
                .state
                .generated_manifest
                .as_ref()
                .ok_or(Refusal::Unknown)?;
            let seal = case.state.seal.as_ref().ok_or(Refusal::Unknown)?;
            includes_all(
                &comparison.evidence,
                &[
                    &case.state.run.id,
                    &case.state.run.plan,
                    &case.state.run.subject,
                    &case.state.run.model,
                    &case.state.run.implementation,
                    &case.state.run.generator,
                    &case.state.run.fixtures,
                    manifest,
                    seal,
                ],
            )?;
            if !comparison.attributable_mismatches.is_empty() {
                same(&comparison.outcome, &Outcome::Failed)?;
                next.phase = Phase::Failed;
            } else if comparison.complete && comparison.outcome == Outcome::Passed {
                next.phase = Phase::Passed;
            } else if !comparison.complete && comparison.outcome == Outcome::Inconclusive {
                next.phase = Phase::Inconclusive;
            } else {
                return Err(Refusal::Conflict);
            }
            next.comparison = Some(comparison.clone());
            Ok(Decision::new("M76-T10-T12-record-comparison", next)
                .cite(original)
                .cite(journal))
        }
        (Phase::Passed | Phase::Failed | Phase::Inconclusive, Event::RecordResult(original)) => {
            let result = evidence.result_ready.as_ref().ok_or(Refusal::Unknown)?;
            same(&result.fact, original)?;
            same(&result.fact.issuer, &original.issuer)?;
            if result.source_adapter.issuer != original.issuer {
                return Err(Refusal::Authority);
            }
            same(result.fact_key.as_str(), "m76.result_ready")?;
            run_record(&case.state, &result.run)?;
            same(&result.plan, &case.state.run.plan)?;
            same(&result.subject, &case.state.run.subject)?;
            same(&result.expected_revision, &case.revision)?;
            includes_all(
                &result.evidence,
                &[
                    &case.state.run.id,
                    &case.state.run.plan,
                    &case.state.run.subject,
                    &result.custody,
                ],
            )?;
            let expected = match case.state.phase {
                Phase::Passed => Outcome::Passed,
                Phase::Failed => Outcome::Failed,
                Phase::Inconclusive => Outcome::Inconclusive,
                _ => return Err(Refusal::NoMove),
            };
            same(&result.outcome, &expected)?;
            let comparison = case
                .state
                .comparison
                .as_ref()
                .map(|value| value.record.clone());
            if expected != Outcome::Inconclusive && comparison.is_none() {
                return Err(Refusal::Unknown);
            }
            if let Some(comparison) = &comparison {
                includes_all(&result.evidence, &[comparison])?;
            }
            next.phase = Phase::Recorded;
            next.result = Some(result.clone());
            Ok(Decision::new("M76-T16-record-result", next)
                .effect(Effect::RecordE319 {
                    result: result.clone(),
                    comparison,
                })
                .emit("E319")
                .cite(original)
                .cite(&result.custody))
        }
        (Phase::Recorded, _) => Err(Refusal::NoMove),
        _ => Err(Refusal::NoMove),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    fn record(issuer: &str, id: &str) -> Record {
        Record {
            issuer: issuer.into(),
            id: id.into(),
            revision: "r1".into(),
        }
    }

    fn run() -> Run {
        Run {
            id: record("dev-team/M76", "run-1"),
            plan: record("quoin/M70", "plan-1"),
            subject: record("dev-team", "subject-1"),
            model: record("dev-team", "model-1"),
            implementation: record("dev-team", "source-1"),
            generator: record("dev-team", "generator-1"),
            suite: record("dev-team/suite", "suite-1"),
            fixtures: record("dev-team/suite", "fixtures-1"),
            deadline: record("dev-team/suite", "deadline-1"),
        }
    }

    fn state(phase: Phase) -> State {
        State {
            phase,
            run: run(),
            prepared: None,
            generated_manifest: None,
            generated_cases: BTreeSet::new(),
            start: None,
            observations: BTreeMap::new(),
            seal: None,
            comparison: None,
            result: None,
            e319: None,
        }
    }

    fn input(event: Event) -> Input<Event> {
        let record = match &event {
            Event::BindPreparation(record)
            | Event::BindExecutionStart(record)
            | Event::SealObservations(record)
            | Event::Compare(record)
            | Event::RecordResult(record) => record,
            Event::RetainObservation { original, .. } => original,
        };
        Input {
            occurrence: crate::Occurrence {
                issuer: record.issuer.clone(),
                id: record.id.clone(),
            },
            subject: "run-1".into(),
            revision: "r1".into(),
            version: 1,
            body: event,
        }
    }

    #[test]
    #[trace("FR-1630-AC-2")]
    fn observation_event_kind_must_match_the_typed_m75_original() {
        let original = record("ix-runtime/M75", "observation-1");
        let case_id = record("dev-team/M76", "case-1");
        let mut current = state(Phase::Executing);
        current.generated_cases.insert(case_id.clone());
        let proof = Evidence {
            observations: BTreeMap::from([(
                case_id.clone(),
                Observation {
                    kind: ObservationKind::E306,
                    original: original.clone(),
                    case: case_id,
                    run: current.run.id.clone(),
                },
            )]),
            ..Evidence::default()
        };
        let request = input(Event::RetainObservation {
            original,
            kind: ObservationKind::E305,
        });
        assert_eq!(
            select(
                &Case {
                    subject: "run-1".into(),
                    revision: "r1".into(),
                    state: current
                },
                &request,
                &proof
            ),
            Err(Refusal::Scope)
        );
    }

    #[test]
    #[trace("FR-1630-AC-5")]
    fn result_ready_requires_the_bound_source_adapter_issuer() {
        let mut current = state(Phase::Passed);
        let comparison = record("dev-team/suite", "comparison-1");
        current.comparison = Some(Comparison {
            record: comparison,
            run: current.run.id.clone(),
            plan: current.run.plan.clone(),
            subject: current.run.subject.clone(),
            model: current.run.model.clone(),
            implementation: current.run.implementation.clone(),
            generator: current.run.generator.clone(),
            fixtures: current.run.fixtures.clone(),
            sealed_observations: record("dev-team/suite", "seal-1"),
            comparator_cut: record("dev-team/suite", "cut-1"),
            outcome: Outcome::Passed,
            on_time: true,
            complete: true,
            attributable_mismatches: BTreeSet::new(),
            evidence: BTreeSet::new(),
        });
        let ready = record("source-adapter/fixtures", "result-ready-1");
        let proof = Evidence {
            result_ready: Some(ResultRecord {
                fact: ready.clone(),
                fact_key: "m76.result_ready".into(),
                source_adapter: record("different-adapter", "adapter-1"),
                run: current.run.id.clone(),
                plan: current.run.plan.clone(),
                subject: current.run.subject.clone(),
                expected_revision: "r1".into(),
                outcome: Outcome::Passed,
                limits: BTreeSet::new(),
                custody: record("source-adapter/fixtures", "cleanup-1"),
                evidence: BTreeSet::from([
                    current.run.id.clone(),
                    current.run.plan.clone(),
                    current.run.subject.clone(),
                    record("source-adapter/fixtures", "cleanup-1"),
                    current.comparison.as_ref().unwrap().record.clone(),
                ]),
            }),
            ..Evidence::default()
        };
        let request = input(Event::RecordResult(ready));
        assert_eq!(
            select(
                &Case {
                    subject: "run-1".into(),
                    revision: "r1".into(),
                    state: current
                },
                &request,
                &proof
            ),
            Err(Refusal::Authority)
        );
    }
}
