//! Compare recorded data against a pinned machine without running effects.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, value::RawValue};

use crate::catalogue::{ApprovedEvent, Catalogue};
use crate::evidence::{Cut, Identity, SelectionInput, Statements};
use crate::model::{Machine, ModelPin, Outcome, Policy};
use crate::quire::{Artifact, Corpus};
use crate::{Code, Finding};

#[derive(Deserialize)]
struct IdentityProjection {
    event_id: Identity,
}

#[derive(Deserialize)]
struct Envelope {
    event_id: Identity,
    event_kind: String,
    schema_version: String,
    producer: String,
    producer_identity: Identity,
    subject_kind: String,
    subject_id: Identity,
    subject_revision: Identity,
    occurred_at: Value,
    observed_at: String,
    authority_reference: Identity,
    model_revision: Identity,
    causation_event_id: Option<Identity>,
    evidence_references: Vec<Identity>,
    payload: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceBook {
    owner: String,
    machine: String,
    stream: String,
    consumer_scope: String,
    initial_state: String,
    initial_obligations: BTreeSet<String>,
    cuts: BTreeMap<String, Original>,
    reconciliation: BTreeMap<String, Progress>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Original {
    cut: Cut,
    event_kind: String,
    schema_version: String,
    actor: String,
    producer: Identity,
    subject: Identity,
    subject_revision: Identity,
    occurred_at: Value,
    observed_at: String,
    payload: Value,
    event_authority: Identity,
    causation: Option<Identity>,
    coordinates: BTreeMap<String, Value>,
    statements: Statements,
    original_intent: Option<Progress>,
}

/// Verified status of an original provider intent.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IntentStatus {
    /// The original provider outcome is unresolved.
    Pending,
    /// The owner verified or reconciled the original provider outcome.
    Resolved,
}

/// Attributable progress of the original effect intent.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    /// Original immutable event identity.
    pub event: Identity,
    /// One original effect intent.
    pub intent: Identity,
    /// Effect the original intent reserved.
    pub effect: String,
    /// Provider that owns the result.
    pub provider: String,
    /// Original versus reconciled disposition.
    pub status: IntentStatus,
}

impl Progress {
    fn same_intent(&self, other: &Self) -> bool {
        self.event == other.event
            && self.intent == other.intent
            && self.effect == other.effect
            && self.provider == other.provider
    }
}

/// A sanitized recording attributed to one exact model.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Trace {
    /// Exact owning machine model and common revision.
    pub model: ModelPin,
    /// Exact owner policy governing observations and effects.
    pub policy: Artifact,
    /// Stable stream identity.
    pub stream: String,
    /// Exact durable consumer scope for this recording.
    pub consumer_scope: String,
    /// Pinned owner book of original cuts and reconciliation records.
    pub evidence_source: Artifact,
    /// Pinned event-owner bindings for the kinds and versions in scope.
    pub event_authorities: Vec<Artifact>,
    /// Original state at the beginning of the trace.
    pub initial_state: String,
    /// Original unsettled obligations.
    pub initial_obligations: BTreeSet<String>,
    /// Occurrences in source sequence order.
    pub rows: Vec<Recorded>,
}

/// Original occurrence bytes and observations at its comparison cut.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Recorded {
    /// Original stream sequence.
    pub sequence: u64,
    /// Stable receiver and scope used for deduplication.
    pub consumer_scope: String,
    /// Source identity of the evidence cut for novel selection.
    pub evidence_cut: String,
    /// Delivery attempt, outside the immutable envelope.
    pub delivery_attempt: String,
    /// Captured original JSON envelope, including exact wire encoding.
    pub envelope: Box<RawValue>,
    /// Recorded original disposition and resulting effects, state and obligations.
    pub observed: Outcome,
    /// New transition observed on this delivery, if any.
    pub new_move: Option<String>,
    /// Newly issued effects observed on this delivery.
    pub new_effects: BTreeSet<String>,
    /// Reference to a continuation of the original intent, if recorded.
    pub reconciliation_ref: Option<String>,
    /// Observed intent and progress at this delivery.
    pub reconciliation: Option<Progress>,
}

