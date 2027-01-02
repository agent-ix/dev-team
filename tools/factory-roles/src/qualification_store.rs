//! Durable M76 run receipts and owner-read composition.

use std::path::Path;

use ix_flow::{runner::Runner, workflow::QualificationReadRequest};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::{
    Admission, Case, Delivery, Input, Occurrence, Owner, Persisted, Receipt, Refusal,
    qualification::{
        self, AdmissionEvent, AdmissionEvidence, Effect, Event, Evidence, State, WorkflowBinding,
        with_flow_qualification_readback,
    },
};

/// Trusted sources that qualify Quoin, M75, comparator, and supervisor evidence.
/// Implementations must read those owners, never accept their conclusions from request JSON.
pub trait QualificationSources {
    /// Qualify the original E281 and one authoritative supervisor cut.
    fn admission(&mut self, input: &Input<AdmissionEvent>) -> Result<AdmissionEvidence, Refusal>;

    /// Read the non-Flow owner evidence for the exact M76 event and state.
    fn evidence(&mut self, input: &Input<Event>, state: &State) -> Result<Evidence, Refusal>;
}

/// Trusted owner context for one M71/M72 read. The implementation derives this
/// from the admitted M76 run and its authenticated owner evidence.
pub trait QualificationWorkflowContext {
    /// Return the exact Flow originals and binding selected for this M76 cut.
    fn request(
        &mut self,
        input: &Input<Event>,
        state: &State,
    ) -> Result<Option<(QualificationReadRequest, WorkflowBinding)>, Refusal>;
}

/// Production M76 evidence composition: source-owner facts plus Flow's real
/// token-free callback. The callback completes before the M76 writer commits.
pub struct FlowQualificationSources<S, C> {
    runner: Runner,
    sources: S,
    workflow: C,
}

impl<S, C> FlowQualificationSources<S, C> {
    /// Construct the owner caller over an already configured Flow Runner.
    pub fn new(runner: Runner, sources: S, workflow: C) -> Self {
        Self {
            runner,
            sources,
            workflow,
        }
    }
}

impl<S: QualificationSources, C: QualificationWorkflowContext> QualificationSources
    for FlowQualificationSources<S, C>
{
    fn admission(&mut self, input: &Input<AdmissionEvent>) -> Result<AdmissionEvidence, Refusal> {
        self.sources.admission(input)
    }

    fn evidence(&mut self, input: &Input<Event>, state: &State) -> Result<Evidence, Refusal> {
        let mut evidence = self.sources.evidence(input, state)?;
        // Workflow qualification can only be minted by the Flow callback below.
        evidence.workflow = None;
        let Some((request, expected)) = self.workflow.request(input, state)? else {
            if matches!(input.body, Event::RecordResult(_)) {
                return Err(Refusal::Unknown);
            }
            return Ok(evidence);
        };
        let verified = with_flow_qualification_readback(&self.runner, &request, &(), &expected, Ok)
            .map_err(|_| Refusal::Unknown)??;
        evidence.workflow = Some(verified);
        Ok(evidence)
    }
}

/// Persistent M76 run owner. SQLite serializes first-record, revision compare,
/// state, original receipt, and E319 intent in one transaction.
pub struct QualificationJournal<S> {
    connection: Connection,
    sources: S,
}

impl<S: QualificationSources> QualificationJournal<S> {
    /// Open the durable M76 owner database with full synchronous commits.
    pub fn open(path: impl AsRef<Path>, sources: S) -> Result<Self, Refusal> {
        let connection = Connection::open(path).map_err(|_| Refusal::Unknown)?;
        connection
            .execute_batch(
                "PRAGMA journal_mode=WAL;
                 PRAGMA synchronous=FULL;
                 PRAGMA foreign_keys=ON;
                 CREATE TABLE IF NOT EXISTS m76_runs (
                   subject TEXT PRIMARY KEY NOT NULL,
                   revision TEXT NOT NULL,
                   sequence INTEGER NOT NULL,
                   state_json TEXT NOT NULL
                 );
                 CREATE TABLE IF NOT EXISTS m76_receipts (
                   kind TEXT NOT NULL CHECK(kind IN ('event','admission')),
                   issuer TEXT NOT NULL,
                   occurrence_id TEXT NOT NULL,
                   subject TEXT NOT NULL,
                   receipt_json TEXT NOT NULL,
                   PRIMARY KEY (kind, issuer, occurrence_id)
                 );
                 CREATE TABLE IF NOT EXISTS m76_effect_intents (
                   kind TEXT NOT NULL,
                   issuer TEXT NOT NULL,
                   occurrence_id TEXT NOT NULL,
                   effect_index INTEGER NOT NULL,
                   effect_json TEXT NOT NULL,
                   status TEXT NOT NULL CHECK(status IN ('pending','attempted','settled')),
                   dispatch_receipt TEXT,
                   PRIMARY KEY (kind, issuer, occurrence_id, effect_index),
                   FOREIGN KEY (kind, issuer, occurrence_id)
                     REFERENCES m76_receipts(kind, issuer, occurrence_id)
                 );",
            )
            .map_err(|_| Refusal::Unknown)?;
        Ok(Self {
            connection,
            sources,
        })
    }

