//! Generate deterministic observable expectations for independent adapters.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::evidence::{
    Assertion, Cut, ExpectedEffects, GuardResult, Identity, Resume, SelectionInput, Statements,
    Truth,
};
use crate::model::{Machine, ModelPin, Outcome, Policy, Row};
use crate::quire::Artifact;
use crate::{Code, Finding};

/// All governing inputs of a generated case set.
#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConformancePin {
    /// Exact machine and common contract pin.
    pub model: ModelPin,
    /// Exact selected owner policy, when declared.
    pub policy: Option<Artifact>,
    /// Stable case recipe identity.
    pub recipe: String,
}

/// The stable case adapter boundary.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Exact governing inputs of these cases.
    pub identity: ConformancePin,
    /// All canonical rows the cases address.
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
    /// Attributable rows.
    pub rows: Vec<String>,
    /// Synthetic owner evidence inputs for the adapter.
    pub input: SelectionInput,
    /// Model oracle result.
    pub expected: Outcome,
}

/// Independent fixture or implementation observations keyed by case.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observations {
    /// Exact governing inputs selected by the adapter.
    pub identity: ConformancePin,
    /// Results for the supplied case identities.
    pub results: BTreeMap<String, Outcome>,
}

fn identity(kind: &str, issuer: &str, issued_id: &str) -> Identity {
    Identity {
        kind: kind.into(),
        issuer: issuer.into(),
        issued_id: issued_id.into(),
    }
}

fn synthetic(
    machine: &Machine,
    state: &str,
    actor: &str,
    event: &str,
    label: &str,
) -> SelectionInput {
    let cut = Cut {
        id: label.into(),
        occurrence: identity("event", "case-generator", label),
        case: identity("case", &machine.owner, "generator-case"),
        case_revision: "case-v1".into(),
        session_generation: "session-v1".into(),
        principal: identity("principal", &machine.owner, actor),
    };
    let assertions = Statements {
        authority: machine
            .actors
            .get(actor)
            .map(|owner| Assertion::synthetic(owner, &cut, "actor", Truth::True)),
        terminal: Some(Assertion::synthetic(
            &machine.owner,
            &cut,
            "terminal",
            Truth::False,
        )),
        resume: Some(Assertion::synthetic(
            &machine.owner,
            &cut,
            "resume",
            Resume::Absent,
        )),
        ..Statements::default()
    };
    SelectionInput {
        state: state.into(),
        actor: actor.into(),
        event: event.into(),
        cut,
        evidence: assertions,
        obligations: BTreeSet::new(),
    }
}

fn guard(input: &mut SelectionInput, machine: &Machine, clause: &str, truth: Truth) {
    let facts = machine
        .guards
        .get(clause)
        .into_iter()
        .flatten()
        .map(|fact| Assertion::synthetic(&fact.authority, &input.cut, &fact.fact, fact.clone()))
        .collect();
    let claim = Assertion::synthetic(
        &machine.owner,
        &input.cut,
        clause,
        GuardResult { truth, facts },
    );
    input.evidence.guards.insert(clause.into(), claim);
}

fn effects(input: &mut SelectionInput, machine: &Machine, row: &Row, effects: BTreeSet<String>) {
    input.evidence.effects.insert(
        row.id.clone(),
        Assertion::synthetic(
            &machine.owner,
            &input.cut,
            &row.id,
            ExpectedEffects {
                row: row.id.clone(),
                effects,
            },
        ),
    );
}

fn set_absence(input: &mut SelectionInput, machine: &Machine, policy: &Policy) {
    let owner = policy
        .waits
        .iter()
        .find(|wait| wait.state == input.state && wait.event == input.event)
        .map_or(machine.owner.as_str(), |wait| wait.owner.as_str());
    input.evidence.resume = Some(Assertion::synthetic(
        owner,
        &input.cut,
        "absence",
        Resume::Absent,
    ));
}

