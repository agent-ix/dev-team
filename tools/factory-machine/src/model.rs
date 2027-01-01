//! Shared machine representation and FR-020 transition selection.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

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

/// Owner-declared changes to outstanding obligations, keyed by transition row.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationRules {
    /// Row changes for this machine. An omitted row retains all obligations.
    pub rows: BTreeMap<String, ObligationChange>,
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

/// Recorded three-valued evidence.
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

/// Attributable outcome of the original resume readback.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Resume {
    /// The exact declared wait has a current registered resume.
    Registered,
    /// Verified absence of a live resume, including any required withdrawal.
    Absent,
    /// Evidence is missing or unqualified.
    #[default]
    Unknown,
}

/// Evidence snapshot consumed by the pure selector.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionInput {
    /// Current lifecycle state.
    pub state: String,
    /// Machine-local actor.
    pub actor: String,
    /// Canonical event reference.
    pub event: String,
    /// Authority truth verified for the exact actor and original cut.
    pub authority: Truth,
    /// Truth of named guard clauses at the original cut.
    pub guards: BTreeMap<String, Truth>,
    /// Truth of the declared terminal predicate at the original revision.
    pub terminal: Truth,
    /// Original resume evidence.
    pub resume: Resume,
    /// Outstanding obligations in the pre-state.
    pub obligations: BTreeSet<String>,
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
        let document = corpus.extract(artifact, "state_machine").map_err(one)?;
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
        let mut guards = BTreeSet::new();
        for guard in operating.guards {
            let _disposition = guard.on_unknown;
            if !clauses.contains(&guard.clause)
                || !guards.insert(guard.clause)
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
                    .is_some_and(|guard| guards.contains(guard)),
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
            machine.rows.push(Row {
                id: binding.id,
                line,
                from: row.from,
                to: row.to,
                actor: binding.actor,
                event,
                guard: row.guard,
                effects: binding
                    .permitted_effects
                    .iter()
                    .map(|effect| resolve(effect))
                    .collect(),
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

    /// Read a pinned set of obligation changes scoped to this machine's rows.
    pub fn obligation_rules(
        &self,
        corpus: &Corpus,
        artifact: &Artifact,
    ) -> Result<ObligationRules, Finding> {
        let rules: ObligationRules =
            serde_json::from_str(&corpus.read(artifact)?).map_err(|error| {
                Finding::new(
                    Code::Declaration,
                    artifact.label(),
                    error.line(),
                    error.to_string(),
                )
            })?;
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
    pub fn select(&self, input: &SelectionInput, rules: &ObligationRules) -> Outcome {
        let mut outcome = Outcome {
            decision: Decision::Unknown,
            row: None,
            state: input.state.clone(),
            effects: BTreeSet::new(),
            emitted_events: Vec::new(),
            obligations: input.obligations.clone(),
        };
        if !self.states.contains(&input.state)
            || !self.actors.contains_key(&input.actor)
            || input.authority == Truth::Unknown
        {
            return outcome;
        }
        if input.authority == Truth::False {
            outcome.decision = Decision::Blocked;
            return outcome;
        }
        let applicable = self.applicable(&input.state, &input.actor, &input.event);
        let mut selected = None;
        let mut ambiguous = false;
        for row in &applicable {
            let truth = row.guard.as_ref().map_or(Truth::True, |guard| {
                input.guards.get(guard).copied().unwrap_or_default()
            });
            match truth {
                Truth::Unknown => return outcome,
                Truth::False => (),
                Truth::True => ambiguous |= selected.replace(*row).is_some(),
            }
        }
        if ambiguous {
            outcome.decision = Decision::Ambiguous;
        } else if let Some(row) = selected {
            outcome.decision = Decision::Move;
            outcome.row = Some(row.id.clone());
            outcome.state.clone_from(&row.to);
            outcome.effects.clone_from(&row.effects);
            outcome.emitted_events.clone_from(&row.emits);
            if let Some(change) = rules.rows.get(&row.id) {
                outcome
                    .obligations
                    .retain(|obligation| !change.settle.contains(obligation));
                outcome.obligations.extend(change.open.iter().cloned());
            }
        } else {
            let terminal = if self.terminal.contains(&input.state) && input.obligations.is_empty() {
                input.terminal
            } else {
                Truth::False
            };
            outcome.decision = match (terminal, input.resume, applicable.is_empty()) {
                (Truth::True, Resume::Absent, _) => Decision::Terminal,
                (Truth::False, Resume::Registered, _) => Decision::Waiting,
                (Truth::False, Resume::Absent, true) => Decision::NoApplicableTransition,
                (Truth::False, Resume::Absent, false) => Decision::Blocked,
                _ => Decision::Unknown,
            };
        }
        outcome
    }
}