    /// Read the current durable run state for a stable M76 subject.
    pub fn case(&self, subject: &str) -> Result<Option<Case<State>>, Refusal> {
        let row = self
            .connection
            .query_row(
                "SELECT revision, state_json FROM m76_runs WHERE subject=?1",
                [subject],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        row.map(|(revision, json)| {
            Ok(Case {
                subject: subject.to_owned(),
                revision,
                state: serde_json::from_str(&json).map_err(|_| Refusal::Unknown)?,
            })
        })
        .transpose()
    }

    /// Admit an M76 run through the configured Quoin and supervisor readers.
    /// The submitted run is a proposal until those owner reads qualify it.
    pub fn admit(
        &mut self,
        input: &Input<AdmissionEvent>,
    ) -> Result<Delivery<State, Effect>, Refusal> {
        qualification::admit_run(self, input)
    }

    /// Apply an original event to an already admitted run. The caller supplies
    /// the run identity and source occurrence; this owner obtains the current
    /// M76 revision itself and rejects identities absent from its durable state.
    pub fn handle_current(
        &mut self,
        run: &crate::Record,
        occurrence: Occurrence,
        version: u32,
        body: Event,
    ) -> Result<Delivery<State, Effect>, Refusal> {
        let case = self.case(&run.id)?.ok_or(Refusal::Unknown)?;
        if case.state.run.id != *run {
            return Err(Refusal::Conflict);
        }
        let revision = match <Self as Owner<Event, State, Effect, Evidence>>::original(
            self,
            &case.subject,
            &occurrence,
        )? {
            Some(original) => original.original.revision,
            None => case.revision,
        };
        let input = Input {
            occurrence,
            subject: case.subject,
            revision,
            version,
            body,
        };
        qualification::handle(self, &input)
    }

    fn receipt<E, R, F>(
        &self,
        kind: &str,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<E, R, F>>, Refusal>
    where
        E: serde::de::DeserializeOwned,
        R: serde::de::DeserializeOwned,
        F: serde::de::DeserializeOwned,
    {
        let json = self
            .connection
            .query_row(
                "SELECT subject, receipt_json FROM m76_receipts
                 WHERE kind=?1 AND issuer=?2 AND occurrence_id=?3",
                params![kind, occurrence.issuer, occurrence.id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        let Some((stored_subject, json)) = json else {
            return Ok(None);
        };
        if stored_subject != subject {
            return Err(Refusal::Conflict);
        }
        serde_json::from_str(&json)
            .map(Some)
            .map_err(|_| Refusal::Unknown)
    }

    fn commit<E, R, F>(
        &mut self,
        receipt: Receipt<E, R, F>,
        kind: &str,
        expected_revision: Option<&str>,
        next_state: Option<State>,
    ) -> Result<Persisted<E, R, F>, Refusal>
    where
        E: Clone + Eq + serde::Serialize + serde::de::DeserializeOwned,
        R: serde::Serialize + serde::de::DeserializeOwned,
        F: Clone + serde::Serialize + serde::de::DeserializeOwned,
    {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Refusal::Unknown)?;
        let original = &receipt.original;
        let existing = tx
            .query_row(
                "SELECT subject, receipt_json FROM m76_receipts
                 WHERE kind=?1 AND issuer=?2 AND occurrence_id=?3",
                params![kind, original.occurrence.issuer, original.occurrence.id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        if let Some((stored_subject, json)) = existing {
            if stored_subject != original.subject {
                return Err(Refusal::Conflict);
            }
            let prior: Receipt<E, R, F> =
                serde_json::from_str(&json).map_err(|_| Refusal::Unknown)?;
            if prior.original != receipt.original {
                return Err(Refusal::Conflict);
            }
            tx.rollback().map_err(|_| Refusal::Unknown)?;
            return Ok(Persisted::Existing(prior));
        }

        let subject = &original.subject;
        if let Some(expected) = expected_revision {
            let row = tx
                .query_row(
                    "SELECT revision, sequence FROM m76_runs WHERE subject=?1",
                    [subject],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
                )
                .optional()
                .map_err(|_| Refusal::Unknown)?;
            let Some((current, sequence)) = row else {
                return Err(Refusal::Unknown);
            };
            if current != expected {
                return Err(Refusal::Stale);
            }
            if receipt.result.is_ok() {
                let state = next_state.as_ref().ok_or(Refusal::Unknown)?;
                let next_revision = format!("m76-local/{}", sequence + 1);
                let state_json = serde_json::to_string(state).map_err(|_| Refusal::Unknown)?;
                let changed = tx
                    .execute(
                        "UPDATE m76_runs SET revision=?1, sequence=sequence+1, state_json=?2
                         WHERE subject=?3 AND revision=?4",
                        params![next_revision, state_json, subject, expected],
                    )
                    .map_err(|_| Refusal::Unknown)?;
                if changed != 1 {
                    return Err(Refusal::Stale);
                }
            }
        } else if let Some(state) = next_state {
            let state_json = serde_json::to_string(&state).map_err(|_| Refusal::Unknown)?;
            tx.execute(
                "INSERT INTO m76_runs(subject, revision, sequence, state_json)
                 VALUES (?1, 'm76-local/0', 0, ?2)",
                params![subject, state_json],
            )
            .map_err(|_| Refusal::Conflict)?;
        }

        let receipt_json = serde_json::to_string(&receipt).map_err(|_| Refusal::Unknown)?;
        tx.execute(
            "INSERT INTO m76_receipts(kind, issuer, occurrence_id, subject, receipt_json)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                kind,
                original.occurrence.issuer,
                original.occurrence.id,
                subject,
                receipt_json
            ],
        )
        .map_err(|_| Refusal::Unknown)?;
        if let Ok(decision) = &receipt.result {
            for (index, effect) in decision.effects.iter().enumerate() {
                tx.execute(
                    "INSERT INTO m76_effect_intents(kind, issuer, occurrence_id, effect_index,
                     effect_json, status) VALUES (?1, ?2, ?3, ?4, ?5, 'pending')",
                    params![
                        kind,
                        original.occurrence.issuer,
                        original.occurrence.id,
                        i64::try_from(index).map_err(|_| Refusal::Unknown)?,
                        serde_json::to_string(effect).map_err(|_| Refusal::Unknown)?
                    ],
                )
                .map_err(|_| Refusal::Unknown)?;
            }
        }
        tx.commit().map_err(|_| Refusal::Unknown)?;
        Ok(Persisted::Inserted(receipt))
    }
}

impl<S: QualificationSources> Owner<Event, State, Effect, Evidence> for QualificationJournal<S> {
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<Event, State, Effect>>, Refusal> {
        self.receipt("event", subject, occurrence)
    }

    fn read(&mut self, input: &Input<Event>) -> Result<(Case<State>, Evidence), Refusal> {
        let case = self.case(&input.subject)?.ok_or(Refusal::Unknown)?;
        if case.revision != input.revision {
            return Err(Refusal::Stale);
        }
        let evidence = self.sources.evidence(input, &case.state)?;
        Ok((case, evidence))
    }

    fn persist(
        &mut self,
        receipt: Receipt<Event, State, Effect>,
    ) -> Result<Persisted<Event, State, Effect>, Refusal> {
        let expected = receipt.original.revision.clone();
        let state = receipt
            .result
            .as_ref()
            .ok()
            .map(|decision| decision.state.clone());
        self.commit(receipt, "event", Some(&expected), state)
    }
}

impl<S: QualificationSources> Admission<AdmissionEvent, State, Effect, AdmissionEvidence>
    for QualificationJournal<S>
{
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<AdmissionEvent, State, Effect>>, Refusal> {
        self.receipt("admission", subject, occurrence)
    }

    fn qualify(&mut self, input: &Input<AdmissionEvent>) -> Result<AdmissionEvidence, Refusal> {
        self.sources.admission(input)
    }

    fn insert(
        &mut self,
        receipt: Receipt<AdmissionEvent, State, Effect>,
    ) -> Result<Persisted<AdmissionEvent, State, Effect>, Refusal> {
        let state = receipt
            .result
            .as_ref()
            .ok()
            .map(|decision| decision.state.clone());
        self.commit(receipt, "admission", None, state)
    }
}

/// Production owner with no configured external evidence providers. It stores
/// exact refusals and conflicts while keeping unknown reads fail-closed.
#[derive(Clone, Copy, Debug, Default)]
pub struct HeldQualificationSources;

impl QualificationSources for HeldQualificationSources {
    fn admission(&mut self, _input: &Input<AdmissionEvent>) -> Result<AdmissionEvidence, Refusal> {
        Err(Refusal::Unknown)
    }

    fn evidence(&mut self, _input: &Input<Event>, _state: &State) -> Result<Evidence, Refusal> {
        Err(Refusal::Unknown)
    }
}

/// Run a production M76 event through the durable owner and its configured
/// source readers. The store owns original replay and the revision compare.
pub fn handle(
    owner: &mut impl Owner<Event, State, Effect, Evidence>,
    input: &Input<Event>,
) -> Result<crate::Delivery<State, Effect>, Refusal> {
    qualification::handle(owner, input)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::{Decision, Record};
    use qualification::{WorkflowEvidence, WorkflowOriginalIdentity};

    fn record(id: &str) -> Record {
        Record {
            issuer: "dev-team/M76-test".into(),
            id: id.into(),
            revision: "1".into(),
        }
    }

    fn state() -> State {
        let run = qualification::Run {
            admission: record("e281"),
            id: record("run-1"),
            plan: record("plan-1"),
            subject: record("subject-1"),
            required_method: record("method-1"),
            participants: BTreeSet::from([record("participant-1")]),
            scope: BTreeSet::from([record("M76-T01")]),
            model: record("model-1"),
            implementation: record("implementation-1"),
            generator: record("generator-1"),
            suite: record("suite-1"),
            fixtures: record("fixtures-1"),
            deadline: record("deadline-1"),
            clock_policy: record("clock-policy-1"),
            supervisor_generation: record("supervisor-1"),
            start_tick: 1,
            deadline_tick: 100,
            comparison_wire_profile: qualification::ComparisonWireProfile::V1,
        };
        State {
            phase: qualification::Phase::Defined,
            run,
            prepared: None,
            generated_manifest: None,
            generated_cases: BTreeSet::new(),
            start: None,
            fixture_execution: None,
            observations: BTreeMap::new(),
            seal: None,
            comparison: None,
            result: None,
            e319: None,
        }
    }

    fn result_record(state: &State) -> qualification::ResultRecord {
        qualification::ResultRecord {
            fact: record("result-ready"),
            fact_key: "m76.result_ready".into(),
            source_adapter: record("source-adapter"),
            run: state.run.id.clone(),
            plan: state.run.plan.clone(),
            subject: state.run.subject.clone(),
            expected_revision: "m76-local/0".into(),
            outcome: qualification::Outcome::Passed,
            workflow: WorkflowEvidence {
                binding: WorkflowBinding {
                    run: "workflow-run-1".into(),
                    key: "m76-run-1".into(),
                    definition_hash: "definition-hash".into(),
                    invocation: "invocation-1".into(),
                    revision: "1".into(),
                    model_revision: "model-1".into(),
                },
                originals: BTreeSet::from([WorkflowOriginalIdentity {
                    record: Record {
                        issuer: "ix-flow/E284".into(),
                        id: "admission-1".into(),
                        revision: "1".into(),
                    },
                    event_kind: "E284".into(),
                    schema_version: "1".into(),
                    hash: "e284-hash".into(),
                    gate_id: None,
                    generation: None,
                    reservation_issuer: None,
                    reservation_id: None,
                }]),
                accounting: BTreeSet::new(),
                no_phase_commits: BTreeSet::new(),
            },
            limits: BTreeSet::new(),
            custody: qualification::CustodyDisposition::Cleaned {
                receipt: record("cleanup-receipt"),
                run: state.run.id.clone(),
                fixtures: state.run.fixtures.clone(),
                execution: record("fixture-execution"),
                custodian: record("custodian"),
            },
            evidence: BTreeSet::new(),
        }
    }

    #[test]
    fn empty_legacy_observation_object_remains_readable() {
        let state = state();
        let encoded = serde_json::to_string(&state).expect("serialize current M76 state");
        let legacy = encoded.replace("\"observations\":[]", "\"observations\":{}");
        assert_ne!(legacy, encoded);
        let decoded: State = serde_json::from_str(&legacy).expect("read legacy empty map");
        assert_eq!(decoded, state);
    }

    #[test]
    fn admission_receipt_and_initial_state_survive_owner_restart_once() {
        let directory = tempfile::tempdir().expect("temporary journal directory");
        let path = directory.path().join("m76.sqlite");
        let mut initial = state();
        let observation = Record {
            issuer: "ix-runtime/M75".into(),
            id: "observation-1".into(),
            revision: "1".into(),
        };
        initial.observations.insert(
            observation.clone(),
            qualification::Observation {
                kind: qualification::ObservationKind::E305,
                original: observation,
                case: record("case-1"),
                run: initial.run.id.clone(),
            },
        );
        let input = Input {
            occurrence: Occurrence {
                issuer: initial.run.admission.issuer.clone(),
                id: initial.run.admission.id.clone(),
            },
            subject: initial.run.id.id.clone(),
            revision: initial.run.id.revision.clone(),
            version: 1,
            body: AdmissionEvent {
                run: initial.run.clone(),
            },
        };
        let receipt = Receipt {
            original: input.clone(),
            result: Ok(Decision {
                row: "M76-T01-admit-run".into(),
                state: initial.clone(),
                effects: Vec::<Effect>::new(),
                emits: Vec::new(),
                evidence: vec![initial.run.admission.clone()],
                refusal: None,
            }),
        };
        {
            let mut journal = QualificationJournal::open(&path, HeldQualificationSources)
                .expect("open M76 journal");
            let stored = <QualificationJournal<_> as Admission<
                AdmissionEvent,
                State,
                Effect,
                AdmissionEvidence,
            >>::insert(&mut journal, receipt.clone())
            .expect("persist original admission");
            assert_eq!(stored, Persisted::Inserted(receipt.clone()));

            let result = result_record(&initial);
            let event_input = Input {
                occurrence: Occurrence {
                    issuer: result.fact.issuer.clone(),
                    id: result.fact.id.clone(),
                },
                subject: initial.run.id.id.clone(),
                revision: "m76-local/0".into(),
                version: 1,
                body: Event::RecordResult(result.fact.clone()),
            };
            let mut recorded = initial.clone();
            recorded.phase = qualification::Phase::Recorded;
            recorded.result = Some(result.clone());
            let event_receipt = Receipt {
                original: event_input,
                result: Ok(Decision {
                    row: "M76-T16-record-passed".into(),
                    state: recorded,
                    effects: vec![Effect::RecordE319 {
                        result,
                        comparison: None,
                    }],
                    emits: vec!["E319".into()],
                    evidence: Vec::new(),
                    refusal: None,
                }),
            };
            assert!(matches!(
                <QualificationJournal<_> as Owner<Event, State, Effect, Evidence>>::persist(
                    &mut journal,
                    event_receipt,
                )
                .expect("persist T16 and E319 intent"),
                Persisted::Inserted(_)
            ));
        }
        let mut journal = QualificationJournal::open(&path, HeldQualificationSources)
            .expect("reopen M76 journal");
        let current = journal.case("run-1").expect("read case").unwrap();
        assert_eq!(current.state.phase, qualification::Phase::Recorded);
        assert_eq!(current.state.observations, initial.observations);
        assert_eq!(current.revision, "m76-local/1");
        let original = <QualificationJournal<_> as Admission<
            AdmissionEvent,
            State,
            Effect,
            AdmissionEvidence,
        >>::original(&mut journal, "run-1", &input.occurrence)
        .expect("read original admission");
        assert_eq!(original, Some(receipt));
        let occurrence = Occurrence {
            issuer: "dev-team/M76-test".into(),
            id: "result-ready".into(),
        };
        assert!(matches!(
            journal
                .handle_current(
                    &current.state.run.id,
                    occurrence.clone(),
                    1,
                    Event::RecordResult(record("result-ready")),
                )
                .expect("exact T16 replay after restart"),
            Delivery::Replayed(_)
        ));
        assert_eq!(
            journal
                .connection
                .query_row("SELECT COUNT(*) FROM m76_effect_intents", [], |row| {
                    row.get::<_, i64>(0)
                })
                .expect("count durable E319 intents"),
            1
        );
        let mut changed_record = record("result-ready");
        changed_record.revision = "2".into();
        assert_eq!(
            journal.handle_current(
                &current.state.run.id,
                occurrence,
                1,
                Event::RecordResult(changed_record),
            ),
            Err(Refusal::Conflict)
        );
    }
}