fn add_case(
    manifest: &mut Manifest,
    machine: &Machine,
    policy: &Policy,
    id: String,
    rows: &[String],
    input: SelectionInput,
) {
    let expected = machine.select(&input, policy);
    manifest.cases.push(Case {
        id,
        rows: rows.to_vec(),
        input,
        expected,
    });
}

/// Generate positive, negative, ambiguity and completeness cases.
#[implements("FR-021-AC-3")]
pub fn generate(machine: &Machine, policy: &Policy) -> Manifest {
    let mut manifest = Manifest {
        identity: ConformancePin {
            model: machine.pin.clone(),
            policy: policy.pin.clone(),
            recipe: "FR-021/cases/v2".into(),
        },
        coverage: BTreeSet::new(),
        unexercised: BTreeSet::new(),
        cases: Vec::new(),
    };
    let groups: BTreeSet<_> = machine
        .rows
        .iter()
        .map(|row| (&row.from, &row.actor, &row.event))
        .collect();
    for (state, actor, event) in groups {
        let candidates = machine.applicable(state, actor, event);
        let rows: Vec<_> = candidates.iter().map(|row| row.id.clone()).collect();
        manifest.coverage.extend(rows.iter().cloned());
        let Some(first) = rows.first() else { continue };
        let guards: BTreeSet<_> = candidates
            .iter()
            .filter_map(|row| row.guard.as_deref())
            .collect();
        let prefix = format!("group/{first}");
        let mut base = synthetic(machine, state, actor, event, &prefix);
        set_absence(&mut base, machine, policy);
        for name in &guards {
            guard(&mut base, machine, name, Truth::False);
        }
        for row in &candidates {
            effects(&mut base, machine, row, row.effects.clone());
        }
        let add = |manifest: &mut Manifest, name: &str, input: SelectionInput| {
            add_case(
                manifest,
                machine,
                policy,
                format!("{prefix}/{name}"),
                &rows,
                input,
            );
        };
        add(&mut manifest, "all-false", base.clone());
        let mut untrusted = base.clone();
        untrusted.evidence.authority = None;
        add(&mut manifest, "authority-unqualified", untrusted);
        for name in &guards {
            let mut yes = base.clone();
            guard(&mut yes, machine, name, Truth::True);
            add(&mut manifest, &format!("true/{name}"), yes.clone());
            for selected in candidates
                .iter()
                .filter(|row| row.guard.as_deref() == Some(name) && !row.effects.is_empty())
            {
                let mut empty = yes.clone();
                effects(&mut empty, machine, selected, BTreeSet::new());
                add(&mut manifest, &format!("no-effects/{}", selected.id), empty);
                let mut unresolved = yes.clone();
                unresolved.evidence.effects.remove(&selected.id);
                add(
                    &mut manifest,
                    &format!("missing-effects/{}", selected.id),
                    unresolved,
                );
            }
            let mut stale = yes.clone();
            if let Some(claim) = stale.evidence.guards.get_mut(*name) {
                for fact in &mut claim.value.facts {
                    fact.cut.case_revision = "stale-case".into();
                }
            }
            add(&mut manifest, &format!("stale-fact/{name}"), stale);
            let mut unknown = base.clone();
            guard(&mut unknown, machine, name, Truth::Unknown);
            add(&mut manifest, &format!("unknown/{name}"), unknown);
            for other in guards.iter().filter(|other| *other > name) {
                let mut overlap = yes.clone();
                guard(&mut overlap, machine, other, Truth::True);
                add(&mut manifest, &format!("overlap/{name}/{other}"), overlap);
                let mut held = yes.clone();
                guard(&mut held, machine, other, Truth::Unknown);
                add(
                    &mut manifest,
                    &format!("true-with-unknown/{name}/{other}"),
                    held,
                );
            }
        }
        for wait in policy
            .waits
            .iter()
            .filter(|wait| wait.state == *state && wait.event == *event)
        {
            let mut waiting = base.clone();
            waiting.evidence.resume = Some(Assertion::synthetic(
                &wait.owner,
                &waiting.cut,
                "registered-resume",
                Resume::Registered {
                    rule: wait.id.clone(),
                    registration: identity("wait", &wait.owner, "original-registration"),
                    event: wait.resume_event.clone(),
                },
            ));
            add(&mut manifest, "current-wait", waiting.clone());
            let mut stale = waiting.clone();
            if let Some(resume) = &mut stale.evidence.resume {
                resume.cut.session_generation = "stale-generation".into();
            }
            add(&mut manifest, "stale-wait", stale);
            let mut unrelated = waiting.clone();
            if let Some(Assertion {
                value: Resume::Registered { event, .. },
                ..
            }) = &mut unrelated.evidence.resume
            {
                *event = "ix://case-generator/other/unrelated".into();
            }
            add(&mut manifest, "unrelated-wait", unrelated);
            waiting.evidence.resume = None;
            add(&mut manifest, "missing-wait", waiting);
        }
    }
    if let Some(((actor, _), event)) = machine
        .actors
        .first_key_value()
        .zip(machine.consumes.first())
    {
        for state in &machine.states {
            if !machine.applicable(state, actor, event).is_empty() {
                continue;
            }
            let rows: Vec<_> = machine
                .rows
                .iter()
                .find(|row| row.from == *state || row.to == *state)
                .into_iter()
                .map(|row| row.id.clone())
                .collect();
            let id = format!("state/{state}");
            let mut input = synthetic(machine, state, actor, event, &id);
            add_case(
                &mut manifest,
                machine,
                policy,
                format!("{id}/unhandled"),
                &rows,
                input.clone(),
            );
            input.evidence.terminal = Some(Assertion::synthetic(
                &machine.owner,
                &input.cut,
                "terminal-verified",
                Truth::True,
            ));
            add_case(
                &mut manifest,
                machine,
                policy,
                format!("{id}/terminal-evidence"),
                &rows,
                input.clone(),
            );
            input.evidence.resume = None;
            add_case(
                &mut manifest,
                machine,
                policy,
                format!("{id}/resume-unqualified"),
                &rows,
                input,
            );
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
        let machine = &self.identity.model.machine;
        if self.identity != observed.identity {
            return vec![Finding::new(
                Code::Conformance,
                machine,
                0,
                "adapter conformance identity differs",
            )];
        }
        let known: BTreeSet<_> = self.cases.iter().map(|case| case.id.as_str()).collect();
        let mut findings: Vec<_> = self
            .unexercised
            .iter()
            .map(|row| {
                Finding::new(
                    Code::Conformance,
                    machine,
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
                    machine,
                    0,
                    format!("missing or different result for {}", case.id),
                );
                finding.row = observed
                    .results
                    .get(&case.id)
                    .and_then(|outcome| outcome.row.clone())
                    .or_else(|| case.expected.row.clone());
                findings.push(finding);
            }
        }
        for id in observed.results.keys() {
            if !known.contains(id.as_str()) {
                let mut finding = Finding::new(
                    Code::Conformance,
                    machine,
                    0,
                    format!("unexpected observation {id}"),
                );
                finding.row = observed
                    .results
                    .get(id)
                    .and_then(|outcome| outcome.row.clone());
                findings.push(finding);
            }
        }
        findings
    }
}

#[cfg(test)]
mod tests {
    use super::{Observations, generate};
    use crate::model::{Decision, Machine, ModelPin, Outcome, Policy, Row};
    use ix_trace_rs::trace;
    use std::collections::{BTreeMap, BTreeSet};

    fn machine(effect: &str) -> Machine {
        Machine {
            pin: ModelPin {
                machine: "ix://fixture/M25".into(),
                revision: "revision".into(),
                common_revision: "common".into(),
            },
            owner: "ix://fixture/owner".into(),
            repository: "fixture".into(),
            guards: BTreeMap::new(),
            artifact: "fixture:machine.md".into(),
            initial: "Ready".into(),
            states: BTreeSet::from(["Ready".into(), "Requested".into()]),
            terminal: BTreeSet::from(["Requested".into()]),
            actors: BTreeMap::from([("launcher".into(), "ix://fixture/launcher".into())]),
            consumes: BTreeSet::from(["ix://fixture/E010".into()]),
            raises: BTreeSet::new(),
            rows: vec![Row {
                id: "M25-T01".into(),
                line: 1,
                from: "Ready".into(),
                to: "Requested".into(),
                actor: "launcher".into(),
                event: "ix://fixture/E010".into(),
                guard: None,
                effects: BTreeSet::from([effect.into()]),
                emits: Vec::new(),
            }],
        }
    }

    #[test]
    #[trace("FR-021-AC-3")]
    fn omitted_transition_and_changed_effect_fail_on_the_exact_row() {
        let original = machine("ix://fixture/effect");
        let policy = Policy::default();
        let mut manifest = generate(&original, &policy);
        let case_id = manifest
            .cases
            .iter()
            .find(|case| case.id == "group/M25-T01/all-false")
            .expect("unconditional row case")
            .id
            .clone();
        let expected = Outcome {
            decision: Decision::Move,
            row: Some("M25-T01".into()),
            state: "Requested".into(),
            effects: BTreeSet::from(["ix://fixture/effect".into()]),
            emitted_events: Vec::new(),
            obligations: BTreeSet::new(),
        };
        assert_eq!(
            manifest
                .cases
                .iter()
                .find(|case| case.id == case_id)
                .expect("unconditional row case")
                .expected,
            expected
        );
        manifest.cases.retain(|case| case.id == case_id);
        manifest.coverage = BTreeSet::from(["M25-T01".into()]);
        manifest.unexercised.clear();
        let observations = Observations {
            identity: manifest.identity.clone(),
            results: BTreeMap::from([(case_id, expected)]),
        };
        assert!(manifest.compare(&observations).is_empty());

        let mut omitted = generate(
            &Machine {
                rows: Vec::new(),
                ..machine("ix://fixture/effect")
            },
            &policy,
        );
        omitted
            .cases
            .retain(|case| case.id != "group/M25-T01/all-false");
        let missing = omitted.compare(&observations);
        assert!(missing.iter().any(|finding| {
            finding.code == crate::Code::Conformance && finding.row.as_deref() == Some("M25-T01")
        }));

        let changed_effect = generate(&machine("ix://fixture/wrong-effect"), &policy);
        let changed = changed_effect.compare(&observations);
        assert!(changed.iter().any(|finding| {
            finding.code == crate::Code::Conformance
                && finding.row.as_deref() == Some("M25-T01")
                && finding.detail.contains("group/M25-T01/all-false")
        }));
        assert_eq!(
            serde_json::to_value(generate(&original, &policy)).unwrap(),
            serde_json::to_value(generate(&original, &policy)).unwrap()
        );
    }

    #[test]
    #[trace("FR-021-AC-3")]
    fn mismatch_diagnostic_uses_the_observed_nonfirst_row() {
        let mut manifest = generate(&machine("ix://fixture/effect"), &Policy::default());
        let case = manifest
            .cases
            .iter_mut()
            .find(|case| case.expected.row.as_deref() == Some("M25-T01"))
            .unwrap();
        let case_id = case.id.clone();
        case.rows = vec!["M25-T01".into(), "M25-T99".into()];
        let mut actual = case.expected.clone();
        actual.row = Some("M25-T99".into());
        actual.effects = BTreeSet::from(["ix://fixture/wrong-effect".into()]);
        manifest.cases.retain(|case| case.id == case_id);
        manifest.coverage = BTreeSet::from(["M25-T01".into()]);
        manifest.unexercised.clear();
        let findings = manifest.compare(&Observations {
            identity: manifest.identity.clone(),
            results: BTreeMap::from([(case_id, actual)]),
        });
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].row.as_deref(), Some("M25-T99"));
    }
}
