//! Original-cut assertions shared by conformance, selection and replay.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::{Machine, Policy, Row};

/// Issuer-qualified occurrence or evidence identity.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    /// Identity kind.
    pub kind: String,
    /// Issuing authority instance.
    pub issuer: String,
    /// Immutable ID at that authority.
    pub issued_id: String,
}

impl Identity {
    pub(crate) fn is(&self, kind: &str) -> bool {
        self.kind == kind && !self.issuer.is_empty() && !self.issued_id.is_empty()
    }
}

/// Immutable original scope of an evidence observation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    /// Evidence snapshot ID.
    pub id: String,
    /// Exact issuer-qualified occurrence.
    pub occurrence: Identity,
    /// Exact case identity.
    pub case: Identity,
    /// Original case revision.
    pub case_revision: String,
    /// Original native session generation.
    pub session_generation: String,
    /// Concrete original actor principal.
    pub principal: Identity,
}

impl Cut {
    pub(crate) fn valid(&self) -> bool {
        !self.id.is_empty()
            && self.occurrence.is("event")
            && self.case.is("case")
            && self.principal.is("principal")
            && !self.case_revision.is_empty()
            && !self.session_generation.is_empty()
    }
}

/// Recorded three-valued result, meaningful only in a qualified assertion.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Truth {
    /// Verified true.
    True,
    /// Verified false.
    False,
    /// Missing, stale or contradictory evidence.
    #[default]
    Unknown,
}

/// An owner assertion attributable to an immutable cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Assertion<T> {
    /// Contract authority making the assertion.
    pub owner: String,
    /// Subject of the assertion.
    pub cut: Cut,
    /// Original observation identity from that owner.
    pub record: Identity,
    /// Owner's projected result.
    pub value: T,
}

impl<T> Assertion<T> {
    pub(crate) fn at(&self, owner: &str, cut: &Cut) -> Option<&T> {
        (cut.valid()
            && self.cut == *cut
            && self.owner == owner
            && self.record.is("evidence")
            && self.record.issuer == owner)
            .then_some(&self.value)
    }

    pub(crate) fn synthetic(owner: &str, cut: &Cut, label: &str, value: T) -> Self {
        Self {
            owner: owner.into(),
            cut: cut.clone(),
            record: Identity {
                kind: "evidence".into(),
                issuer: owner.into(),
                issued_id: label.into(),
            },
            value,
        }
    }
}

/// A required fact and the source that verified it.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    /// Exact named fact.
    pub fact: String,
    /// Authority declared for that fact.
    pub authority: String,
    /// Exact declared freshness rule, where applicable.
    pub freshness_rule: Option<String>,
}

/// Original qualified guard result and its source facts.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GuardResult {
    /// Truth projected at the original cut.
    pub truth: Truth,
    /// Per-fact owner observations at the same cut.
    pub facts: Vec<Assertion<Fact>>,
}

/// Resume readback at the original cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Resume {
    /// Current registration for an owner-declared wait.
    Registered {
        /// Identity of the declared wait rule.
        rule: String,
        /// Original authority-issued wait registration.
        registration: Identity,
        /// Exact event on which this registration can resume.
        event: String,
    },
    /// The original authority established absence of a live resume.
    Absent,
}

/// Exact machine-local wait rule in the pinned owner policy.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WaitRule {
    /// Stable rule identity.
    pub id: String,
    /// State where the wait is applicable.
    pub state: String,
    /// Original event for which to check the registration.
    pub event: String,
    /// Registered resume event.
    pub resume_event: String,
    /// Authority that owns this registration.
    pub owner: String,
}

/// Original-cut expected effect set for one selected row.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedEffects {
    /// Exact operating row.
    pub row: String,
    /// Effects expected at this cut, including a verified empty set.
    pub effects: BTreeSet<String>,
}

/// Original qualified projections referenced by a trace or synthesized by the generator.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Statements {
    /// Actor authority result.
    pub authority: Option<Assertion<Truth>>,
    /// Guard results by named clause.
    pub guards: BTreeMap<String, Assertion<GuardResult>>,
    /// Terminal eligibility predicate.
    pub terminal: Option<Assertion<Truth>>,
    /// Live resume readback.
    pub resume: Option<Assertion<Resume>>,
    /// Exact expected effect outcomes by operating row.
    pub effects: BTreeMap<String, Assertion<ExpectedEffects>>,
}

/// Evidence snapshot consumed by the pure model.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionInput {
    /// Current lifecycle state.
    pub state: String,
    /// Machine-local actor.
    pub actor: String,
    /// Canonical event being considered.
    pub event: String,
    /// Original cut of all statements.
    pub cut: Cut,
    /// Owner statements to verify.
    pub evidence: Statements,
    /// Outstanding obligations in the pre-state.
    pub obligations: BTreeSet<String>,
}

pub(crate) fn truth(assertion: Option<&Assertion<Truth>>, owner: &str, cut: &Cut) -> Truth {
    assertion
        .and_then(|assertion| assertion.at(owner, cut))
        .copied()
        .unwrap_or_default()
}

impl SelectionInput {
    pub(crate) fn guard(&self, machine: &Machine, clause: &str) -> Truth {
        let Some(required) = machine.guards.get(clause) else {
            return Truth::Unknown;
        };
        let Some(result) = self
            .evidence
            .guards
            .get(clause)
            .and_then(|claim| claim.at(&machine.owner, &self.cut))
        else {
            return Truth::Unknown;
        };
        let valid: BTreeSet<_> = result
            .facts
            .iter()
            .filter_map(|proof| proof.at(&proof.value.authority, &self.cut))
            .cloned()
            .collect();
        if valid == *required && valid.len() == result.facts.len() {
            result.truth
        } else {
            Truth::Unknown
        }
    }

    pub(crate) fn expected_effects(
        &self,
        machine: &Machine,
        row: &Row,
    ) -> Option<BTreeSet<String>> {
        if row.effects.is_empty() && !self.evidence.effects.contains_key(&row.id) {
            return Some(BTreeSet::new());
        }
        let expected = self
            .evidence
            .effects
            .get(&row.id)?
            .at(&machine.owner, &self.cut)?;
        (expected.row == row.id && expected.effects.is_subset(&row.effects))
            .then(|| expected.effects.clone())
    }

    pub(crate) fn resume(&self, machine: &Machine, policy: &Policy) -> Option<&Resume> {
        let statement = self.evidence.resume.as_ref()?;
        match &statement.value {
            Resume::Absent => {
                let owner = policy
                    .waits
                    .iter()
                    .find(|wait| wait.state == self.state && wait.event == self.event)
                    .map_or(machine.owner.as_str(), |wait| wait.owner.as_str());
                statement.at(owner, &self.cut)
            }
            Resume::Registered {
                rule,
                registration,
                event,
            } => {
                let declared = policy.waits.iter().find(|wait| {
                    wait.id == *rule
                        && wait.state == self.state
                        && wait.event == self.event
                        && wait.resume_event == *event
                })?;
                if registration.is("wait") && registration.issuer == declared.owner {
                    statement.at(&declared.owner, &self.cut)
                } else {
                    None
                }
            }
        }
    }
}
