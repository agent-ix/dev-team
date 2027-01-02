//! M76's dev-team-owned qualification record transitions.
//!
//! Inputs are issuer-qualified references resolved by the owner's protected
//! read. This module does not construct Runtime, Quoin, or source-adapter facts.

use std::collections::{BTreeMap, BTreeSet};

use ix_flow::{
    runner::Runner,
    workflow::{
        QualificationDecision, QualificationNoPhaseCommit, QualificationReadCut,
        QualificationReadRequest, QualificationReadback, QualificationReceipt,
    },
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::{
    Admission, Case, Decision, Delivery, Input, Owner, Record, Refusal, admit, receive, same,
};

/// Protected M76 lifecycle phase.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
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
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// The exact Quoin E281 that admitted this M76 run.
    pub admission: Record,
    pub id: Record,
    pub plan: Record,
    pub subject: Record,
    pub required_method: Record,
    /// Exact participants and machine-row scope accepted by E281.
    pub participants: BTreeSet<Record>,
    pub scope: BTreeSet<Record>,
    pub model: Record,
    pub implementation: Record,
    pub generator: Record,
    pub suite: Record,
    pub fixtures: Record,
    pub deadline: Record,
    pub clock_policy: Record,
    pub supervisor_generation: Record,
    pub start_tick: u64,
    pub deadline_tick: u64,
    pub comparison_wire_profile: ComparisonWireProfile,
}

/// E281-qualified inputs for creating one new M76 run.
///
/// The occurrence in `Input` is the original Quoin E281. The run identity and
/// its pins are a proposal until the protected admission port authenticates
/// the source agreement and supervisor cut below.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdmissionEvent {
    pub run: Run,
}

/// Supervisor evidence read and qualified with the original E281 admission.
///
/// `unfenced_read` is an owner-issued receipt for the same journal head. A
/// missing fence cannot be inferred from an absent event or an empty journal.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SupervisorAdmission {
    pub run: Record,
    pub generation: Record,
    pub clock_policy: Record,
    pub deadline: Record,
    pub start_tick: u64,
    pub now_tick: u64,
    pub deadline_tick: u64,
    pub journal: Record,
    /// The owner-verified no-fence read explicitly names this journal head.
    pub unfenced_head: Record,
    pub unfenced_read: Record,
}

/// Authenticated E281 and supervisor cut returned by the protected M76 owner.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdmissionEvidence {
    pub e281: Record,
    pub plan: Record,
    pub subject: Record,
    pub required_method: Record,
    pub participants: BTreeSet<Record>,
    pub scope: BTreeSet<Record>,
    pub model: Record,
    pub implementation: Record,
    pub generator: Record,
    pub suite: Record,
    pub fixtures: Record,
    /// Suite-owned comparison wire profile qualified by the E281 read.
    pub comparison_wire_profile: ComparisonWireProfile,
    pub supervisor: SupervisorAdmission,
}

/// The two published E318 payload versions pinned by the run.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonWireProfile {
    V1,
    V2,
}

impl ComparisonWireProfile {
    fn version(self) -> u32 {
        match self {
            Self::V1 => 1,
            Self::V2 => 2,
        }
    }
}

/// Qualified original E316 preparation joined to the run's exact pinned inputs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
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
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionStart {
    pub original: Record,
    pub run: Record,
    pub preparation: Record,
    pub fixtures: Record,
    pub fixture_execution: Record,
    pub case_count: u64,
}

/// Original owner event to qualify. Payloads remain those of their declared
/// owner; this enum selects the M76 transition and carries only its occurrence.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    tag = "event",
    content = "data",
    rename_all = "snake_case"
)]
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
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub phase: Phase,
    pub run: Run,
    pub prepared: Option<Record>,
    pub generated_manifest: Option<Record>,
    pub generated_cases: BTreeSet<Record>,
    pub start: Option<Record>,
    pub fixture_execution: Option<Record>,
    /// Every original event is retained under its own issuer-qualified identity.
    #[serde(with = "record_key_map")]
    pub observations: BTreeMap<Record, Observation>,
    pub seal: Option<Record>,
    pub comparison: Option<Comparison>,
    pub result: Option<ResultRecord>,
    pub e319: Option<Record>,
}

/// JSON object keys cannot represent structured issuer-qualified `Record`s.
/// Persist this owner map as an ordered pair sequence and reject duplicate keys.
mod record_key_map {
    use std::collections::BTreeMap;

    use serde::{
        Deserializer, Serializer,
        de::{Error, IgnoredAny, MapAccess, SeqAccess, Visitor},
        ser::SerializeSeq,
    };
    use std::fmt;

    use crate::Record;

    use super::Observation;

    pub fn serialize<S>(
        observations: &BTreeMap<Record, Observation>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut sequence = serializer.serialize_seq(Some(observations.len()))?;
        for (record, observation) in observations {
            sequence.serialize_element(&(record, observation))?;
        }
        sequence.end()
    }

    struct ObservationsVisitor;

    impl<'de> Visitor<'de> for ObservationsVisitor {
        type Value = BTreeMap<Record, Observation>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an M76 observation pair sequence or legacy empty object")
        }

        fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let mut observations = BTreeMap::new();
            while let Some((record, observation)) = sequence.next_element()? {
                if observations.insert(record, observation).is_some() {
                    return Err(A::Error::custom("duplicate M76 observation identity"));
                }
            }
            Ok(observations)
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: MapAccess<'de>,
        {
            if map.next_key::<IgnoredAny>()?.is_some() {
                return Err(A::Error::custom(
                    "legacy M76 observation object must be empty",
                ));
            }
            Ok(BTreeMap::new())
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<BTreeMap<Record, Observation>, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(ObservationsVisitor)
    }
}

/// Comparator's original classified outcome, after its typed E318/cut has
/// been authenticated by the owner reader.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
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
    pub limits: BTreeSet<Record>,
    pub missed_negative_controls: BTreeSet<Record>,
    pub evidence: BTreeSet<Record>,
}

/// One authenticated M75 original linked to its generated case.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub kind: ObservationKind,
    pub original: Record,
    pub case: Record,
    pub run: Record,
}

/// Original E317 and complete case disposition at its compare revision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObservationSeal {
    pub original: Record,
    pub run: Record,
    pub observations: BTreeMap<Record, Observation>,
    pub not_run: BTreeMap<Record, Record>,
    pub cases: BTreeSet<Record>,
}

/// M75 originals consumed by M76-T07/T08.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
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
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    Failed,
    Inconclusive,
}

/// Original result-ready fact and settled custody references from E001.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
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
    /// Exact M71/M72 source cut captured through Flow's owner-fenced reader.
    pub workflow: WorkflowEvidence,
    pub limits: BTreeSet<Record>,
    pub custody: CustodyDisposition,
    pub evidence: BTreeSet<Record>,
}

/// Exact settled fixture disposition read back from the owning adapter.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, tag = "disposition", rename_all = "snake_case")]
pub enum CustodyDisposition {
    Cleaned {
        receipt: Record,
        run: Record,
        fixtures: Record,
        execution: Record,
        custodian: Record,
    },
    Transferred {
        receipt: Record,
        run: Record,
        fixtures: Record,
        execution: Record,
        custodian: Record,
        authority: Record,
    },
}

impl CustodyDisposition {
    fn receipt(&self) -> &Record {
        match self {
            Self::Cleaned { receipt, .. } | Self::Transferred { receipt, .. } => receipt,
        }
    }

    fn bind(&self, run: &Run, execution: &Record) -> Result<(), Refusal> {
        let (custody_run, fixtures, original_execution) = match self {
            Self::Cleaned {
                run,
                fixtures,
                execution,
                ..
            }
            | Self::Transferred {
                run,
                fixtures,
                execution,
                ..
            } => (run, fixtures, execution),
        };
        same(custody_run, &run.id)?;
        same(fixtures, &run.fixtures)?;
        same(original_execution, execution)
    }

    fn evidence_refs(&self) -> Vec<&Record> {
        match self {
            Self::Cleaned {
                receipt, custodian, ..
            } => vec![receipt, custodian],
            Self::Transferred {
                receipt,
                custodian,
                authority,
                ..
            } => vec![receipt, custodian, authority],
        }
    }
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
    /// M71/M72 originals qualified inside Flow's protected read callback.
    pub workflow: Option<WorkflowEvidence>,
}

/// The M71/M72 context M76 expects from an authenticated Flow read.
///
/// This is an internal comparison key, not a wire type. Flow owns its public
/// projection and the adapter must supply these values from that owner cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowBinding {
    pub run: String,
    pub key: String,
    pub definition_hash: String,
    pub invocation: String,
    pub revision: String,
    pub model_revision: String,
}

/// Event identity exposed through Flow's authenticated qualification reader.
///
/// The interface deliberately has no payload or token accessor. The concrete
/// Flow projection remains owned and defined by ix-flow.
pub(crate) trait WorkflowOriginal {
    fn id(&self) -> &str;
    fn kind(&self) -> &str;
    fn event_kind(&self) -> &str;
    fn schema_version(&self) -> &str;
    fn issuer(&self) -> &str;
    fn hash(&self) -> &str;
    fn producer(&self) -> &str;
    fn producer_identity(&self) -> &str;
    fn subject(&self) -> &str;
    fn subject_id(&self) -> &str;
    fn subject_revision(&self) -> u64;
    fn run(&self) -> &str;
    fn definition_hash(&self) -> &str;
    fn model_revision(&self) -> &str;
    fn invocation(&self) -> &str;
    fn correlation(&self) -> &str;
    fn gate(&self) -> Option<(&str, u64)>;
    fn reservation(&self) -> Option<&str>;
    fn reservation_issuer(&self) -> Option<&str>;
    fn decision(&self) -> &str;
}

/// Owner-verified proof that the same Flow cut has no E285 for a deferred E286.
pub(crate) trait WorkflowNoAdvance {
    fn run(&self) -> &str;
    fn gate_id(&self) -> &str;
    fn generation(&self) -> u64;
    fn deferred_event_id(&self) -> &str;
    fn reservation(&self) -> &str;
    fn ledger_head(&self) -> &str;
}

/// Read-only semantic port for Flow's protected qualification callback.
///
/// Implementations must be created inside Flow's owner fence and expose only
/// its safe owned projection. This trait is a dev-team call boundary, not an
/// alternate Flow ABI or storage adapter.
pub(crate) trait WorkflowQualificationRead {
    fn consumer_is_qualification(&self) -> bool;
    fn read_token(&self) -> bool;
    fn requested(&self) -> &WorkflowBinding;
    fn admitted(&self) -> &WorkflowBinding;
    fn admission(&self) -> &dyn WorkflowOriginal;
    fn original_count(&self) -> usize;
    fn original(&self, index: usize) -> Option<&dyn WorkflowOriginal>;
    fn no_advance_count(&self) -> usize;
    fn no_advance(&self, index: usize) -> Option<&dyn WorkflowNoAdvance>;
}

