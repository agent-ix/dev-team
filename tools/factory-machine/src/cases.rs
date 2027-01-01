//! Generate deterministic observable expectations for independent adapters.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::model::{Machine, ModelPin, ObligationRules, Outcome, Resume, SelectionInput, Truth};
use crate::{Code, Finding};

/// The stable case adapter boundary.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Machine and common contract identity and revisions.
    pub model: ModelPin,
    /// All canonical rows the cases exercise.
    pub coverage: BTreeSet<String>,
    /// Declared rows for which the generated inputs never select a move.
    pub unexercised: BTreeSet<String>,
    /// Generated inputs and expected outputs.
    pub cases: Vec<Case>,
}

/// One generated example.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// Stable case identifier within the manifest.
    pub id: String,
    /// Attributable rows (also present for false, unknown and overlap controls).
    pub rows: Vec<String>,
    /// Evidence inputs for the adapter.
    pub input: SelectionInput,
    /// Model oracle result.
    pub expected: Outcome,
}

/// Independent fixture or implementation observations keyed by case.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observations {
    /// Exact model revision selected by the adapter.
    pub model: ModelPin,
    /// Results for the supplied case identities.
    pub results: BTreeMap<String, Outcome>,
}

/// Generate positive, negative, ambiguity and completeness cases.
#[implements("FR-021-AC-3")]
pub fn generate(machine: &Machine, rules: &ObligationRules) -> Manifest {
    let mut manifest = Manifest {
        model: machine.pin.clone(),
        coverage: BTreeSet::new(),
        unexercised: BTreeSet::new(),
        cases: Vec::new(),
    };
    let mut groups = BTreeSet::new();
    for row in &machine.rows {
        groups.insert((&row.from, &row.actor, &row.event));
    }
    for (state, actor, event) in groups {
        let candidates = machine.applicable(state, actor, event);
        let rows: Vec<_> = candidates.iter().map(|row| row.id.clone()).collect();
        manifest.coverage.extend(rows.iter().cloned());
        let guards: BTreeSet<_> = candidates
            .iter()
            .filter_map(|row| row.guard.as_deref())
            .collect();
        let base = SelectionInput {
            state: state.clone(),
            actor: actor.clone(),
            event: event.clone(),
            authority: Truth::True,
            guards: guards
                .iter()
                .map(|guard| ((*guard).into(), Truth::False))
                .collect(),
            terminal: Truth::False,
            resume: Resume::Absent,
            obligations: BTreeSet::new(),
        };
        let prefix = format!("group/{}", rows[0]);
        let mut add = |name: &str, input: SelectionInput| {
            let expected = machine.select(&input, rules);
            manifest.cases.push(Case {
                id: format!("{prefix}/{name}"),
                rows: rows.clone(),
                input,
                expected,
            });
        };
        add("all-false", base.clone());
        let mut untrusted = base.clone();
        untrusted.authority = Truth::Unknown;
        add("authority-unknown", untrusted);
        for guard in &guards {
            let mut true_input = base.clone();
            true_input.guards.insert((*guard).into(), Truth::True);
            add(&format!("true/{guard}"), true_input.clone());
            let mut unknown = base.clone();
            unknown.guards.insert((*guard).into(), Truth::Unknown);
            add(&format!("unknown/{guard}"), unknown);
            for other in guards.iter().filter(|other| *other > guard) {
                let mut overlap = true_input.clone();
                overlap.guards.insert((*other).into(), Truth::True);
                add(&format!("overlap/{guard}/{other}"), overlap);
                let mut held = true_input.clone();
                held.guards.insert((*other).into(), Truth::Unknown);
                add(&format!("true-with-unknown/{guard}/{other}"), held);
            }
        }
    }
    if let Some((actor, _)) = machine.actors.first_key_value() {
        for state in &machine.states {
            let anchor = machine
                .rows
                .iter()
                .find(|row| row.from == *state || row.to == *state);
            for (label, terminal, resume) in [
                ("unhandled", Truth::False, Resume::Absent),
                ("waiting", Truth::False, Resume::Registered),
                ("terminal-evidence", Truth::True, Resume::Absent),
                ("resume-unknown", Truth::True, Resume::Unknown),
            ] {
                let input = SelectionInput {
                    state: state.clone(),
                    actor: actor.clone(),
                    event: String::new(),
                    authority: Truth::True,
                    guards: BTreeMap::new(),
                    terminal,
                    resume,
                    obligations: BTreeSet::new(),
                };
                manifest.cases.push(Case {
                    id: format!("state/{state}/{label}"),
                    rows: anchor.into_iter().map(|row| row.id.clone()).collect(),
                    expected: machine.select(&input, rules),
                    input,
                });
            }
        }
    }
    let selected: BTreeSet<_> = manifest
        .cases
        .iter()
        .filter_map(|case| case.expected.row.clone())
        .collect();
    manifest.unexercised = manifest.coverage.difference(&selected).cloned().collect();
    manifest
}

impl Manifest {
    /// Compare complete independent observations and identify missing or wrong cases.
    #[implements("FR-021-AC-3")]
    pub fn compare(&self, observed: &Observations) -> Vec<Finding> {
        if self.model != observed.model {
            return vec![Finding::new(
                Code::Conformance,
                &self.model.machine,
                0,
                "adapter model revision differs",
            )];
        }
        let mut findings: Vec<_> = self
            .unexercised
            .iter()
            .map(|row| {
                Finding::new(
                    Code::Conformance,
                    &self.model.machine,
                    0,
                    "no generated case selects this canonical row",
                )
                .at_row(row)
            })
            .collect();
        for case in &self.cases {
            if observed.results.get(&case.id) != Some(&case.expected) {
                let mut finding = Finding::new(
                    Code::Conformance,
                    &self.model.machine,
                    0,
                    format!("missing or different result for {}", case.id),
                );
                finding.row = case.rows.first().cloned();
                findings.push(finding);
            }
        }
        for id in observed.results.keys() {
            if !self.cases.iter().any(|case| case.id == *id) {
                findings.push(Finding::new(
                    Code::Conformance,
                    &self.model.machine,
                    0,
                    format!("unexpected observation {id}"),
                ));
            }
        }
        findings
    }
}
