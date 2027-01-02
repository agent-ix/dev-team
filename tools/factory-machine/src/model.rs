//! Shared machine representation and FR-020 transition selection.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::evidence::{Fact, Resume, SelectionInput, Truth, WaitRule, truth};
use crate::quire::{Artifact, Corpus, qualify};
use crate::{Code, Finding};

/// Identity of the exact artifact revision used by a check.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModelPin {
    /// Canonical semantic identity.
    pub machine: String,
    /// Git revision of the machine declaration.
    pub revision: String,
    /// Approved common contract revision.
    pub common_revision: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Operating {
    owner: String,
    subject: String,
    common_contract: String,
    common_revision: String,
    initial_state: String,
    terminal_states: Vec<String>,
    actors: Vec<ActorBinding>,
    transitions: Vec<TransitionBinding>,
    guards: Vec<Guard>,
    clocks: Vec<Clock>,
}

/// Validate the complete typed operating contract used by the machine loader.
///
/// Renderers that project owner operations can call this before extracting
/// their smaller view, so they reject declarations the machine loader rejects.
#[implements("FR-021-AC-1")]
pub fn validate_operating_contract(value: &serde_json::Value) -> Result<(), String> {
    serde_json::from_value::<Operating>(value.clone())
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActorBinding {
    id: String,
    authority: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TransitionBinding {
    id: String,
    operation: String,
    event: String,
    actor: String,
    guard_mode: GuardMode,
    permitted_effects: Vec<String>,
    emitted_events: Vec<String>,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum GuardMode {
    Clause,
    Unconditional,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Guard {
    clause: String,
    evidence: Vec<Evidence>,
    on_unknown: UnknownDisposition,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum UnknownDisposition {
    Refuse,
    WaitForEvidence,
    Reconcile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    fact: String,
    authority: String,
    freshness_rule: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Clock {
    id: String,
    authority: String,
    starts_on: String,
    expires_as: String,
    duration_rule: String,
    cancel_on: Vec<String>,
}

/// A completed, validated view of an owning machine declaration.
#[derive(Debug)]
pub struct Machine {
    /// Exact machine identity and revisions.
    pub pin: ModelPin,
    pub(crate) owner: String,
    pub(crate) repository: String,
    pub(crate) guards: BTreeMap<String, BTreeSet<Fact>>,
    pub(crate) artifact: String,
    pub(crate) initial: String,
    pub(crate) states: BTreeSet<String>,
    pub(crate) terminal: BTreeSet<String>,
    pub(crate) actors: BTreeMap<String, String>,
    pub(crate) consumes: BTreeSet<String>,
    pub(crate) raises: BTreeSet<String>,
    pub(crate) rows: Vec<Row>,
}

#[derive(Debug)]
pub(crate) struct Row {
    pub(crate) id: String,
    pub(crate) line: usize,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) actor: String,
    pub(crate) event: String,
    pub(crate) guard: Option<String>,
    pub(crate) effects: BTreeSet<String>,
    pub(crate) emits: Vec<String>,
}

/// Pinned owner policy for wait registration and outstanding obligations.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// Row changes for this machine. An omitted row retains all obligations.
    pub rows: BTreeMap<String, ObligationChange>,
    /// Approved fixture or recorded evidence authority.
    #[serde(default)]
    pub evidence_owner: Option<String>,
    /// Exact artifact that may supply originally recorded assertions.
    #[serde(default)]
    pub evidence_source: Option<Artifact>,
    /// Owner-declared wait and resume rules.
    #[serde(default)]
    pub waits: Vec<WaitRule>,
    #[serde(skip)]
    pub(crate) pin: Option<Artifact>,
}

/// Operations on the set of outstanding obligations.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationChange {
    /// Obligations opened by this transition.
    pub open: BTreeSet<String>,
    /// Obligations settled by this transition.
    pub settle: BTreeSet<String>,
}

/// A selected or refused disposition.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// Some applicable evidence remains unknown.
    Unknown,
    /// More than one applicable guard is true.
    Ambiguous,
    /// Exactly one move was selected.
    Move,
    /// Verified terminal state and no live resume.
    Terminal,
    /// A declared wait has current resume evidence.
    Waiting,
    /// Applicable guard requirements are false or actor authority was refused.
    Blocked,
    /// No transition is applicable at this snapshot.
    NoApplicableTransition,
}

/// Observable result of a declaration-based selection.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    /// Selected disposition.
    pub decision: Decision,
    /// Exact selected row for a move.
    pub row: Option<String>,
    /// Resulting lifecycle state.
    pub state: String,
    /// Selected effects, represented only as identifiers.
    pub effects: BTreeSet<String>,
    /// Declared event outputs in row order.
    pub emitted_events: Vec<String>,
    /// Outstanding obligations after applying the declared change.
    pub obligations: BTreeSet<String>,
}

fn is_reference(value: &str) -> bool {
    !value.is_empty() && !value.chars().any(char::is_whitespace)
}

impl Machine {
    /// Load and validate one operating machine from its pinned Quire declaration.
    #[implements("FR-021-AC-1")]
    pub fn load(corpus: &Corpus, artifact: &Artifact) -> Result<Self, Vec<Finding>> {
        let label = artifact.label();
        let declaration = |line, message| Finding::new(Code::Declaration, &label, line, message);
        let one = |error| vec![error];
        let document = corpus
            .extract(artifact, "state_machine")
            .map_err(|failure| {
                let mut error = Finding::new(
                    failure.code,
                    &label,
                    failure.line,
                    format!("{}: {}", failure.artifact, failure.detail),
                );
                if let Some((owner, path)) = failure.artifact.split_once(':')
                    && let Some(id) = std::path::Path::new(path)
                        .file_stem()
                        .and_then(|stem| stem.to_str())
                    && let Ok(source) = corpus.read_pinned(artifact)
                    && let Some(row) = source
                        .split("- id: ")
                        .skip(1)
                        .find(|fragment| fragment.contains(&qualify(owner, id)))
                {
                    error.row = row.lines().next().map(str::trim).map(str::to_string);
                }
                one(error)
            })?;
        let index = corpus.spec_index().map_err(one)?;
        let model = document
            .semantic
            .model
            .ok_or_else(|| one(declaration(0, "missing Quire state machine model")))?;
        let operating: Operating = serde_json::from_value(
            document
                .semantic
                .record
                .and_then(|mut record| {
                    record
                        .get_mut("operating_contract")
                        .map(serde_json::Value::take)
                })
                .ok_or_else(|| one(declaration(0, "missing operating_contract")))?,
        )
        .map_err(|error| {
            vec![Finding::new(
                Code::Declaration,
                &label,
                0,
                error.to_string(),
            )]
        })?;
        let resolve = |target: &str| qualify(&artifact.repository, target);
        let expected_common_revision = corpus.revision(&corpus.common_contract).map_err(one)?;
        let mut findings = Vec::new();
        if model.identity.value != artifact.id
            || resolve(&operating.common_contract) != corpus.common_contract.semantic_id()
            || operating.common_revision != expected_common_revision
            || !is_reference(&operating.owner)
            || !is_reference(&operating.subject)
        {
            findings.push(declaration(model.identity.span.line, "machine identity, subject, owner or approved common contract binding disagrees with the corpus"));
        }
        let mut machine = Self {
            pin: ModelPin {
                machine: artifact.semantic_id(),
                revision: corpus.revision(artifact).map_err(one)?.into(),
                common_revision: operating.common_revision,
            },
            owner: resolve(&operating.owner),
            repository: artifact.repository.clone(),
            guards: BTreeMap::new(),
            artifact: label.clone(),
            initial: operating.initial_state,
            states: BTreeSet::new(),
            terminal: BTreeSet::new(),
            actors: BTreeMap::new(),
            consumes: BTreeSet::new(),
            raises: BTreeSet::new(),
            rows: Vec::new(),
        };
        for edge in document.edges {
            let set = match edge.kind.as_str() {
                "consumes" => &mut machine.consumes,
                "raises" => &mut machine.raises,
                _ => continue,
            };
            set.insert(resolve(&edge.target));
        }
        for state in model.states {
            if !is_reference(&state.value) || !machine.states.insert(state.value) {
                findings.push(declaration(state.span.line, "invalid or duplicate state"));
            }
        }
        if !machine.states.contains(&machine.initial) {
            findings.push(declaration(
                0,
                "initial state is outside the state vocabulary",
            ));
        }
        for state in operating.terminal_states {
            if !machine.states.contains(&state) || !machine.terminal.insert(state) {
                findings.push(declaration(0, "unknown or duplicate terminal state"));
            }
        }
        for actor in operating.actors {
            if !is_reference(&actor.id)
                || !is_reference(&actor.authority)
                || machine
                    .actors
                    .insert(actor.id, resolve(&actor.authority))
                    .is_some()
            {
                findings.push(declaration(0, "invalid or duplicate actor binding"));
            }
        }
        let clauses: BTreeSet<_> = document
            .semantic
            .clauses
            .into_iter()
            .map(|clause| clause.id)
            .collect();
        for guard in operating.guards {
            let _disposition = guard.on_unknown;
            if !clauses.contains(&guard.clause)
                || machine.guards.contains_key(&guard.clause)
                || guard.evidence.is_empty()
                || guard.evidence.iter().any(|fact| {
                    !is_reference(&fact.fact)
                        || !is_reference(&fact.authority)
                        || fact
                            .freshness_rule
                            .as_deref()
                            .is_some_and(|rule| !is_reference(rule))
                })
            {
                findings.push(declaration(
                    0,
                    "guard binding has an unknown or duplicate clause or invalid evidence",
                ));
            } else {
                machine.guards.insert(
                    guard.clause,
                    guard
                        .evidence
                        .into_iter()
                        .map(|evidence| Fact {
                            fact: resolve(&evidence.fact),
                            authority: resolve(&evidence.authority),
                            freshness_rule: evidence.freshness_rule.as_deref().map(resolve),
                        })
                        .collect(),
                );
            }
        }
        let mut clocks = BTreeSet::new();
        for clock in operating.clocks {
            let known = |event: &str| {
                let event = resolve(event);
                machine.consumes.contains(&event) || machine.raises.contains(&event)
            };
            if !clocks.insert(clock.id)
                || !is_reference(&clock.authority)
                || !is_reference(&clock.duration_rule)
                || !known(&clock.starts_on)
                || !known(&clock.expires_as)
                || !clock.cancel_on.iter().all(|event| known(event))
            {
                findings.push(declaration(
                    0,
                    "clock binding has an undeclared event, duplicate ID or invalid authority",
                ));
            }
        }

        let mut row_ids = BTreeSet::new();
        let mut bindings = BTreeMap::new();
        for binding in operating.transitions {
            if !row_ids.insert(binding.id.clone()) || bindings.contains_key(&binding.operation) {
                findings.push(
                    declaration(0, "duplicate row ID or operation binding").at_row(&binding.id),
                );
            } else {
                bindings.insert(binding.operation.clone(), binding);
            }
        }
        let mut operations = BTreeSet::new();
        for row in model.transitions {
            let line = row.span.line;
            if !operations.insert(row.trigger.clone()) {
                findings.push(
                    declaration(
                        line,
                        "canonical operation appears on more than one transition",
                    )
                    .at_row(&row.trigger),
                );
                continue;
            }
            let Some(binding) = bindings.remove(&row.trigger) else {
                findings.push(
                    declaration(line, "canonical transition has no operating binding")
                        .at_row(&row.trigger),
                );
                continue;
            };
            let event = resolve(&binding.event);
            let emits: Vec<_> = binding
                .emitted_events
                .iter()
                .map(|target| resolve(target))
                .collect();
            let guard_valid = match binding.guard_mode {
                GuardMode::Clause => row
                    .guard
                    .as_ref()
                    .is_some_and(|guard| machine.guards.contains_key(guard)),
                GuardMode::Unconditional => row.guard.is_none(),
            };
            if !machine.states.contains(&row.from)
                || !machine.states.contains(&row.to)
                || !machine.actors.contains_key(&binding.actor)
                || !guard_valid
                || !machine.consumes.contains(&event)
                || !emits.iter().all(|emitted| machine.raises.contains(emitted))
                || binding
                    .permitted_effects
                    .iter()
                    .any(|effect| !is_reference(effect))
                || row
                    .emits
                    .as_ref()
                    .is_some_and(|value| value.as_array().is_none_or(|items| !items.is_empty()))
            {
                findings.push(declaration(line, "transition has a bad state, actor, guard, effect or event inventory binding").at_row(&binding.id));
            }
            for target in std::iter::once(&event).chain(&emits) {
                if !index.get(target).is_some_and(|kinds| kinds == &["event"]) {
                    findings.push(
                        Finding::new(
                            Code::Reference,
                            &label,
                            line,
                            format!("event {target} has no unique pinned declaration"),
                        )
                        .at_row(&binding.id),
                    );
                }
            }
            let effects: BTreeSet<_> = binding
                .permitted_effects
                .iter()
                .map(|effect| resolve(effect))
                .collect();
            for effect in &effects {
                if !index.get(effect).is_some_and(|kinds| {
                    kinds.len() == 1
                        && matches!(
                            kinds[0].as_str(),
                            "value_object" | "FR" | "acceptance_criterion"
                        )
                }) {
                    findings.push(
                        Finding::new(
                            Code::Reference,
                            &label,
                            line,
                            format!("effect {effect} has no unique pinned effect declaration"),
                        )
                        .at_row(&binding.id),
                    );
                }
            }
            machine.rows.push(Row {
                id: binding.id,
                line,
                from: row.from,
                to: row.to,
                actor: binding.actor,
                event,
                guard: row.guard,
                effects,
                emits,
            });
        }
        for binding in bindings.into_values() {
            findings.push(
                declaration(0, "operating binding has no canonical transition").at_row(&binding.id),
            );
        }
        if machine.rows.is_empty() {
            findings.push(declaration(0, "machine has no joined transitions"));
        }
        for event in machine.consumes.iter().chain(&machine.raises) {
            if !machine
                .rows
                .iter()
                .any(|row| row.event == *event || row.emits.contains(event))
                && !index.get(event).is_some_and(|kinds| kinds == &["event"])
            {
                findings.push(Finding::new(
                    Code::Reference,
                    &label,
                    0,
                    format!("event {event} has no unique pinned declaration"),
                ));
            }
        }
        if findings.is_empty() {
            findings.extend(machine.graph_findings());
        }
        if findings.is_empty() {
            Ok(machine)
        } else {
            findings.sort();
            Err(findings)
        }
    }

    fn graph_findings(&self) -> Vec<Finding> {
        let mut edges: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
        for row in &self.rows {
            edges.entry(&row.from).or_default().push(row);
        }
        let mut reached = BTreeSet::new();
        let mut open = VecDeque::from([self.initial.as_str()]);
        while let Some(state) = open.pop_front() {
            if reached.insert(state) {
                for row in edges.get(state).into_iter().flatten() {
                    open.push_back(&row.to);
                }
            }
        }
        let mut findings = Vec::new();
        for state in &self.states {
            let nearby = self
                .rows
                .iter()
                .find(|row| row.from == *state || row.to == *state);
            if !reached.contains(state.as_str()) {
                findings.push(self.state_finding(
                    Code::Unreachable,
                    state,
                    nearby,
                    "state is unreachable",
                ));
            }
            if !self.terminal.contains(state)
                && !edges
                    .get(state.as_str())
                    .is_some_and(|rows| rows.iter().any(|row| row.to != *state))
            {
                findings.push(self.state_finding(
                    Code::Stranded,
                    state,
                    nearby,
                    "nonterminal state has no declared exit",
                ));
            }
        }
        findings
    }

    fn state_finding(&self, code: Code, state: &str, row: Option<&Row>, message: &str) -> Finding {
        let finding = Finding::new(
            code,
            &self.artifact,
            row.map_or(0, |row| row.line),
            format!("{state}: {message}"),
        );
        match row {
            Some(row) => finding.at_row(&row.id),
            None => finding,
        }
    }

    /// Read owner policy scoped to this machine and pin its exact input.
    pub fn policy(&self, corpus: &Corpus, artifact: &Artifact) -> Result<Policy, Finding> {
        let mut rules: Policy = serde_json::from_str(&corpus.read(artifact)?).map_err(|error| {
            Finding::new(
                Code::Declaration,
                artifact.label(),
                error.line(),
                error.to_string(),
            )
        })?;
        if artifact.repository != self.repository {
            return Err(Finding::new(
                Code::Authority,
                artifact.label(),
                0,
                "policy is outside the owning machine repository",
            ));
        }
        if let Some(source) = &rules.evidence_source
            && (source.repository != self.repository
                || rules.evidence_owner.as_ref().is_none_or(String::is_empty))
        {
            return Err(Finding::new(
                Code::Authority,
                artifact.label(),
                0,
                "recorded evidence has no pinned owning authority",
            ));
        }
        let mut pin = artifact.clone();
        pin.revision = Some(corpus.revision(artifact)?.into());
        rules.pin = Some(pin);
        let mut waits = BTreeSet::new();
        let mut scopes = BTreeSet::new();
        for wait in &rules.waits {
            if !waits.insert(&wait.id)
                || !scopes.insert((&wait.state, &wait.event))
                || !self.states.contains(&wait.state)
                || !self.consumes.contains(&wait.event)
                || !self.consumes.contains(&wait.resume_event)
                || wait.owner.is_empty()
            {
                return Err(Finding::new(
                    Code::Declaration,
                    artifact.label(),
                    0,
                    "invalid or duplicate declared wait",
                ));
            }
        }
        for (id, change) in &rules.rows {
            if !self.rows.iter().any(|row| row.id == *id)
                || !change.open.is_disjoint(&change.settle)
            {
                return Err(Finding::new(
                    Code::Declaration,
                    artifact.label(),
                    0,
                    "invalid obligation change",
                )
                .at_row(id));
            }
        }
        Ok(rules)
    }

    pub(crate) fn applicable<'a>(&'a self, state: &str, actor: &str, event: &str) -> Vec<&'a Row> {
        self.rows
            .iter()
            .filter(|row| row.from == state && row.actor == actor && row.event == event)
            .collect()
    }

    /// Evaluate the given evidence without interacting with clocks or providers.
    #[implements("FR-021-AC-4")]
    pub fn select(&self, input: &SelectionInput, rules: &Policy) -> Outcome {
        let mut outcome = Outcome {
            decision: Decision::Unknown,
            row: None,
            state: input.state.clone(),
            effects: BTreeSet::new(),
            emitted_events: Vec::new(),
            obligations: input.obligations.clone(),
        };
        let Some(authority) = self.actors.get(&input.actor) else {
            return outcome;
        };
        let actor_truth = truth(input.evidence.authority.as_ref(), authority, &input.cut);
        if !self.states.contains(&input.state) || actor_truth == Truth::Unknown {
            return outcome;
        }
        if actor_truth == Truth::False {
            outcome.decision = Decision::Blocked;
            return outcome;
        }
        let applicable = self.applicable(&input.state, &input.actor, &input.event);
        let mut selected = None;
        let mut ambiguous = false;
        for row in &applicable {
            let truth = row
                .guard
                .as_ref()
                .map_or(Truth::True, |guard| input.guard(self, guard));
            match truth {
                Truth::Unknown => return outcome,
                Truth::False => (),
                Truth::True => ambiguous |= selected.replace(*row).is_some(),
            }
        }
        if ambiguous {
            outcome.decision = Decision::Ambiguous;
        } else if let Some(row) = selected {
            let Some(effects) = input.expected_effects(self, row) else {
                return outcome;
            };
            outcome.decision = Decision::Move;
            outcome.row = Some(row.id.clone());
            outcome.state.clone_from(&row.to);
            outcome.effects = effects;
            outcome.emitted_events.clone_from(&row.emits);
            if let Some(change) = rules.rows.get(&row.id) {
                outcome
                    .obligations
                    .retain(|obligation| !change.settle.contains(obligation));
                outcome.obligations.extend(change.open.iter().cloned());
            }
        } else {
            let terminal = if self.terminal.contains(&input.state) && input.obligations.is_empty() {
                truth(input.evidence.terminal.as_ref(), &self.owner, &input.cut)
            } else {
                Truth::False
            };
            outcome.decision = match (terminal, input.resume(self, rules), applicable.is_empty()) {
                (Truth::True, Some(Resume::Absent), _) => Decision::Terminal,
                (Truth::False, Some(Resume::Registered { .. }), _) => Decision::Waiting,
                (Truth::False, Some(Resume::Absent), true) => Decision::NoApplicableTransition,
                (Truth::False, Some(Resume::Absent), false) => Decision::Blocked,
                _ => Decision::Unknown,
            };
        }
        outcome
    }
}