/// Concrete view of Flow's owner-fenced M76 read callback.
///
/// The request, admission, event receipts and negative proofs come from the
/// pinned ix-flow public projection; this adapter does not decode envelopes or
/// query Flow storage independently.
struct FlowQualificationRead<'a> {
    cut: &'a QualificationReadCut,
    readback: &'a QualificationReadback,
    requested: WorkflowBinding,
    admitted: WorkflowBinding,
}

impl WorkflowQualificationRead for FlowQualificationRead<'_> {
    fn consumer_is_qualification(&self) -> bool {
        matches!(
            self.cut.consumer,
            ix_flow::workflow::Consumer::Qualification
        )
    }

    fn read_token(&self) -> bool {
        self.cut.read_token
    }

    fn requested(&self) -> &WorkflowBinding {
        &self.requested
    }

    fn admitted(&self) -> &WorkflowBinding {
        &self.admitted
    }

    fn admission(&self) -> &dyn WorkflowOriginal {
        &self.readback.admission
    }

    fn original_count(&self) -> usize {
        self.readback.receipts.len()
    }

    fn original(&self, index: usize) -> Option<&dyn WorkflowOriginal> {
        self.readback
            .receipts
            .get(index)
            .map(|receipt| receipt as &dyn WorkflowOriginal)
    }

    fn no_advance_count(&self) -> usize {
        self.readback.no_phase_commits.len()
    }

    fn no_advance(&self, index: usize) -> Option<&dyn WorkflowNoAdvance> {
        self.readback
            .no_phase_commits
            .get(index)
            .map(|proof| proof as &dyn WorkflowNoAdvance)
    }
}

impl WorkflowOriginal for QualificationReceipt {
    fn id(&self) -> &str {
        &self.event.reference
    }
    fn kind(&self) -> &str {
        &self.kind
    }
    fn event_kind(&self) -> &str {
        &self.event_kind
    }
    fn schema_version(&self) -> &str {
        &self.schema_version
    }
    fn issuer(&self) -> &str {
        &self.event.authority
    }
    fn hash(&self) -> &str {
        &self.hash
    }
    fn producer(&self) -> &str {
        &self.producer
    }
    fn producer_identity(&self) -> &str {
        &self.producer_identity.id
    }
    fn subject(&self) -> &str {
        &self.subject_kind
    }
    fn subject_id(&self) -> &str {
        &self.subject_id
    }
    fn subject_revision(&self) -> u64 {
        self.subject_revision
    }
    fn run(&self) -> &str {
        &self.run
    }
    fn definition_hash(&self) -> &str {
        &self.definition_hash
    }
    fn model_revision(&self) -> &str {
        &self.model_revision
    }
    fn invocation(&self) -> &str {
        &self.invocation
    }
    fn correlation(&self) -> &str {
        &self.correlation_id
    }
    fn gate(&self) -> Option<(&str, u64)> {
        self.gate
            .as_ref()
            .map(|gate| (gate.id.as_str(), gate.generation))
    }
    fn reservation(&self) -> Option<&str> {
        self.reservation
            .as_ref()
            .map(|reservation| reservation.reference.as_str())
    }
    fn reservation_issuer(&self) -> Option<&str> {
        self.reservation
            .as_ref()
            .map(|reservation| reservation.authority.as_str())
    }
    fn decision(&self) -> &str {
        match self.decision {
            QualificationDecision::Admission => "admission",
            QualificationDecision::Deferred => "deferred",
            QualificationDecision::HumanAcknowledged => "human_acknowledged",
            QualificationDecision::HumanRefused => "human_refused",
            QualificationDecision::AutomaticAcknowledgement => "automatic_acknowledgement",
            QualificationDecision::Expired => "expired",
            QualificationDecision::PhaseCommitted => "phase_committed",
            QualificationDecision::Cancelled => "cancelled",
        }
    }
}

impl WorkflowNoAdvance for QualificationNoPhaseCommit {
    fn run(&self) -> &str {
        &self.run
    }
    fn gate_id(&self) -> &str {
        &self.gate.id
    }
    fn generation(&self) -> u64 {
        self.gate.generation
    }
    fn deferred_event_id(&self) -> &str {
        &self.deferred.reference
    }
    fn reservation(&self) -> &str {
        &self.reservation.reference
    }
    fn ledger_head(&self) -> &str {
        &self.ledger_head
    }
}

fn flow_projection<'a>(
    cut: &'a QualificationReadCut,
    readback: &'a QualificationReadback,
) -> FlowQualificationRead<'a> {
    let admission = &readback.admission;
    FlowQualificationRead {
        cut,
        readback,
        requested: WorkflowBinding {
            run: cut.original.run.clone(),
            // The current read key is not the M71 invocation correlation in
            // E284. Flow authenticates the former; M76 binds the latter.
            key: admission.correlation_id.clone(),
            definition_hash: cut.definition_hash.clone(),
            invocation: cut.invocation.clone(),
            revision: cut.original.revision.to_string(),
            model_revision: admission.model_revision.clone(),
        },
        admitted: WorkflowBinding {
            run: admission.run.clone(),
            key: admission.correlation_id.clone(),
            definition_hash: admission.definition_hash.clone(),
            invocation: admission.invocation.clone(),
            revision: admission.subject_revision.to_string(),
            model_revision: admission.model_revision.clone(),
        },
    }
}

/// Authenticated Flow originals retained by the M76 consumer.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowEvidence {
    pub binding: WorkflowBinding,
    pub originals: BTreeSet<WorkflowOriginalIdentity>,
    pub accounting: BTreeSet<WorkflowAccountingIdentity>,
    pub no_phase_commits: BTreeSet<WorkflowNegativeIdentity>,
}

/// Exact M72 non-event accounting source and its M71 disposition, retained
/// without importing the source payload or treating an accounting row as an
/// M71/M72 event.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowAccountingIdentity {
    pub reservation_issuer: String,
    pub reservation_id: String,
    pub gate_id: String,
    pub generation: u64,
    pub gate_state: String,
    pub gate_revision: u64,
    pub source_row: String,
    pub source_id: String,
    pub release_id: Option<String>,
    pub disposition: WorkflowOriginalIdentity,
}

/// Stable replay key for one owner original; the payload itself stays private
/// to Flow and is never copied into M76.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowOriginalIdentity {
    pub record: Record,
    pub event_kind: String,
    pub schema_version: String,
    pub hash: String,
    pub gate_id: Option<String>,
    pub generation: Option<u64>,
    pub reservation_issuer: Option<String>,
    pub reservation_id: Option<String>,
}

/// Stable identity for Flow's owner-verified E286 negative receipt.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowNegativeIdentity {
    pub run: String,
    pub gate_id: String,
    pub generation: u64,
    pub deferred_event_id: String,
    pub reservation_id: String,
    pub ledger_head: String,
}

fn workflow_event_shape(event_kind: &str) -> Result<(&'static str, &'static str), Refusal> {
    match event_kind {
        "E284" => Ok(("workflow.created", "workflow_run")),
        "E285" => Ok(("phase.advanced", "workflow_run")),
        "E286" => Ok(("gate.deferred", "workflow_gate")),
        "E287" => Ok(("gate.acknowledged", "workflow_gate")),
        "E288" => Ok(("gate.auto_acked", "workflow_gate")),
        "E504" => Ok(("workflow.cancelled", "workflow_run")),
        "E507" => Ok(("gate.expired", "workflow_gate")),
        _ => Err(Refusal::Version),
    }
}

fn workflow_decision_matches(event_kind: &str, decision: &str) -> bool {
    match event_kind {
        "E284" => decision == "admission",
        "E285" => decision == "phase_committed",
        "E286" => decision == "deferred",
        "E287" => matches!(decision, "human_acknowledged" | "human_refused"),
        "E288" => decision == "automatic_acknowledgement",
        "E504" => decision == "cancelled",
        "E507" => decision == "expired",
        _ => false,
    }
}

fn same_workflow_context(
    expected: &WorkflowBinding,
    actual: &WorkflowBinding,
) -> Result<(), Refusal> {
    same(&expected.run, &actual.run)?;
    same(&expected.definition_hash, &actual.definition_hash)?;
    same(&expected.invocation, &actual.invocation)?;
    same(&expected.model_revision, &actual.model_revision)
}

