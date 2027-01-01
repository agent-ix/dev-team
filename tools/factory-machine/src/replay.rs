//! Compare recorded data against a pinned machine without running effects.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, value::RawValue};

use crate::catalogue::Catalogue;
use crate::model::{Machine, ModelPin, ObligationRules, Outcome, Resume, SelectionInput, Truth};
use crate::{Code, Finding};

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
struct Identity {
    kind: String,
    issuer: String,
    issued_id: String,
}

#[derive(Deserialize)]
struct IdentityProjection {
    event_id: Identity,
}

#[derive(Deserialize)]
struct EnvelopeProjection {
    event_kind: String,
    schema_version: String,
    payload: Value,
}

/// A sanitized recording attributed to one exact model.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Trace {
    /// Exact owning machine model and common revision.
    pub model: ModelPin,
    /// Stable stream identity.
    pub stream: String,
    /// Exact durable consumer scope for this recording.
    pub consumer_scope: String,
    /// Source of the original cut and issuer readbacks.
    pub evidence_source: String,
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
    /// Attributed authenticated issuer at the original cut.
    pub verified_issuer: String,
    /// Source identity of the evidence cut.
    pub evidence_cut: String,
    /// Delivery attempt, outside the immutable envelope.
    pub delivery_attempt: String,
    /// Captured original JSON envelope, including exact wire encoding.
    pub envelope: Box<RawValue>,
    /// Actor from the original decision evidence.
    pub actor: String,
    /// Actor authority at the original cut.
    pub authority: Truth,
    /// Guard evidence at that cut.
    pub guards: BTreeMap<String, Truth>,
    /// Terminal predicate evidence.
    pub terminal: Truth,
    /// Recorded resume readback.
    pub resume: Resume,
    /// Recorded disposition and resulting effects, state and obligations.
    pub observed: Outcome,
    /// New transition observed on this delivery, if any.
    pub new_move: Option<String>,
    /// Newly issued effects observed on this delivery.
    pub new_effects: BTreeSet<String>,
}

#[derive(Default, Debug, Serialize)]
/// The counts of novel and redelivered events compared.
pub struct Report {
    /// Occurrences that entered the selector.
    pub selected: usize,
    /// Exact replays that returned an original disposition.
    pub redelivered: usize,
}

fn first_difference(expected: &Outcome, actual: &Outcome) -> Option<&'static str> {
    if expected.decision != actual.decision {
        Some("decision")
    } else if expected.row != actual.row {
        Some("selected row")
    } else if expected.state != actual.state {
        Some("state")
    } else if expected.effects != actual.effects {
        Some("effects")
    } else if expected.emitted_events != actual.emitted_events {
        Some("emitted events")
    } else if expected.obligations != actual.obligations {
        Some("outstanding obligations")
    } else {
        None
    }
}

/// Replay in recorded order and stop at the first conflicting or divergent row.
#[implements("FR-021-AC-6")]
pub fn compare(
    machine: &Machine,
    catalogue: &Catalogue,
    rules: &ObligationRules,
    trace: &Trace,
) -> Result<Report, Finding> {
    if trace.model != machine.pin
        || !machine.states.contains(&trace.initial_state)
        || trace.stream.is_empty()
        || trace.consumer_scope.is_empty()
        || trace.evidence_source.is_empty()
        || trace.rows.is_empty()
    {
        return Err(Finding::new(
            Code::Input,
            &trace.stream,
            0,
            "invalid trace scope, model revision, initial state or absent rows",
        ));
    }
    let mut report = Report::default();
    let mut state = trace.initial_state.clone();
    let mut obligations = trace.initial_obligations.clone();
    let mut occurrences = BTreeMap::<(&str, Identity), (&str, Outcome)>::new();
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
            || record.evidence_cut.is_empty()
            || record.delivery_attempt.is_empty()
        {
            return Err(failure(
                Code::Input,
                "unqualified evidence cut, scope or stream sequence",
            ));
        }
        previous_sequence = Some(record.sequence);
        let raw = record.envelope.get();
        let identity: IdentityProjection = serde_json::from_str(raw)
            .map_err(|_| failure(Code::Input, "invalid original event identity"))?;
        if identity.event_id.kind != "event"
            || identity.event_id.issuer.is_empty()
            || identity.event_id.issued_id.is_empty()
            || identity.event_id.issuer != record.verified_issuer
        {
            return Err(failure(
                Code::Authority,
                "unqualified original issuer or event identity",
            ));
        }
        let key = (record.consumer_scope.as_str(), identity.event_id);
        if let Some((original, expected)) = occurrences.get(&key) {
            if *original != raw {
                return Err(failure(
                    Code::IdentityConflict,
                    "immutable envelope changed under the original event identity",
                ));
            }
            if let Some(field) = first_difference(expected, &record.observed) {
                return Err(failure(Code::Divergence, field));
            }
            if record.new_move.is_some() || !record.new_effects.is_empty() {
                return Err(failure(
                    Code::Divergence,
                    "exact replay made a new move or issued new effects",
                ));
            }
            report.redelivered += 1;
            continue;
        }

        let envelope: EnvelopeProjection = serde_json::from_str(raw)
            .map_err(|_| failure(Code::Input, "missing event kind, schema version or payload"))?;
        catalogue
            .admit(&envelope.event_kind, &envelope.schema_version)
            .map_err(|finding| failure(finding.code, &finding.detail))?;
        if !envelope.payload.is_object() || !machine.consumes.contains(&envelope.event_kind) {
            return Err(failure(
                Code::Payload,
                "event is outside the declared inputs or its payload is not an object",
            ));
        }
        let input = SelectionInput {
            state: state.clone(),
            actor: record.actor.clone(),
            event: envelope.event_kind,
            authority: record.authority,
            guards: record.guards.clone(),
            terminal: record.terminal,
            resume: record.resume,
            obligations: obligations.clone(),
        };
        let expected = machine.select(&input, rules);
        if let Some(field) = first_difference(&expected, &record.observed) {
            let mut error = failure(Code::Divergence, field);
            error.row.clone_from(&expected.row);
            return Err(error);
        }
        if record.new_move != expected.row || record.new_effects != expected.effects {
            return Err(failure(
                Code::Divergence,
                "new move or newly issued effects differ",
            ));
        }
        state.clone_from(&expected.state);
        obligations.clone_from(&expected.obligations);
        occurrences.insert(key, (raw, expected));
        report.selected += 1;
    }
    Ok(report)
}