#[derive(Default, Debug, Serialize)]
/// Counts of novel events, exact deliveries and original-intent continuations.
pub struct Report {
    /// Occurrences that entered the selector.
    pub selected: usize,
    /// Exact replays that returned an original disposition.
    pub redelivered: usize,
    /// Qualified continuations of an unresolved original intent.
    pub reconciled: usize,
}

struct Occurrence<'a> {
    raw: &'a str,
    outcome: Outcome,
    intent: Option<Progress>,
}

fn first_difference(expected: &Outcome, actual: &Outcome) -> Option<&'static str> {
    [
        (expected.decision != actual.decision, "decision"),
        (expected.row != actual.row, "selected row"),
        (expected.state != actual.state, "state"),
        (expected.effects != actual.effects, "effects"),
        (
            expected.emitted_events != actual.emitted_events,
            "emitted events",
        ),
        (
            expected.obligations != actual.obligations,
            "outstanding obligations",
        ),
    ]
    .into_iter()
    .find_map(|(differs, field)| differs.then_some(field))
}

fn approve<'a>(
    catalogue: &Catalogue,
    corpus: &Corpus,
    authorities: &'a [Artifact],
    envelope: &Envelope,
    approved: &'a mut BTreeMap<(String, String), ApprovedEvent>,
) -> Result<&'a ApprovedEvent, Finding> {
    let refused = |detail| Finding::new(Code::Authority, &envelope.event_kind, 0, detail);
    let key = (envelope.event_kind.clone(), envelope.schema_version.clone());
    match approved.entry(key) {
        std::collections::btree_map::Entry::Occupied(entry) => Ok(entry.into_mut()),
        std::collections::btree_map::Entry::Vacant(slot) => {
            let entry = catalogue.admit(&envelope.event_kind, &envelope.schema_version)?;
            let mut binding = None;
            for artifact in authorities
                .iter()
                .filter(|artifact| artifact.repository == entry.owner)
            {
                let source = corpus.read_pinned(artifact)?;
                let candidate: crate::catalogue::Authority =
                    serde_json::from_str(&source).map_err(|error| refused(error.to_string()))?;
                if candidate.event == envelope.event_kind
                    && candidate.version == envelope.schema_version
                    && binding.replace(artifact).is_some()
                {
                    return Err(refused(
                        "multiple owner bindings for this event version".into(),
                    ));
                }
            }
            let binding = binding.ok_or_else(|| {
                refused("original event version has no pinned owner binding".into())
            })?;
            Ok(slot.insert(ApprovedEvent::load(
                corpus,
                entry,
                &envelope.schema_version,
                binding,
            )?))
        }
    }
}

fn check_original(
    machine: &Machine,
    catalogue: &Catalogue,
    original: &Original,
    approved: &ApprovedEvent,
    envelope: &Envelope,
    value: &Value,
) -> Result<(), (Code, String)> {
    approved
        .check_envelope(value)
        .map_err(|error| (Code::Payload, error))?;
    approved
        .check_payload(&envelope.payload)
        .map_err(|error| (Code::Payload, error))?;
    let entry = catalogue
        .admit(&envelope.event_kind, &envelope.schema_version)
        .map_err(|error| (error.code, error.detail))?;
    let model_revision = Identity {
        kind: "model_revision".into(),
        issuer: machine.pin.machine.clone(),
        issued_id: machine.pin.revision.clone(),
    };
    if original.cut.occurrence != envelope.event_id
        || approved.authority.issuer != envelope.event_id.issuer
        || !approved.authority.consumers.contains(&machine.pin.machine)
        || envelope.producer != entry.producer_role
        || !envelope.producer_identity.is("principal")
        || envelope.producer_identity.issuer != approved.authority.issuer
        || envelope.producer_identity != original.producer
        || !original.cut.valid()
        || envelope.subject_kind != approved.subject
        || !envelope.subject_id.is(&envelope.subject_kind)
        || envelope.subject_id != original.subject
        || envelope.subject_revision != original.subject_revision
        || !envelope.subject_revision.is("revision")
        || envelope.model_revision != model_revision
        || envelope.authority_reference != original.event_authority
        || !envelope.authority_reference.is("evidence")
        || envelope.authority_reference.issuer != approved.authority.issuer
        || envelope.occurred_at != original.occurred_at
        || envelope.observed_at != original.observed_at
        || envelope.payload != original.payload
        || envelope.causation_event_id != original.causation
        || (envelope.causation_event_id.is_none() && !entry.root_eligible)
        || envelope
            .causation_event_id
            .as_ref()
            .is_some_and(|event| !event.is("event"))
        || !envelope
            .evidence_references
            .contains(&envelope.authority_reference)
        || !envelope
            .evidence_references
            .iter()
            .all(|reference| reference.is("evidence"))
        || !machine.consumes.contains(&envelope.event_kind)
        || approved.authority.coordinates.len() != original.coordinates.len()
        || approved
            .authority
            .coordinates
            .iter()
            .any(|field| value.get(field) != original.coordinates.get(field))
    {
        return Err((Code::Authority, "novel occurrence disagrees with its pinned original cut, issuer, model or coordinate evidence".into()));
    }
    if let Some(timestamp) = envelope.payload.get("occurred_at")
        && envelope.occurred_at.get("value") != Some(timestamp)
    {
        return Err((
            Code::Payload,
            "payload occurrence projection differs from the envelope".into(),
        ));
    }
    Ok(())
}