/// Visit Flow's M71/M72 originals while Flow holds its owner fence, validating
/// the complete projection before passing its identities to the M76 consumer.
/// The visitor runs inside the fenced callback so the caller cannot turn the
/// read into a detached or stale qualification assertion.
#[implements("FR-1630-AC-2", "FR-1630-AC-5")]
pub fn with_flow_qualification_readback<T>(
    runner: &Runner,
    request: &QualificationReadRequest,
    query: &impl Sized,
    expected: &WorkflowBinding,
    visit: impl FnOnce(WorkflowEvidence) -> Result<T, Refusal>,
) -> ix_flow::error::Result<Result<T, Refusal>> {
    runner.with_qualification_readback(request, query, |cut, _reply, _query, readback| {
        let projection = flow_projection(cut, readback);
        qualify_workflow_readback(expected, &projection).and_then(|mut evidence| {
            if readback.accounting.len() != request.accounting_for.len() {
                return Err(Refusal::Unknown);
            }
            for (accounting, requested_reservation) in
                readback.accounting.iter().zip(&request.accounting_for)
            {
                if &accounting.reservation != requested_reservation
                    || accounting.gate.id.is_empty()
                    || accounting.gate.generation == 0
                    || accounting.source.record_id.is_empty()
                    || !matches!(
                        accounting.source.row.as_str(),
                        "M72-B18" | "M72-B20" | "M72-B21" | "M72-B23"
                    )
                {
                    return Err(Refusal::Scope);
                }
                let release_id = accounting.release.as_ref().map(|release| {
                    release.record_id.clone()
                });
                let disposition_reservation_id = accounting
                    .disposition
                    .reservation
                    .as_ref()
                    .map(|reservation| reservation.reference.clone());
                qualify_accounting_relation(
                    &accounting.source.row,
                    &accounting.reservation.authority,
                    &accounting.reservation.reference,
                    &accounting.gate.id,
                    accounting.gate.generation,
                    &accounting.disposition.event_kind,
                    accounting
                        .disposition
                        .reservation
                        .as_ref()
                        .map(|reservation| reservation.authority.as_str()),
                    disposition_reservation_id.as_deref(),
                    accounting
                        .disposition
                        .gate
                        .as_ref()
                        .map(|gate| (gate.id.as_str(), gate.generation)),
                    release_id.is_some(),
                )?;
                let gate_state = match accounting.gate_state {
                    ix_flow::workflow::QualificationAccountingGateState::Proposed => "proposed",
                    ix_flow::workflow::QualificationAccountingGateState::Open => "open",
                    ix_flow::workflow::QualificationAccountingGateState::Deferred => "deferred",
                    ix_flow::workflow::QualificationAccountingGateState::AwaitingAcknowledgement => "awaiting_acknowledgement",
                    ix_flow::workflow::QualificationAccountingGateState::Acknowledged => "acknowledged",
                    ix_flow::workflow::QualificationAccountingGateState::AutoAcknowledged => "auto_acknowledged",
                    ix_flow::workflow::QualificationAccountingGateState::Refused => "refused",
                    ix_flow::workflow::QualificationAccountingGateState::Expired => "expired",
                    ix_flow::workflow::QualificationAccountingGateState::Superseded => "superseded",
                };
                let inserted = evidence.accounting.insert(WorkflowAccountingIdentity {
                    reservation_issuer: accounting.reservation.authority.clone(),
                    reservation_id: accounting.reservation.reference.clone(),
                    gate_id: accounting.gate.id.clone(),
                    generation: accounting.gate.generation,
                    gate_state: gate_state.into(),
                    gate_revision: accounting.gate_revision,
                    source_row: accounting.source.row.clone(),
                    source_id: accounting.source.record_id.clone(),
                    release_id,
                    disposition: WorkflowOriginalIdentity {
                        record: Record {
                            issuer: accounting.disposition.event.authority.clone(),
                            id: accounting.disposition.event.reference.clone(),
                            revision: accounting.disposition.subject_revision.to_string(),
                        },
                        event_kind: accounting.disposition.event_kind.clone(),
                        schema_version: accounting.disposition.schema_version.clone(),
                        hash: accounting.disposition.hash.clone(),
                        gate_id: accounting
                            .disposition
                            .gate
                            .as_ref()
                            .map(|gate| gate.id.clone()),
                        generation: accounting
                            .disposition
                            .gate
                            .as_ref()
                            .map(|gate| gate.generation),
                        reservation_issuer: accounting
                            .disposition
                            .reservation
                            .as_ref()
                            .map(|reservation| reservation.authority.clone()),
                        reservation_id: disposition_reservation_id,
                    },
                });
                if !inserted {
                    return Err(Refusal::Conflict);
                }
            }
            visit(evidence)
        })
    })
}

#[implements("FR-1630-AC-2")]
fn qualify_accounting_relation(
    source_row: &str,
    accounting_reservation_issuer: &str,
    accounting_reservation: &str,
    accounting_gate_id: &str,
    accounting_generation: u64,
    disposition_kind: &str,
    disposition_reservation_issuer: Option<&str>,
    disposition_reservation: Option<&str>,
    disposition_gate: Option<(&str, u64)>,
    has_release: bool,
) -> Result<(), Refusal> {
    let displacement = matches!(source_row, "M72-B18" | "M72-B20");
    if !displacement && !matches!(source_row, "M72-B21" | "M72-B23") {
        return Err(Refusal::Version);
    }
    let expected_kind = if displacement { "E285" } else { "E504" };
    if disposition_kind != expected_kind
        || displacement != has_release
        || accounting_reservation_issuer != "ix-flow"
        || disposition_reservation_issuer != Some("ix-flow")
    {
        return Err(Refusal::Scope);
    }
    let reservation_and_generation_match = disposition_reservation.is_some_and(|reservation| {
        if displacement {
            let Some((gate_id, generation)) = disposition_gate else {
                return false;
            };
            let Some((run, _)) = accounting_gate_id.rsplit_once('/') else {
                return false;
            };
            reservation != accounting_reservation
                && generation > accounting_generation
                && gate_id == format!("{run}/{generation}")
        } else {
            disposition_gate.is_some_and(|(gate_id, generation)| {
                reservation == accounting_reservation
                    && gate_id == accounting_gate_id
                    && generation == accounting_generation
            })
        }
    });
    if !reservation_and_generation_match {
        return Err(Refusal::Scope);
    }
    Ok(())
}

/// Validate and retain original M71/M72 records without granting a Flow write.
#[implements("FR-1630-AC-2", "FR-1630-AC-5")]
pub(crate) fn qualify_workflow_readback(
    expected: &WorkflowBinding,
    read: &impl WorkflowQualificationRead,
) -> Result<WorkflowEvidence, Refusal> {
    if !read.consumer_is_qualification() || read.read_token() {
        return Err(Refusal::Authority);
    }
    same_workflow_context(expected, read.requested())?;
    same(expected, read.admitted())?;
    if expected.run.is_empty()
        || expected.key.is_empty()
        || expected.definition_hash.is_empty()
        || expected.invocation.is_empty()
        || expected.revision.is_empty()
        || expected.model_revision.is_empty()
    {
        return Err(Refusal::Unknown);
    }
    let mut originals = BTreeSet::new();
    let mut occurrence_ids = BTreeSet::new();
    let mut deferred = Vec::new();
    let mut no_phase_commits = BTreeSet::new();
    let mut explicit_admission = false;
    for index in 0..=read.original_count() {
        let event = if index == 0 {
            read.admission()
        } else {
            read.original(index - 1).ok_or(Refusal::Unknown)?
        };
        let (kind, subject) = workflow_event_shape(event.event_kind())?;
        if index == 0 && event.event_kind() != "E284" {
            return Err(Refusal::Scope);
        }
        same(event.kind(), kind)?;
        same(event.subject(), subject)?;
        if event.schema_version() != "1" {
            return Err(Refusal::Version);
        }
        if event.id().is_empty()
            || event.issuer() != "ix-flow"
            || event.hash().is_empty()
            || event.producer().is_empty()
            || event.producer_identity().is_empty()
        {
            return Err(Refusal::Unknown);
        }
        same(event.run(), &expected.run)?;
        same(event.definition_hash(), &expected.definition_hash)?;
        same(event.model_revision(), &expected.model_revision)?;
        same(event.invocation(), &expected.invocation)?;
        same(event.correlation(), &expected.key)?;
        if !workflow_decision_matches(event.event_kind(), event.decision()) {
            return Err(Refusal::Scope);
        }
        let gate = event.gate();
        if matches!(event.event_kind(), "E286" | "E287" | "E288" | "E507") {
            let Some((gate_id, generation)) = gate else {
                return Err(Refusal::Unknown);
            };
            if gate_id.is_empty() || generation == 0 {
                return Err(Refusal::Unknown);
            }
            same(event.subject_id(), gate_id)?;
        } else if matches!(event.event_kind(), "E285" | "E504") {
            let Some((gate_id, generation)) = gate else {
                return Err(Refusal::Unknown);
            };
            if gate_id.is_empty()
                || generation == 0
                || event.reservation().is_none()
                || event.reservation_issuer() != Some("ix-flow")
            {
                return Err(Refusal::Unknown);
            }
            same(event.subject_id(), &expected.run)?;
        } else if gate.is_some() {
            return Err(Refusal::Scope);
        } else {
            same(event.subject_id(), &expected.run)?;
        }
        let original = WorkflowOriginalIdentity {
            record: Record {
                issuer: event.issuer().to_owned(),
                id: event.id().to_owned(),
                revision: event.subject_revision().to_string(),
            },
            event_kind: event.event_kind().to_owned(),
            schema_version: event.schema_version().to_owned(),
            hash: event.hash().to_owned(),
            gate_id: event.gate().map(|(id, _)| id.to_owned()),
            generation: event.gate().map(|(_, generation)| generation),
            reservation_issuer: event.reservation_issuer().map(str::to_owned),
            reservation_id: event.reservation().map(str::to_owned),
        };
        if event.event_kind() == "E284" && index > 0 {
            if !explicit_admission
                && originals.contains(&original)
                && occurrence_ids.contains(&original.record.id)
            {
                explicit_admission = true;
                continue;
            }
            return Err(Refusal::Conflict);
        }
        if !occurrence_ids.insert(original.record.id.clone()) || !originals.insert(original.clone())
        {
            return Err(Refusal::Conflict);
        }
        match event.event_kind() {
            "E286" => deferred.push((event.id(), gate.ok_or(Refusal::Unknown)?)),
            _ => {}
        }
    }
    if read.no_advance_count() < deferred.len() {
        return Err(Refusal::Unknown);
    }
    if read.no_advance_count() > deferred.len() {
        return Err(Refusal::Conflict);
    }
    for (deferred_id, (deferred_gate, deferred_generation)) in deferred {
        let mut matching = None;
        for index in 0..read.no_advance_count() {
            let proof = read.no_advance(index).ok_or(Refusal::Unknown)?;
            if proof.deferred_event_id() == deferred_id {
                if matching.is_some() {
                    return Err(Refusal::Conflict);
                }
                matching = Some(proof);
            }
        }
        let absence = matching.ok_or(Refusal::Unknown)?;
        same(absence.run(), &expected.run)?;
        same(absence.gate_id(), deferred_gate)?;
        same(&absence.generation(), &deferred_generation)?;
        if absence.reservation().is_empty() || absence.ledger_head().is_empty() {
            return Err(Refusal::Unknown);
        }
        no_phase_commits.insert(WorkflowNegativeIdentity {
            run: absence.run().to_owned(),
            gate_id: absence.gate_id().to_owned(),
            generation: absence.generation(),
            deferred_event_id: absence.deferred_event_id().to_owned(),
            reservation_id: absence.reservation().to_owned(),
            ledger_head: absence.ledger_head().to_owned(),
        });
    }
    Ok(WorkflowEvidence {
        binding: expected.clone(),
        originals,
        accounting: BTreeSet::new(),
        no_phase_commits,
    })
}

/// Outputs committed with an M76 original receipt.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, tag = "effect", rename_all = "snake_case")]
pub enum Effect {
    /// E319 is allocated only in the same owner transaction that records the
    /// result and fixture disposition. The owner supplies its stable identity.
    RecordE319 {
        result: ResultRecord,
        comparison: Option<Record>,
    },
}

/// Admit one new M76 run from the original Quoin E281 through the protected
/// admission port. The port authenticates the source agreement and atomically
/// records the initial Defined state with the original occurrence.
#[implements("FR-1630-AC-1", "FR-1630-AC-2", "FR-1630-AC-5")]
pub fn admit_run(
    owner: &mut impl Admission<AdmissionEvent, State, Effect, AdmissionEvidence>,
    input: &Input<AdmissionEvent>,
) -> Result<Delivery<State, Effect>, Refusal> {
    let run = &input.body.run;
    same(&input.occurrence.issuer, &run.admission.issuer)?;
    same(&input.occurrence.id, &run.admission.id)?;
    admit(owner, input, select_admission)
}

fn select_admission(
    input: &Input<AdmissionEvent>,
    evidence: &AdmissionEvidence,
) -> Result<Decision<State, Effect>, Refusal> {
    let run = &input.body.run;
    if input.version != 1 {
        return Err(Refusal::Version);
    }
    same(input.subject.as_str(), run.id.id.as_str())?;
    same(input.revision.as_str(), run.id.revision.as_str())?;
    same(&run.id.issuer, &run.suite.issuer)?;
    let pinned = [
        &run.admission,
        &run.id,
        &run.plan,
        &run.subject,
        &run.required_method,
        &run.model,
        &run.implementation,
        &run.generator,
        &run.suite,
        &run.fixtures,
        &run.deadline,
        &run.clock_policy,
        &run.supervisor_generation,
    ];
    if pinned.iter().any(|record| !has_identity(record))
        || run.participants.is_empty()
        || run.participants.iter().any(|record| !has_identity(record))
        || run.scope.is_empty()
        || run.scope.iter().any(|record| !has_identity(record))
    {
        return Err(Refusal::Unknown);
    }
    same(&evidence.e281, &run.admission)?;
    same(&evidence.plan, &run.plan)?;
    same(&evidence.subject, &run.subject)?;
    same(&evidence.required_method, &run.required_method)?;
    same(&evidence.participants, &run.participants)?;
    same(&evidence.scope, &run.scope)?;
    same(&evidence.model, &run.model)?;
    same(&evidence.implementation, &run.implementation)?;
    same(&evidence.generator, &run.generator)?;
    same(&evidence.suite, &run.suite)?;
    same(&evidence.fixtures, &run.fixtures)?;
    same(
        &evidence.comparison_wire_profile,
        &run.comparison_wire_profile,
    )?;

    let supervisor = &evidence.supervisor;
    same(&supervisor.run, &run.id)?;
    same(&supervisor.generation, &run.supervisor_generation)?;
    same(&supervisor.clock_policy, &run.clock_policy)?;
    same(&supervisor.deadline, &run.deadline)?;
    same(&supervisor.deadline_tick, &run.deadline_tick)?;
    same(&supervisor.start_tick, &run.start_tick)?;
    same(&supervisor.unfenced_head, &supervisor.journal)?;
    if !has_identity(&supervisor.journal) || !has_identity(&supervisor.unfenced_read) {
        return Err(Refusal::Unknown);
    }
    same(&supervisor.journal.issuer, &run.suite.issuer)?;
    same(&supervisor.unfenced_read.issuer, &run.suite.issuer)?;
    if supervisor.start_tick >= supervisor.deadline_tick
        || supervisor.now_tick < supervisor.start_tick
        || supervisor.now_tick >= supervisor.deadline_tick
    {
        return Err(Refusal::Stale);
    }
    let state = State {
        phase: Phase::Defined,
        run: run.clone(),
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
    };
    Ok(Decision::new("M76-T01-admit-run", state).cite(&run.admission))
}