fn advance_reconciliation(
    book: &EvidenceBook,
    record: &Recorded,
    occurrence: &mut Occurrence<'_>,
) -> Result<bool, &'static str> {
    let Some(reference) = &record.reconciliation_ref else {
        return if record.reconciliation == occurrence.intent {
            Ok(false)
        } else {
            Err("unattributed change in original intent disposition")
        };
    };
    let original = occurrence
        .intent
        .as_ref()
        .ok_or("no original intent for this reconciliation")?;
    let next = book
        .reconciliation
        .get(reference)
        .ok_or("reconciliation record is absent from the pinned owner book")?;
    if !original.same_intent(next)
        || record.reconciliation.as_ref() != Some(next)
        || (original.status == IntentStatus::Resolved && next.status != IntentStatus::Resolved)
    {
        return Err(
            "reconciliation does not preserve the original intent and provider progression",
        );
    }
    let continued = original.status == IntentStatus::Pending;
    occurrence.intent = Some(next.clone());
    Ok(continued)
}

/// Replay in recorded order and stop at the first conflicting or divergent row.
#[implements("FR-021-AC-6")]
pub fn compare(
    corpus: &Corpus,
    machine: &Machine,
    catalogue: &Catalogue,
    policy: &Policy,
    trace: &Trace,
) -> Result<Report, Finding> {
    let book: EvidenceBook =
        serde_json::from_str(&corpus.read(&trace.evidence_source)?).map_err(|error| {
            Finding::new(
                Code::Input,
                trace.evidence_source.label(),
                error.line(),
                error.to_string(),
            )
        })?;
    if trace.model != machine.pin
        || Some(&trace.policy) != policy.pin.as_ref()
        || trace.evidence_source.repository != machine.repository
        || policy.evidence_source.as_ref() != Some(&trace.evidence_source)
        || book.machine != machine.pin.machine
        || book.stream != trace.stream
        || book.consumer_scope != trace.consumer_scope
        || book.initial_state != trace.initial_state
        || book.initial_obligations != trace.initial_obligations
        || policy.evidence_owner.as_ref() != Some(&book.owner)
        || !machine.states.contains(&trace.initial_state)
        || trace.stream.is_empty()
        || trace.consumer_scope.is_empty()
        || trace.rows.is_empty()
    {
        return Err(Finding::new(
            Code::Input,
            &trace.stream,
            0,
            "invalid trace scope, owner evidence, governing model or initial state",
        ));
    }
    let mut report = Report::default();
    let mut state = trace.initial_state.clone();
    let mut obligations = trace.initial_obligations.clone();
    let mut occurrences = BTreeMap::<(&str, Identity), Occurrence<'_>>::new();
    let mut approved_events = BTreeMap::new();
    let mut previous_sequence: Option<u64> = None;
    for (index, record) in trace.rows.iter().enumerate() {
        let failure = |code, detail: &str| {
            Finding::new(
                code,
                &trace.stream,
                index + 1,
                format!("sequence {}: {detail}", record.sequence),
            )
        };
        if previous_sequence
            .is_some_and(|previous| previous.checked_add(1) != Some(record.sequence))
            || record.consumer_scope != trace.consumer_scope
            || record.delivery_attempt.is_empty()
        {
            return Err(failure(Code::Input, "unqualified scope or stream sequence"));
        }
        previous_sequence = Some(record.sequence);
        let raw = record.envelope.get();
        let identity: IdentityProjection = serde_json::from_str(raw)
            .map_err(|_| failure(Code::Input, "invalid original event identity"))?;
        if !identity.event_id.is("event") {
            return Err(failure(
                Code::Authority,
                "unqualified original event identity",
            ));
        }
        let key = (record.consumer_scope.as_str(), identity.event_id);
        if let Some(occurrence) = occurrences.get_mut(&key) {
            if occurrence.raw != raw {
                return Err(failure(
                    Code::IdentityConflict,
                    "immutable envelope changed under the original event identity",
                ));
            }
            if let Some(field) = first_difference(&occurrence.outcome, &record.observed) {
                return Err(failure(Code::Divergence, field));
            }
            if record.new_move.is_some() || !record.new_effects.is_empty() {
                return Err(failure(
                    Code::Divergence,
                    "exact replay made a new move or issued new effects",
                ));
            }
            let continued = advance_reconciliation(&book, record, occurrence)
                .map_err(|detail| failure(Code::Divergence, detail))?;
            report.reconciled += usize::from(continued);
            report.redelivered += 1;
            continue;
        }
        let envelope: Envelope = serde_json::from_str(raw).map_err(|error| {
            failure(
                Code::Payload,
                &format!("incomplete novel envelope: {error}"),
            )
        })?;
        let value: Value = serde_json::from_str(raw)
            .map_err(|error| failure(Code::Payload, &format!("invalid novel envelope: {error}")))?;
        let original = book
            .cuts
            .get(&record.evidence_cut)
            .filter(|original| original.cut.id == record.evidence_cut)
            .ok_or_else(|| {
                failure(
                    Code::Authority,
                    "original-cut evidence is absent from the pinned owner book",
                )
            })?;
        if envelope.event_kind != original.event_kind
            || envelope.schema_version != original.schema_version
        {
            return Err(failure(
                Code::Authority,
                "event kind or wire version differs from the pinned original cut",
            ));
        }
        let approved = approve(
            catalogue,
            corpus,
            &trace.event_authorities,
            &envelope,
            &mut approved_events,
        )
        .map_err(|error| failure(error.code, &error.detail))?;
        check_original(machine, catalogue, original, approved, &envelope, &value)
            .map_err(|(code, detail)| failure(code, &detail))?;
        let input = SelectionInput {
            state: state.clone(),
            actor: original.actor.clone(),
            event: envelope.event_kind,
            cut: original.cut.clone(),
            evidence: original.statements.clone(),
            obligations: obligations.clone(),
        };
        let mut expected = machine.select(&input, policy);
        let intent = &original.original_intent;
        let mut committed = expected.row.clone();
        if intent.is_some() {
            committed = None;
            expected.state.clone_from(&state);
            expected.emitted_events.clear();
            expected.obligations.clone_from(&obligations);
        }
        if let Some(field) = first_difference(&expected, &record.observed) {
            let mut error = failure(Code::Divergence, field);
            error.row.clone_from(&expected.row);
            return Err(error);
        }
        if record.new_move != committed || record.new_effects != expected.effects {
            return Err(failure(
                Code::Divergence,
                "new move or newly issued effects differ",
            ));
        }
        if record.reconciliation_ref.is_some()
            || record.reconciliation != *intent
            || intent.as_ref().is_some_and(|intent| {
                intent.status != IntentStatus::Pending
                    || !intent.intent.is("effect_intent")
                    || intent.intent.issuer != machine.owner
                    || intent.provider.is_empty()
                    || !expected.effects.contains(&intent.effect)
                    || intent.event != original.cut.occurrence
            })
        {
            return Err(failure(
                Code::Divergence,
                "unqualified original effect intent",
            ));
        }
        state.clone_from(&expected.state);
        obligations.clone_from(&expected.obligations);
        occurrences.insert(
            key,
            Occurrence {
                raw,
                outcome: expected,
                intent: intent.clone(),
            },
        );
        report.selected += 1;
    }
    Ok(report)
}