fn has_identity(record: &Record) -> bool {
    !record.issuer.is_empty() && !record.id.is_empty() && !record.revision.is_empty()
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

fn observation_row(kind: ObservationKind) -> &'static str {
    match kind {
        ObservationKind::E305 => "M76-T07-retain-e305",
        ObservationKind::E306 => "M76-T07-retain-e306",
        ObservationKind::E307 => "M76-T07-retain-e307",
        ObservationKind::E308 => "M76-T07-retain-e308",
        ObservationKind::E309 => "M76-T07-retain-e309",
        ObservationKind::E310 => "M76-T07-retain-e310",
        ObservationKind::E311 => "M76-T08-retain-e311",
        ObservationKind::E312 => "M76-T08-retain-e312",
        ObservationKind::E313 => "M76-T08-retain-e313",
        ObservationKind::E314 => "M76-T08-retain-e314",
        ObservationKind::E315 => "M76-T08-retain-e315",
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
    let expected_version = match &input.body {
        Event::Compare(_) => case.state.run.comparison_wire_profile.version(),
        Event::BindPreparation(_)
        | Event::BindExecutionStart(_)
        | Event::RetainObservation { .. }
        | Event::SealObservations(_)
        | Event::RecordResult(_) => 1,
    };
    if input.version != expected_version {
        return Err(Refusal::Version);
    }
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
            next.fixture_execution = Some(start.fixture_execution.clone());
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
            if let Some(previous) = next.observations.get(original) {
                same(previous, observation)?;
            } else {
                next.observations
                    .insert(original.clone(), observation.clone());
            }
            Ok(Decision::new(observation_row(*kind), next).cite(original))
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
            same(&evidence.observations, &seal.observations)?;
            same(&seal.cases, &case.state.generated_cases)?;
            let observed_cases: BTreeSet<_> = seal
                .observations
                .values()
                .map(|observation| observation.case.clone())
                .collect();
            let covered: BTreeSet<_> = observed_cases
                .iter()
                .chain(seal.not_run.keys())
                .cloned()
                .collect();
            same(&covered, &seal.cases)?;
            if observed_cases
                .iter()
                .any(|case| seal.not_run.contains_key(case))
            {
                return Err(Refusal::Conflict);
            }
            let journal = evidence.current_journal.as_ref().ok_or(Refusal::Unknown)?;
            let unfenced = evidence.unfenced_journal.as_ref().ok_or(Refusal::Unknown)?;
            same(journal, unfenced)?;
            next.phase = Phase::Comparing;
            next.observations = seal.observations.clone();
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
            let sealed = evidence
                .sealed_observations
                .as_ref()
                .ok_or(Refusal::Unknown)?;
            same(&Some(sealed.original.clone()), &case.state.seal)?;
            same(&sealed.observations, &case.state.observations)?;
            same(&sealed.cases, &case.state.generated_cases)?;
            same(&sealed.original, &comparison.sealed_observations)?;
            let observed_cases: BTreeSet<_> = sealed
                .observations
                .values()
                .map(|observation| observation.case.clone())
                .collect();
            let sealed_coverage: BTreeSet<_> = observed_cases
                .iter()
                .chain(sealed.not_run.keys())
                .cloned()
                .collect();
            same(&sealed_coverage, &sealed.cases)?;
            if observed_cases
                .iter()
                .any(|case| sealed.not_run.contains_key(case))
            {
                return Err(Refusal::Conflict);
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
            let seal_record = case.state.seal.as_ref().ok_or(Refusal::Unknown)?;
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
                    seal_record,
                ],
            )?;
            if !comparison.attributable_mismatches.is_empty() {
                same(&comparison.outcome, &Outcome::Failed)?;
                next.phase = Phase::Failed;
            } else if comparison.complete
                && comparison.outcome == Outcome::Passed
                && sealed.not_run.is_empty()
                && observed_cases == sealed.cases
                && comparison.missed_negative_controls.is_empty()
            {
                next.phase = Phase::Passed;
            } else if comparison.outcome == Outcome::Inconclusive
                && (!comparison.complete || !comparison.missed_negative_controls.is_empty())
            {
                next.phase = Phase::Inconclusive;
            } else {
                return Err(Refusal::Conflict);
            }
            next.comparison = Some(comparison.clone());
            let row = match comparison.outcome {
                Outcome::Passed => "M76-T10-record-matching-comparison",
                Outcome::Failed => "M76-T11-record-attributable-mismatch",
                Outcome::Inconclusive => "M76-T12-record-incomplete-comparison",
            };
            Ok(Decision::new(row, next).cite(original).cite(journal))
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
            let workflow = evidence.workflow.as_ref().ok_or(Refusal::Unknown)?;
            same(&result.workflow, workflow)?;
            if workflow.originals.is_empty() {
                return Err(Refusal::Unknown);
            }
            let comparison = case.state.comparison.as_ref().ok_or(Refusal::Unknown)?;
            same(&result.limits, &comparison.limits)?;
            if !comparison.evidence.is_subset(&result.evidence) {
                return Err(Refusal::Unknown);
            }
            let fixture_execution = case
                .state
                .fixture_execution
                .as_ref()
                .ok_or(Refusal::Unknown)?;
            result.custody.bind(&case.state.run, fixture_execution)?;
            let mut required_evidence = vec![
                &case.state.run.id,
                &case.state.run.plan,
                &case.state.run.subject,
                &result.fact,
                &result.source_adapter,
                result.custody.receipt(),
            ];
            required_evidence.extend(result.custody.evidence_refs());
            required_evidence.extend(workflow.originals.iter().map(|original| &original.record));
            includes_all(&result.evidence, &required_evidence)?;
            let expected = match case.state.phase {
                Phase::Passed => Outcome::Passed,
                Phase::Failed => Outcome::Failed,
                Phase::Inconclusive => Outcome::Inconclusive,
                _ => return Err(Refusal::NoMove),
            };
            let row = match case.state.phase {
                Phase::Passed => "M76-T16-record-passed",
                Phase::Failed => "M76-T16-record-failed",
                Phase::Inconclusive => "M76-T16-record-inconclusive",
                _ => return Err(Refusal::NoMove),
            };
            same(&result.outcome, &expected)?;
            let comparison = Some(comparison.record.clone());
            if let Some(comparison) = &comparison {
                includes_all(&result.evidence, &[comparison])?;
            }
            next.phase = Phase::Recorded;
            next.result = Some(result.clone());
            Ok(Decision::new(row, next)
                .effect(Effect::RecordE319 {
                    result: result.clone(),
                    comparison,
                })
                .emit("E319")
                .cite(original)
                .cite(result.custody.receipt()))
        }
        (Phase::Recorded, _) => Err(Refusal::NoMove),
        _ => Err(Refusal::NoMove),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Persisted, Receipt};
    use ix_trace_rs::trace;

    fn record(issuer: &str, id: &str) -> Record {
        Record {
            issuer: issuer.into(),
            id: id.into(),
            revision: "r1".into(),
        }
    }

    // Test-only owner-port stand-ins exercise validation logic. They are not
    // M71/M72 evidence and cannot be used by the production qualification path.
    #[derive(Clone)]
    struct WorkflowEventFixture {
        id: String,
        kind: String,
        event_kind: String,
        schema_version: String,
        issuer: String,
        hash: String,
        producer: String,
        producer_identity: String,
        subject: String,
        subject_id: String,
        subject_revision: u64,
        run: String,
        definition_hash: String,
        model_revision: String,
        invocation: String,
        correlation: String,
        gate: Option<(String, u64)>,
        reservation: Option<String>,
        decision: String,
    }

    impl WorkflowOriginal for WorkflowEventFixture {
        fn id(&self) -> &str {
            &self.id
        }
        fn kind(&self) -> &str {
            &self.kind
        }
        fn event_kind(&self) -> &str {
            &self.event_kind
        }
        fn schema_version(&self) -> &str {
            &self.schema_version
        }
        fn issuer(&self) -> &str {
            &self.issuer
        }
        fn hash(&self) -> &str {
            &self.hash
        }
        fn producer(&self) -> &str {
            &self.producer
        }
        fn producer_identity(&self) -> &str {
            &self.producer_identity
        }
        fn subject(&self) -> &str {
            &self.subject
        }
        fn subject_id(&self) -> &str {
            &self.subject_id
        }
        fn subject_revision(&self) -> u64 {
            self.subject_revision
        }
        fn run(&self) -> &str {
            &self.run
        }
        fn definition_hash(&self) -> &str {
            &self.definition_hash
        }
        fn model_revision(&self) -> &str {
            &self.model_revision
        }
        fn invocation(&self) -> &str {
            &self.invocation
        }
        fn correlation(&self) -> &str {
            &self.correlation
        }
        fn gate(&self) -> Option<(&str, u64)> {
            self.gate
                .as_ref()
                .map(|(id, generation)| (id.as_str(), *generation))
        }
        fn reservation(&self) -> Option<&str> {
            self.reservation.as_deref()
        }
        fn reservation_issuer(&self) -> Option<&str> {
            self.reservation.as_ref().map(|_| "ix-flow")
        }
        fn decision(&self) -> &str {
            &self.decision
        }
    }

    struct NoAdvanceFixture {
        run: String,
        gate_id: String,
        generation: u64,
        deferred_event_id: String,
        reservation: String,
        ledger_head: String,
    }

    impl WorkflowNoAdvance for NoAdvanceFixture {
        fn run(&self) -> &str {
            &self.run
        }
        fn gate_id(&self) -> &str {
            &self.gate_id
        }
        fn generation(&self) -> u64 {
            self.generation
        }
        fn deferred_event_id(&self) -> &str {
            &self.deferred_event_id
        }
        fn reservation(&self) -> &str {
            &self.reservation
        }
        fn ledger_head(&self) -> &str {
            &self.ledger_head
        }
    }

    struct WorkflowReadFixture {
        qualification: bool,
        read_token: bool,
        requested: WorkflowBinding,
        admitted: WorkflowBinding,
        admission: WorkflowEventFixture,
        events: Vec<WorkflowEventFixture>,
        no_advance: Option<NoAdvanceFixture>,
    }

    impl WorkflowQualificationRead for WorkflowReadFixture {
        fn consumer_is_qualification(&self) -> bool {
            self.qualification
        }
        fn read_token(&self) -> bool {
            self.read_token
        }
        fn requested(&self) -> &WorkflowBinding {
            &self.requested
        }
        fn admitted(&self) -> &WorkflowBinding {
            &self.admitted
        }
        fn admission(&self) -> &dyn WorkflowOriginal {
            &self.admission
        }
        fn original_count(&self) -> usize {
            self.events.len()
        }
        fn original(&self, index: usize) -> Option<&dyn WorkflowOriginal> {
            self.events
                .get(index)
                .map(|event| event as &dyn WorkflowOriginal)
        }
        fn no_advance_count(&self) -> usize {
            usize::from(self.no_advance.is_some())
        }
        fn no_advance(&self, index: usize) -> Option<&dyn WorkflowNoAdvance> {
            (index == 0)
                .then_some(self.no_advance.as_ref())
                .flatten()
                .map(|absence| absence as &dyn WorkflowNoAdvance)
        }
    }

    fn workflow_binding() -> WorkflowBinding {
        WorkflowBinding {
            run: "workflow-run-1".into(),
            key: "admission-correlation-1".into(),
            definition_hash: "definition-sha256".into(),
            invocation: "invocation-1".into(),
            revision: "1".into(),
            model_revision: "model-revision-1".into(),
        }
    }

    fn workflow_evidence() -> WorkflowEvidence {
        WorkflowEvidence {
            binding: workflow_binding(),
            originals: BTreeSet::from([WorkflowOriginalIdentity {
                record: record("ix-flow/M71", "admission-1"),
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
        }
    }

    #[test]
    #[trace("FR-1630-AC-2")]
    fn accounting_disposition_follows_the_source_row_reservation_relation() {
        assert_eq!(
            qualify_accounting_relation(
                "M72-B18",
                "ix-flow",
                "e505-old",
                "workflow-run-1/7",
                7,
                "E285",
                Some("ix-flow"),
                Some("e505-new"),
                Some(("workflow-run-1/8", 8)),
                true,
            ),
            Ok(())
        );
        assert_eq!(
            qualify_accounting_relation(
                "M72-B20",
                "ix-flow",
                "e505-old",
                "workflow-run-1/7",
                7,
                "E285",
                Some("ix-flow"),
                Some("e505-old"),
                Some(("workflow-run-1/8", 8)),
                true,
            ),
            Err(Refusal::Scope)
        );
        assert_eq!(
            qualify_accounting_relation(
                "M72-B20",
                "ix-flow",
                "e505-old",
                "workflow-run-1/7",
                7,
                "E285",
                Some("ix-flow"),
                Some("e505-new"),
                Some(("another-run/8", 8)),
                true,
            ),
            Err(Refusal::Scope)
        );
        assert_eq!(
            qualify_accounting_relation(
                "M72-B21",
                "ix-flow",
                "e505-old",
                "workflow-run-1/7",
                7,
                "E504",
                Some("ix-flow"),
                Some("e505-old"),
                Some(("workflow-run-1/7", 7)),
                false,
            ),
            Ok(())
        );
        assert_eq!(
            qualify_accounting_relation(
                "M72-B23",
                "ix-flow",
                "e505-old",
                "workflow-run-1/7",
                7,
                "E504",
                Some("ix-flow"),
                Some("e505-new"),
                Some(("workflow-run-1/7", 7)),
                false,
            ),
            Err(Refusal::Scope)
        );
        assert_eq!(
            qualify_accounting_relation(
                "M72-B18",
                "ix-flow",
                "e505-old",
                "workflow-run-1/7",
                7,
                "E504",
                Some("ix-flow"),
                Some("e505-old"),
                Some(("workflow-run-1/7", 7)),
                true,
            ),
            Err(Refusal::Scope)
        );
        assert_eq!(
            qualify_accounting_relation(
                "M72-B21",
                "ix-flow",
                "e505-old",
                "workflow-run-1/7",
                7,
                "E504",
                Some("ix-flow"),
                Some("e505-old"),
                Some(("workflow-run-1/8", 8)),
                false,
            ),
            Err(Refusal::Scope)
        );
    }

    fn flow_receipt(event_kind: &str, id: &str) -> QualificationReceipt {
        let (kind, subject_kind) = workflow_event_shape(event_kind).unwrap();
        let gate = matches!(
            event_kind,
            "E285" | "E286" | "E287" | "E288" | "E504" | "E507"
        )
        .then(|| ix_flow::workflow::QualificationGateIdentity {
            id: if event_kind == "E285" {
                "workflow-run-1/8".into()
            } else {
                "workflow-run-1/7".into()
            },
            generation: if event_kind == "E285" { 8 } else { 7 },
        });
        let decision = match event_kind {
            "E284" => QualificationDecision::Admission,
            "E286" => QualificationDecision::Deferred,
            "E287" => QualificationDecision::HumanAcknowledged,
            "E288" => QualificationDecision::AutomaticAcknowledgement,
            "E507" => QualificationDecision::Expired,
            "E285" => QualificationDecision::PhaseCommitted,
            "E504" => QualificationDecision::Cancelled,
            _ => unreachable!(),
        };
        QualificationReceipt {
            event: ix_flow::workflow::Proof {
                authority: "ix-flow".into(),
                reference: id.into(),
            },
            kind: kind.into(),
            event_kind: event_kind.into(),
            schema_version: "1".into(),
            issuer: "ix-flow".into(),
            hash: format!("hash-{id}"),
            producer: "qualification-test".into(),
            producer_identity: ix_flow::workflow::Principal {
                issuer: "test-owner".into(),
                id: "qualification-test".into(),
            },
            subject_kind: subject_kind.into(),
            subject_id: matches!(event_kind, "E286" | "E287" | "E288" | "E507")
                .then(|| gate.as_ref().expect("gate event has a gate").id.clone())
                .unwrap_or_else(|| "workflow-run-1".into()),
            subject_revision: 1,
            run: "workflow-run-1".into(),
            definition_hash: "definition-sha256".into(),
            model_revision: "model-revision-1".into(),
            invocation: "invocation-1".into(),
            correlation_id: "admission-correlation-1".into(),
            gate,
            reservation: matches!(event_kind, "E285" | "E504").then(|| ix_flow::workflow::Proof {
                authority: "ix-flow".into(),
                reference: if event_kind == "E285" {
                    "reservation-2".into()
                } else {
                    "reservation-1".into()
                },
            }),
            decision,
        }
    }

    #[trace("FR-1630-AC-2", "FR-1630-AC-5")]
    #[test]
    fn pinned_flow_projection_retains_deferred_gate_and_owner_negative_proof() {
        let admission = flow_receipt("E284", "admission-1");
        let deferred = flow_receipt("E286", "deferred-1");
        let phase_commit = flow_receipt("E285", "phase-1");
        let request = ix_flow::workflow::Request {
            run: "workflow-run-1".into(),
            key: "request/N".into(),
            revision: 1,
            gate: None,
            command: ix_flow::workflow::Command::Read,
        };
        let cut = QualificationReadCut {
            original: request.clone(),
            admission_request: request,
            authorization: ix_flow::workflow::Proof {
                authority: "ix-flow".into(),
                reference: "grant-1".into(),
            },
            cause: ix_flow::workflow::Proof {
                authority: "ix-flow".into(),
                reference: "cause-1".into(),
            },
            invocation: "invocation-1".into(),
            definition_hash: "definition-sha256".into(),
            principal: "test-owner".into(),
            issuer: "ix-flow".into(),
            consumer: ix_flow::workflow::Consumer::Qualification,
            read: true,
            read_token: false,
        };
        let readback = QualificationReadback {
            admission: admission.clone(),
            receipts: vec![
                admission.clone(),
                deferred,
                phase_commit,
                flow_receipt("E504", "cancel-1"),
            ],
            accounting: Vec::new(),
            no_phase_commits: vec![QualificationNoPhaseCommit {
                deferred: ix_flow::workflow::Proof {
                    authority: "ix-flow".into(),
                    reference: "deferred-1".into(),
                },
                run: "workflow-run-1".into(),
                gate: ix_flow::workflow::QualificationGateIdentity {
                    id: "workflow-run-1/7".into(),
                    generation: 7,
                },
                reservation: ix_flow::workflow::Proof {
                    authority: "ix-flow".into(),
                    reference: "reservation-1".into(),
                },
                ledger_head: "ledger-head-1".into(),
            }],
        };
        let projection = flow_projection(&cut, &readback);
        let evidence = qualify_workflow_readback(&workflow_binding(), &projection).unwrap();
        assert_eq!(evidence.originals.len(), 4);
        let phase_commit = evidence
            .originals
            .iter()
            .find(|original| original.record.id == "phase-1")
            .unwrap();
        assert_eq!(phase_commit.gate_id.as_deref(), Some("workflow-run-1/8"));
        assert_eq!(phase_commit.generation, Some(8));
        assert_eq!(phase_commit.reservation_issuer.as_deref(), Some("ix-flow"));
        assert_eq!(
            phase_commit.reservation_id.as_deref(),
            Some("reservation-2")
        );
        let cancellation = evidence
            .originals
            .iter()
            .find(|original| original.record.id == "cancel-1")
            .unwrap();
        assert_eq!(cancellation.gate_id.as_deref(), Some("workflow-run-1/7"));
        assert_eq!(cancellation.generation, Some(7));
        assert_eq!(
            cancellation.reservation_id.as_deref(),
            Some("reservation-1")
        );
        assert_eq!(evidence.no_phase_commits.len(), 1);
        assert_eq!(
            evidence
                .no_phase_commits
                .iter()
                .next()
                .unwrap()
                .reservation_id,
            "reservation-1"
        );
    }

    fn workflow_event(event_kind: &str, id: &str) -> WorkflowEventFixture {
        let (kind, subject) = workflow_event_shape(event_kind).unwrap();
        let is_gate = matches!(
            event_kind,
            "E285" | "E286" | "E287" | "E288" | "E504" | "E507"
        );
        let gate = is_gate.then(|| ("workflow-gate-1".into(), 7));
        let decision = match event_kind {
            "E284" => "admission",
            "E285" => "phase_committed",
            "E286" => "deferred",
            "E287" => "human_acknowledged",
            "E288" => "automatic_acknowledgement",
            "E504" => "cancelled",
            "E507" => "expired",
            _ => unreachable!(),
        };
        WorkflowEventFixture {
            id: id.into(),
            kind: kind.into(),
            event_kind: event_kind.into(),
            schema_version: "1".into(),
            issuer: "ix-flow".into(),
            hash: format!("hash-{id}"),
            producer: "workflow-owner".into(),
            producer_identity: "principal-1".into(),
            subject: subject.into(),
            subject_id: if matches!(event_kind, "E286" | "E287" | "E288" | "E507") {
                "workflow-gate-1".into()
            } else {
                "workflow-run-1".into()
            },
            subject_revision: 1,
            run: "workflow-run-1".into(),
            definition_hash: "definition-sha256".into(),
            model_revision: "model-revision-1".into(),
            invocation: "invocation-1".into(),
            correlation: "admission-correlation-1".into(),
            gate,
            reservation: matches!(event_kind, "E285" | "E504").then(|| {
                if event_kind == "E285" {
                    "reservation-2".into()
                } else {
                    "reservation-1".into()
                }
            }),
            decision: decision.into(),
        }
    }

    fn workflow_read() -> WorkflowReadFixture {
        let binding = workflow_binding();
        WorkflowReadFixture {
            qualification: true,
            read_token: false,
            requested: binding.clone(),
            admitted: binding,
            admission: workflow_event("E284", "created-1"),
            events: Vec::new(),
            no_advance: None,
        }
    }

    #[test]
    #[trace("FR-1630-AC-2")]
    fn qualification_workflow_readback_preserves_original_m71_and_m72_identity() {
        let mut read = workflow_read();
        read.events.extend([
            workflow_event("E287", "acknowledged-1"),
            workflow_event("E288", "auto-acknowledged-1"),
            workflow_event("E285", "advanced-1"),
            workflow_event("E504", "cancelled-1"),
            workflow_event("E507", "expired-1"),
        ]);
        let result = qualify_workflow_readback(&workflow_binding(), &read).unwrap();
        assert_eq!(result.originals.len(), 6);
        assert!(
            result
                .originals
                .iter()
                .any(|original| original.record.id == "created-1")
        );
        assert_eq!(result.binding, workflow_binding());
    }

    #[test]
    #[trace("FR-1630-AC-2", "FR-1630-AC-5")]
    fn deferred_gate_requires_owner_absence_bound_to_the_same_run_and_generation() {
        let mut read = workflow_read();
        read.events.push(workflow_event("E286", "deferred-1"));
        assert_eq!(
            qualify_workflow_readback(&workflow_binding(), &read),
            Err(Refusal::Unknown)
        );
        read.no_advance = Some(NoAdvanceFixture {
            run: "other-run".into(),
            gate_id: "workflow-gate-1".into(),
            generation: 7,
            deferred_event_id: "deferred-1".into(),
            reservation: "reservation-1".into(),
            ledger_head: "ledger-head-1".into(),
        });
        assert_eq!(
            qualify_workflow_readback(&workflow_binding(), &read),
            Err(Refusal::Scope)
        );
        read.no_advance.as_mut().unwrap().run = "workflow-run-1".into();
        read.no_advance.as_mut().unwrap().generation = 8;
        assert_eq!(
            qualify_workflow_readback(&workflow_binding(), &read),
            Err(Refusal::Scope)
        );
        read.no_advance.as_mut().unwrap().generation = 7;
        let result = qualify_workflow_readback(&workflow_binding(), &read).unwrap();
        assert_eq!(result.originals.len(), 2);
        assert_eq!(result.no_phase_commits.len(), 1);
    }

    #[test]
    #[trace("FR-1630-AC-2", "FR-1630-AC-5")]
    fn qualification_readback_refuses_changed_scope_tokens_versions_and_replay_conflicts() {
        let mut read = workflow_read();
        read.qualification = false;
        assert_eq!(
            qualify_workflow_readback(&workflow_binding(), &read),
            Err(Refusal::Authority)
        );
        read.qualification = true;
        read.read_token = true;
        assert_eq!(
            qualify_workflow_readback(&workflow_binding(), &read),
            Err(Refusal::Authority)
        );
        read.read_token = false;
        read.admission.schema_version = "2".into();
        assert_eq!(
            qualify_workflow_readback(&workflow_binding(), &read),
            Err(Refusal::Version)
        );
        read.admission.schema_version = "1".into();
        read.admitted.invocation = "other-invocation".into();
        assert_eq!(
            qualify_workflow_readback(&workflow_binding(), &read),
            Err(Refusal::Scope)
        );
        read.admitted = read.requested.clone();
        read.events.push(read.admission.clone());
        let result = qualify_workflow_readback(&workflow_binding(), &read).unwrap();
        assert_eq!(result.originals.len(), 1);
        let mut changed_admission = read.admission.clone();
        changed_admission.hash = "different-content".into();
        read.events.push(changed_admission);
        assert_eq!(
            qualify_workflow_readback(&workflow_binding(), &read),
            Err(Refusal::Conflict)
        );
    }

    fn run() -> Run {
        Run {
            admission: record("quoin/M70", "e281-1"),
            id: record("dev-team/suite", "run-1"),
            plan: record("quoin/M70", "plan-1"),
            subject: record("dev-team", "subject-1"),
            required_method: record("quoin/M70", "method-1"),
            participants: BTreeSet::from([record("dev-team/suite", "participant-1")]),
            scope: BTreeSet::from([record("dev-team/M76", "M76-T03-bind-preparation")]),
            model: record("dev-team", "model-1"),
            implementation: record("dev-team", "source-1"),
            generator: record("dev-team", "generator-1"),
            suite: record("dev-team/suite", "suite-1"),
            fixtures: record("dev-team/suite", "fixtures-1"),
            deadline: record("dev-team/suite", "deadline-1"),
            clock_policy: record("dev-team/suite", "clock-policy-1"),
            supervisor_generation: record("dev-team/suite", "generation-1"),
            start_tick: 10,
            deadline_tick: 100,
            comparison_wire_profile: ComparisonWireProfile::V1,
        }
    }

    fn admission_input() -> (Input<AdmissionEvent>, AdmissionEvidence) {
        let run = run();
        let input = Input {
            occurrence: crate::Occurrence {
                issuer: run.admission.issuer.clone(),
                id: run.admission.id.clone(),
            },
            subject: run.id.id.clone(),
            revision: run.id.revision.clone(),
            version: 1,
            body: AdmissionEvent { run: run.clone() },
        };
        let evidence = AdmissionEvidence {
            e281: run.admission.clone(),
            plan: run.plan.clone(),
            subject: run.subject.clone(),
            required_method: run.required_method.clone(),
            participants: run.participants.clone(),
            scope: run.scope.clone(),
            model: run.model.clone(),
            implementation: run.implementation.clone(),
            generator: run.generator.clone(),
            suite: run.suite.clone(),
            fixtures: run.fixtures.clone(),
            comparison_wire_profile: run.comparison_wire_profile,
            supervisor: SupervisorAdmission {
                run: run.id.clone(),
                generation: run.supervisor_generation.clone(),
                clock_policy: run.clock_policy.clone(),
                deadline: run.deadline.clone(),
                start_tick: run.start_tick,
                now_tick: 20,
                deadline_tick: run.deadline_tick,
                journal: record("dev-team/suite", "journal-1"),
                unfenced_head: record("dev-team/suite", "journal-1"),
                unfenced_read: record("dev-team/suite", "unfenced-1"),
            },
        };
        (input, evidence)
    }

    struct AdmissionPort {
        evidence: AdmissionEvidence,
        original: Option<Receipt<AdmissionEvent, State, Effect>>,
        inserts: usize,
    }

    impl Admission<AdmissionEvent, State, Effect, AdmissionEvidence> for AdmissionPort {
        fn original(
            &mut self,
            subject: &str,
            occurrence: &crate::Occurrence,
        ) -> Result<Option<Receipt<AdmissionEvent, State, Effect>>, Refusal> {
            Ok(self
                .original
                .as_ref()
                .filter(|receipt| {
                    receipt.original.subject == subject
                        && receipt.original.occurrence == *occurrence
                })
                .cloned())
        }

        fn qualify(&mut self, _: &Input<AdmissionEvent>) -> Result<AdmissionEvidence, Refusal> {
            Ok(self.evidence.clone())
        }

        fn insert(
            &mut self,
            receipt: Receipt<AdmissionEvent, State, Effect>,
        ) -> Result<Persisted<AdmissionEvent, State, Effect>, Refusal> {
            self.inserts += 1;
            if let Some(original) = &self.original {
                return Ok(Persisted::Existing(original.clone()));
            }
            self.original = Some(receipt.clone());
            Ok(Persisted::Inserted(receipt))
        }
    }

    #[test]
    #[trace("FR-1630-AC-1", "FR-1630-AC-2", "FR-1630-AC-5")]
    fn admitted_run_binds_e281_and_the_exact_unfenced_supervisor_cut() {
        let (input, evidence) = admission_input();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };

        let Delivery::Recorded(decision) = admit_run(&mut owner, &input).unwrap() else {
            panic!("first admission must be recorded");
        };
        assert_eq!(decision.row, "M76-T01-admit-run");
        assert_eq!(decision.state.phase, Phase::Defined);
        assert_eq!(decision.state.run.admission, input.body.run.admission);
        assert!(decision.effects.is_empty());
        assert!(decision.emits.is_empty());
        assert_eq!(owner.inserts, 1);

        assert!(matches!(
            admit_run(&mut owner, &input),
            Ok(Delivery::Replayed(_))
        ));
        assert_eq!(owner.inserts, 1);
    }

    #[test]
    #[trace("FR-1630-AC-1", "FR-1630-AC-2", "FR-1630-AC-5")]
    fn admission_refuses_unbound_plan_and_elapsed_or_wrong_generation_clock() {
        let (input, evidence) = admission_input();
        let mut owner = AdmissionPort {
            evidence: evidence.clone(),
            original: None,
            inserts: 0,
        };
        owner.evidence.plan = record("quoin/M70", "other-plan");
        assert_eq!(admit_run(&mut owner, &input), Err(Refusal::Scope));
        assert_eq!(owner.inserts, 1);

        let (_, evidence) = admission_input();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };

        owner.evidence.supervisor.generation = record("dev-team/suite", "other-generation");
        assert_eq!(admit_run(&mut owner, &input), Err(Refusal::Scope));
        assert_eq!(owner.inserts, 1);

        let (_, mut evidence) = admission_input();
        evidence.supervisor.now_tick = evidence.supervisor.deadline_tick;
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };
        assert_eq!(admit_run(&mut owner, &input), Err(Refusal::Stale));
        assert_eq!(owner.inserts, 1);

        let (mut wrong_owner, mut evidence) = admission_input();
        wrong_owner.body.run.id.issuer = "dev-team/M76".into();
        evidence.supervisor.run = wrong_owner.body.run.id.clone();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };
        assert_eq!(admit_run(&mut owner, &wrong_owner), Err(Refusal::Scope));
        assert_eq!(owner.inserts, 1);
    }

    #[test]
    #[trace("FR-1630-AC-1", "FR-1630-AC-5")]
    fn admission_rejects_changed_content_for_the_original_e281_occurrence() {
        let (input, evidence) = admission_input();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };
        admit_run(&mut owner, &input).unwrap();

        let mut changed = input.clone();
        changed.body.run.plan = record("quoin/M70", "different-plan");
        assert_eq!(admit_run(&mut owner, &changed), Err(Refusal::Conflict));
        assert_eq!(owner.inserts, 1);

        let mut changed_revision = input.clone();
        changed_revision.revision = "r2".into();
        assert_eq!(
            admit_run(&mut owner, &changed_revision),
            Err(Refusal::Conflict)
        );
        assert_eq!(owner.inserts, 1);
    }

    #[test]
    #[trace("FR-1630-AC-1", "FR-1630-AC-2", "FR-1630-AC-5")]
    fn admission_replay_reads_original_before_rejecting_changed_envelope_version() {
        let (input, evidence) = admission_input();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };
        admit_run(&mut owner, &input).unwrap();

        let mut changed_version = input.clone();
        changed_version.version = 2;
        assert_eq!(
            admit_run(&mut owner, &changed_version),
            Err(Refusal::Conflict)
        );
        assert_eq!(owner.inserts, 1);

        assert!(matches!(
            admit_run(&mut owner, &input),
            Ok(Delivery::Replayed(_))
        ));
        assert_eq!(owner.inserts, 1);
    }

    #[test]
    #[trace("FR-1630-AC-1", "FR-1630-AC-2")]
    fn admission_binds_the_suite_owned_comparison_profile() {
        let (input, mut evidence) = admission_input();
        evidence.comparison_wire_profile = ComparisonWireProfile::V2;
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };

        assert_eq!(admit_run(&mut owner, &input), Err(Refusal::Scope));
        assert_eq!(owner.inserts, 1);
    }

    #[test]
    #[trace("FR-1630-AC-1", "FR-1630-AC-2")]
    fn admission_requires_revisions_for_pins_and_unfenced_journal_head() {
        let (input, mut evidence) = admission_input();
        evidence.supervisor.journal.revision.clear();
        evidence.supervisor.unfenced_head = evidence.supervisor.journal.clone();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };
        assert_eq!(admit_run(&mut owner, &input), Err(Refusal::Unknown));

        let (mut input, evidence) = admission_input();
        input.body.run.plan.revision.clear();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };
        assert_eq!(admit_run(&mut owner, &input), Err(Refusal::Unknown));
    }

    #[test]
    #[trace("FR-1630-AC-1", "FR-1630-AC-2")]
    fn admission_requires_issuers_for_pins_and_unfenced_records() {
        let (mut input, evidence) = admission_input();
        input.body.run.plan.issuer.clear();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };
        assert_eq!(admit_run(&mut owner, &input), Err(Refusal::Unknown));

        let (input, mut evidence) = admission_input();
        evidence.supervisor.unfenced_read.issuer.clear();
        let mut owner = AdmissionPort {
            evidence,
            original: None,
            inserts: 0,
        };
        assert_eq!(admit_run(&mut owner, &input), Err(Refusal::Unknown));
    }

    fn state(phase: Phase) -> State {
        State {
            phase,
            run: run(),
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

    struct Port {
        case: Case<State>,
        evidence: Evidence,
        originals: Vec<Receipt<Event, State, Effect>>,
    }

    impl Owner<Event, State, Effect, Evidence> for Port {
        fn original(
            &mut self,
            subject: &str,
            occurrence: &crate::Occurrence,
        ) -> Result<Option<Receipt<Event, State, Effect>>, Refusal> {
            Ok(self
                .originals
                .iter()
                .find(|receipt| {
                    receipt.original.subject == subject
                        && receipt.original.occurrence == *occurrence
                })
                .cloned())
        }

        fn read(&mut self, _: &Input<Event>) -> Result<(Case<State>, Evidence), Refusal> {
            Ok((self.case.clone(), self.evidence.clone()))
        }

        fn persist(
            &mut self,
            receipt: Receipt<Event, State, Effect>,
        ) -> Result<Persisted<Event, State, Effect>, Refusal> {
            if let Some(existing) = self.originals.iter().find(|prior| {
                prior.original.subject == receipt.original.subject
                    && prior.original.occurrence == receipt.original.occurrence
            }) {
                return Ok(Persisted::Existing(existing.clone()));
            }
            if receipt.original.revision != self.case.revision {
                return Err(Refusal::Stale);
            }
            if let Ok(decision) = &receipt.result {
                self.case.state = decision.state.clone();
            }
            self.originals.push(receipt.clone());
            Ok(Persisted::Inserted(receipt))
        }
    }

    fn case(subject: &str, state: State) -> Case<State> {
        Case {
            subject: subject.into(),
            revision: "r1".into(),
            state,
        }
    }

    fn observation(kind: ObservationKind, id: &str, case: &Record, run: &Record) -> Observation {
        Observation {
            kind,
            original: record("ix-runtime/M75", id),
            case: case.clone(),
            run: run.clone(),
        }
    }

    fn comparison_port(
        outcome: Outcome,
        complete: bool,
        mismatch: bool,
        missed_control: bool,
        all_not_run: bool,
    ) -> Port {
        let mut current = state(Phase::Comparing);
        let first_case = record("dev-team/M76", "case-1");
        let second_case = record("dev-team/M76", "case-2");
        let run_id = current.run.id.clone();
        let mut observations = BTreeMap::new();
        let mut not_run = BTreeMap::new();
        if !all_not_run {
            let first = observation(ObservationKind::E305, "observation-1", &first_case, &run_id);
            observations.insert(first.original.clone(), first);
        }
        if all_not_run {
            not_run.insert(
                first_case.clone(),
                record("dev-team/suite", "not-run-reason"),
            );
            not_run.insert(
                second_case.clone(),
                record("dev-team/suite", "another-not-run-reason"),
            );
        } else if mismatch {
            not_run.insert(
                second_case.clone(),
                record("dev-team/suite", "not-run-reason"),
            );
        }
        let cases = if all_not_run || mismatch {
            BTreeSet::from([first_case.clone(), second_case.clone()])
        } else {
            BTreeSet::from([first_case.clone()])
        };
        current.generated_cases = cases.clone();
        current.generated_manifest = Some(record("dev-team/suite", "manifest-1"));
        current.observations = observations.clone();
        let seal = ObservationSeal {
            original: record("dev-team/suite", "seal-1"),
            run: run_id.clone(),
            observations: observations.clone(),
            not_run,
            cases,
        };
        current.seal = Some(seal.original.clone());
        let comparator_cut = record("dev-team/suite", "cut-1");
        let limits = BTreeSet::from([record("dev-team/suite", "limit-1")]);
        let mismatches = if mismatch {
            BTreeSet::from([record("dev-team/suite", "mismatch-1")])
        } else {
            BTreeSet::new()
        };
        let missed_negative_controls = if missed_control {
            BTreeSet::from([record("dev-team/suite", "negative-control-1")])
        } else {
            BTreeSet::new()
        };
        let comparison_record = record("dev-team/suite", "comparison-1");
        let comparison_evidence = BTreeSet::from([
            run_id.clone(),
            current.run.plan.clone(),
            current.run.subject.clone(),
            current.run.model.clone(),
            current.run.implementation.clone(),
            current.run.generator.clone(),
            current.run.fixtures.clone(),
            current.generated_manifest.clone().unwrap(),
            seal.original.clone(),
        ]);
        let comparison = Comparison {
            record: comparison_record,
            run: run_id,
            plan: current.run.plan.clone(),
            subject: current.run.subject.clone(),
            model: current.run.model.clone(),
            implementation: current.run.implementation.clone(),
            generator: current.run.generator.clone(),
            fixtures: current.run.fixtures.clone(),
            sealed_observations: seal.original.clone(),
            comparator_cut,
            outcome,
            on_time: true,
            complete,
            attributable_mismatches: mismatches,
            limits,
            missed_negative_controls,
            evidence: comparison_evidence,
        };
        Port {
            case: case("run-1", current),
            evidence: Evidence {
                observations,
                sealed_observations: Some(seal),
                comparison: Some(comparison),
                current_journal: Some(record("dev-team/suite", "journal-1")),
                unfenced_journal: Some(record("dev-team/suite", "journal-1")),
                ..Evidence::default()
            },
            originals: Vec::new(),
        }
    }

    fn result_port() -> (Port, Input<Event>) {
        let mut port = comparison_port(Outcome::Passed, true, false, false, false);
        port.case.state.phase = Phase::Passed;
        let comparison = port.evidence.comparison.as_ref().unwrap().clone();
        port.case.state.comparison = Some(comparison.clone());
        let fixture_execution = record("dev-team/suite", "fixture-execution-1");
        port.case.state.fixture_execution = Some(fixture_execution.clone());
        let adapter = record("suite/fixture-adapter", "adapter-1");
        let fact = record(&adapter.issuer, "result-ready-1");
        let custody = CustodyDisposition::Cleaned {
            receipt: record(&adapter.issuer, "cleanup-1"),
            run: port.case.state.run.id.clone(),
            fixtures: port.case.state.run.fixtures.clone(),
            execution: fixture_execution,
            custodian: record(&adapter.issuer, "custodian-1"),
        };
        let workflow = workflow_evidence();
        let mut result_evidence = comparison.evidence.clone();
        result_evidence.extend([
            comparison.record.clone(),
            port.case.state.run.id.clone(),
            port.case.state.run.plan.clone(),
            port.case.state.run.subject.clone(),
            fact.clone(),
            adapter.clone(),
            custody.receipt().clone(),
        ]);
        result_evidence.extend(custody.evidence_refs().into_iter().cloned());
        result_evidence.extend(
            workflow
                .originals
                .iter()
                .map(|original| original.record.clone()),
        );
        port.evidence.workflow = Some(workflow.clone());
        let ready = ResultRecord {
            fact: fact.clone(),
            fact_key: "m76.result_ready".into(),
            source_adapter: adapter,
            run: port.case.state.run.id.clone(),
            plan: port.case.state.run.plan.clone(),
            subject: port.case.state.run.subject.clone(),
            expected_revision: port.case.revision.clone(),
            outcome: Outcome::Passed,
            workflow,
            limits: comparison.limits,
            custody,
            evidence: result_evidence,
        };
        port.evidence.result_ready = Some(ready);
        let request = input(Event::RecordResult(fact));
        (port, request)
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
                original.clone(),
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
            limits: BTreeSet::new(),
            missed_negative_controls: BTreeSet::new(),
            evidence: BTreeSet::new(),
        });
        let fixture_execution = record("dev-team/suite", "fixture-execution-1");
        current.fixture_execution = Some(fixture_execution.clone());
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
                workflow: workflow_evidence(),
                limits: BTreeSet::new(),
                custody: CustodyDisposition::Cleaned {
                    receipt: record("source-adapter/fixtures", "cleanup-1"),
                    run: current.run.id.clone(),
                    fixtures: current.run.fixtures.clone(),
                    execution: fixture_execution,
                    custodian: record("source-adapter/fixtures", "current-custodian"),
                },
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

    #[test]
    #[trace("FR-1630-AC-2")]
    fn handle_preserves_multiple_m75_originals_for_one_case_and_seals_that_exact_set() {
        let mut current = state(Phase::Executing);
        let case_id = record("dev-team/M76", "case-1");
        current.generated_cases.insert(case_id.clone());
        let first = observation(
            ObservationKind::E305,
            "observation-305",
            &case_id,
            &current.run.id,
        );
        let second = observation(
            ObservationKind::E306,
            "observation-306",
            &case_id,
            &current.run.id,
        );
        let observations = BTreeMap::from([
            (first.original.clone(), first.clone()),
            (second.original.clone(), second.clone()),
        ]);
        let mut port = Port {
            case: case("run-1", current),
            evidence: Evidence {
                observations: observations.clone(),
                current_journal: Some(record("dev-team/suite", "journal-1")),
                unfenced_journal: Some(record("dev-team/suite", "journal-1")),
                ..Evidence::default()
            },
            originals: Vec::new(),
        };
        let first_input = input(Event::RetainObservation {
            original: first.original.clone(),
            kind: ObservationKind::E305,
        });
        assert!(matches!(
            handle(&mut port, &first_input),
            Ok(Delivery::Recorded(decision)) if decision.row == "M76-T07-retain-e305"
        ));
        let second_input = input(Event::RetainObservation {
            original: second.original.clone(),
            kind: ObservationKind::E306,
        });
        assert!(matches!(
            handle(&mut port, &second_input),
            Ok(Delivery::Recorded(decision)) if decision.row == "M76-T07-retain-e306"
        ));
        assert_eq!(port.case.state.observations.len(), 2);
        assert!(port.case.state.observations.contains_key(&first.original));
        assert!(port.case.state.observations.contains_key(&second.original));

        let seal = ObservationSeal {
            original: record("dev-team/suite", "seal-1"),
            run: port.case.state.run.id.clone(),
            observations: port.case.state.observations.clone(),
            not_run: BTreeMap::new(),
            cases: BTreeSet::from([case_id]),
        };
        port.evidence.sealed_observations = Some(seal.clone());
        let sealed = handle(
            &mut port,
            &input(Event::SealObservations(seal.original.clone())),
        )
        .unwrap();
        let Delivery::Recorded(decision) = sealed else {
            panic!("expected the original seal to be recorded")
        };
        assert_eq!(decision.row, "M76-T09-seal-original-observations");
        assert_eq!(decision.state.observations, seal.observations);
    }

    #[test]
    #[trace("FR-1630-AC-3")]
    fn shipped_handle_distinguishes_pass_fail_gap_and_missed_control() {
        let cases = [
            (
                comparison_port(Outcome::Passed, true, false, false, false),
                "M76-T10-record-matching-comparison",
                Phase::Passed,
            ),
            (
                comparison_port(Outcome::Failed, false, true, true, false),
                "M76-T11-record-attributable-mismatch",
                Phase::Failed,
            ),
            (
                comparison_port(Outcome::Inconclusive, true, false, true, false),
                "M76-T12-record-incomplete-comparison",
                Phase::Inconclusive,
            ),
        ];
        for (mut port, row, phase) in cases {
            let comparison = port.evidence.comparison.as_ref().unwrap().record.clone();
            let result = handle(&mut port, &input(Event::Compare(comparison))).unwrap();
            let Delivery::Recorded(decision) = result else {
                panic!("new comparison must be recorded")
            };
            assert_eq!(decision.row, row);
            assert_eq!(decision.state.phase, phase);
        }
    }

    #[test]
    #[trace("FR-1630-AC-3")]
    fn shipped_handle_rejects_pass_when_every_case_was_not_run() {
        let mut port = comparison_port(Outcome::Passed, true, false, false, true);
        let comparison = port.evidence.comparison.as_ref().unwrap().record.clone();
        assert_eq!(
            handle(&mut port, &input(Event::Compare(comparison))),
            Err(Refusal::Conflict)
        );
        assert_eq!(port.originals.len(), 1);
        assert_eq!(port.originals[0].result, Err(Refusal::Conflict));
        assert_eq!(port.case.state.phase, Phase::Comparing);
    }

    #[test]
    #[trace("FR-1630-AC-4", "FR-1630-AC-5")]
    fn shipped_handle_records_one_exact_e319_and_replays_without_a_second_commit() {
        let (mut port, request) = result_port();
        let recorded = handle(&mut port, &request).unwrap();
        let Delivery::Recorded(decision) = recorded else {
            panic!("expected one original result commit")
        };
        assert_eq!(decision.row, "M76-T16-record-passed");
        assert_eq!(decision.emits, vec!["E319"]);
        assert_eq!(decision.effects.len(), 1);
        assert_eq!(port.originals.len(), 1);

        let replay = handle(&mut port, &request).unwrap();
        let Delivery::Replayed(replay) = replay else {
            panic!("exact result input must read its original receipt")
        };
        assert_eq!(replay, decision);
        assert_eq!(port.originals.len(), 1);

        let mut changed = request.clone();
        changed.body = Event::RecordResult(record(
            request.occurrence.issuer.as_str(),
            "changed-result-ready",
        ));
        assert_eq!(handle(&mut port, &changed), Err(Refusal::Scope));
        let mut stale = input(Event::RecordResult(record(
            request.occurrence.issuer.as_str(),
            "new-result-ready",
        )));
        stale.revision = "stale".into();
        assert_eq!(handle(&mut port, &stale), Err(Refusal::Stale));
        assert_eq!(port.originals.len(), 1);
    }

    #[test]
    #[trace("FR-1630-AC-5")]
    fn result_record_requires_comparison_limits_and_matching_settled_custody() {
        let (mut port, request) = result_port();
        port.evidence.result_ready.as_mut().unwrap().limits.clear();
        assert_eq!(handle(&mut port, &request), Err(Refusal::Scope));
        assert_eq!(port.originals.len(), 1);

        let (mut port, request) = result_port();
        let mut proof = port.evidence.result_ready.clone().unwrap();
        proof.limits = port.case.state.comparison.as_ref().unwrap().limits.clone();
        if let CustodyDisposition::Cleaned { run, .. } = &mut proof.custody {
            run.id = "unrelated-run".into();
        }
        port.evidence.result_ready = Some(proof);
        assert_eq!(handle(&mut port, &request), Err(Refusal::Scope));
        assert_eq!(port.originals.len(), 1);
    }

    #[test]
    #[trace("FR-1630-AC-2")]
    fn unsupported_comparison_wire_version_is_refused() {
        let mut port = comparison_port(Outcome::Passed, true, false, false, false);
        let comparison = port.evidence.comparison.as_ref().unwrap().record.clone();
        let mut request = input(Event::Compare(comparison));
        request.version = 2;
        assert_eq!(handle(&mut port, &request), Err(Refusal::Version));
        assert_eq!(port.originals.len(), 1);

        let mut v2_port = comparison_port(Outcome::Passed, true, false, false, false);
        v2_port.case.state.run.comparison_wire_profile = ComparisonWireProfile::V2;
        let comparison = v2_port.evidence.comparison.as_ref().unwrap().record.clone();
        let mut v2_request = input(Event::Compare(comparison));
        v2_request.version = 2;
        assert!(matches!(
            handle(&mut v2_port, &v2_request),
            Ok(Delivery::Recorded(decision)) if decision.row == "M76-T10-record-matching-comparison"
        ));
    }
}
