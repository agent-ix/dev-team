use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use factory_roles::assessment as m67;
use factory_roles::guidance::{self, Role, Selection, Stop, StopDisposition, Turn, TurnOwner};
use factory_roles::launch as m25;
use factory_roles::worktree as m35;
use factory_roles::{
    Admission, Case, Decision, Delivery, Input, Occurrence, Owner, Persisted, Receipt, Record,
    Refusal, renderer,
};
use ix_trace_rs::trace;

struct Store<E, S, F, Q> {
    case: Case<S>,
    evidence: Q,
    receipts: Vec<Receipt<E, S, F>>,
    race_receipt: Option<Receipt<E, S, F>>,
    unavailable: bool,
}

impl<E, S, F, Q> Store<E, S, F, Q> {
    fn new(state: S, evidence: Q) -> Self {
        Self {
            case: Case {
                subject: "scope".into(),
                revision: "r1".into(),
                state,
            },
            evidence,
            receipts: Vec::new(),
            race_receipt: None,
            unavailable: false,
        }
    }
}

impl<E: Clone, S: Clone, F: Clone, Q: Clone> Owner<E, S, F, Q> for Store<E, S, F, Q> {
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<E, S, F>>, Refusal> {
        Ok(self
            .receipts
            .iter()
            .find(|receipt| {
                receipt.original.subject == subject && receipt.original.occurrence == *occurrence
            })
            .cloned())
    }

    fn read(&mut self, _: &Input<E>) -> Result<(Case<S>, Q), Refusal> {
        if self.unavailable {
            return Err(Refusal::Unknown);
        }
        Ok((self.case.clone(), self.evidence.clone()))
    }

    fn persist(&mut self, receipt: Receipt<E, S, F>) -> Result<Persisted<E, S, F>, Refusal> {
        if let Some(prior) = self.race_receipt.take() {
            return Ok(Persisted::Existing(prior));
        }
        if self.case.revision != receipt.original.revision {
            return Err(Refusal::Stale);
        }
        if let Ok(decision) = &receipt.result {
            self.case.state = decision.state.clone();
        }
        self.receipts.push(receipt.clone());
        Ok(Persisted::Inserted(receipt))
    }
}

fn record(issuer: &str, id: &str) -> Record {
    Record {
        issuer: issuer.into(),
        id: id.into(),
        revision: "r1".into(),
    }
}

fn input<E>(issuer: &str, event: &str, body: E) -> Input<E> {
    Input {
        occurrence: Occurrence {
            issuer: issuer.into(),
            id: event.into(),
        },
        subject: "scope".into(),
        revision: "r1".into(),
        version: 1,
        body,
    }
}

fn recorded<S, F>(outcome: Delivery<S, F>) -> Decision<S, F> {
    match outcome {
        Delivery::Recorded(decision) => decision,
        Delivery::Replayed(_) => panic!("expected a new recorded decision"),
    }
}

fn launch_scope(idle: bool) -> m25::Scope {
    let assignment = if idle {
        m25::Assignment::Idle {
            absence: record("ix-board/M12", "absence"),
            infrastructure: record("ix-runtime/M27", "infrastructure"),
        }
    } else {
        m25::Assignment::Assigned {
            order: record("ix-board/M12", "order"),
            epoch: "epoch".into(),
            task_kind: record("ix-board/registry", "change"),
            case: record("ix-board/M06", "change"),
        }
    };
    m25::Scope {
        program: record("ix-board/M03", "factory"),
        role: record("ix-board/registry", "coder"),
        profile: record("ix-runtime/profiles", "codex"),
        lane: "lab:factory:coder".into(),
        assignment,
    }
}

fn native() -> m25::Native {
    m25::Native {
        thread: "thread".into(),
        pane: "pane".into(),
        process: "process".into(),
        generation: "native-generation".into(),
        provider_generation: "provider-generation".into(),
    }
}

fn home() -> m25::Home {
    m25::Home {
        location: "/fixture/home".into(),
        sessions: "/fixture/home/sessions".into(),
        board: "/fixture/bin/ix-board".into(),
        relay: "/fixture/bin/agent-msg".into(),
        hooks: BTreeSet::from(["board_stop".into(), "herdr_session".into(), "relay".into()]),
        generator: record("dev-team/launcher", "home"),
    }
}

type LaunchStore = Store<m25::Event, m25::State, m25::Effect, m25::Evidence>;

fn launch(idle: bool, placement: m25::Placement) -> (LaunchStore, m25::Claim) {
    let scope = launch_scope(idle);
    let seat = (!idle).then(|| record("ix-runtime/M27", "seat"));
    let dispatch = m25::Claim {
        record: record("ix-runtime/M33", "claim"),
        launch: "scope".into(),
        preparation: record("ix-runtime/M26", "prepared"),
        reservation: seat.clone(),
        grant: record("ix-runtime/M27", "start"),
        operation: record("ix-runtime/M33", "spawn"),
        fence: record("ix-runtime/M26", "fence"),
        native: native(),
        placement,
        expires: 30,
    };
    let home = home();
    let state = m25::State {
        phase: m25::Phase::Validating,
        route: m25::Route::Start,
        scope: scope.clone(),
        home: home.clone(),
        native: None,
        claim: None,
        verification: None,
        residue: BTreeSet::new(),
    };
    let evidence = m25::Evidence {
        scope: Some(scope),
        observed_home: Some(home),
        preparation: Some(dispatch.preparation.clone()),
        seat,
        claim: Some(dispatch.clone()),
        now: Some(29),
        ..Default::default()
    };
    (Store::new(state, evidence), dispatch)
}

#[test]
#[trace("FR-1577-AC-2", "FR-1577-AC-6")]
fn start_uses_original_claim_once_and_replay_returns_the_original() {
    let (mut store, claim) = launch(false, m25::Placement::Local);
    let event = input(
        "ix-runtime/M26",
        "dispatch",
        m25::Event::Dispatch(Box::new(claim.clone())),
    );
    let first = recorded(m25::handle(&mut store, &event).unwrap());
    assert_eq!(first.state.phase, m25::Phase::Starting);
    assert_eq!(first.state.claim, Some(claim.record.clone()));
    assert_eq!(first.row, "m25_t06_validating_1_1");
    assert_eq!(first.effects, vec![m25::Effect::Start(claim.clone())]);
    assert!(first.emits.is_empty());
    assert_eq!(
        m25::handle(&mut store, &event),
        Ok(Delivery::Replayed(first.clone()))
    );
    assert_eq!(store.receipts.len(), 1);
    let mut changed = event;
    changed.body = m25::Event::Dispatch(Box::new(m25::Claim {
        expires: 31,
        ..claim
    }));
    assert_eq!(m25::handle(&mut store, &changed), Err(Refusal::Conflict));
    assert_eq!(store.receipts.len(), 1);
}

#[test]
#[trace("FR-1577-AC-2")]
fn commit_race_returns_only_the_other_attempts_recorded_intent() {
    let (mut owner, claim) = launch(false, m25::Placement::Local);
    let (mut winner, _) = launch(false, m25::Placement::Local);
    let event = input(
        "ix-runtime/M26",
        "dispatch",
        m25::Event::Dispatch(Box::new(claim)),
    );
    let first = recorded(m25::handle(&mut winner, &event).unwrap());
    owner.race_receipt = winner.receipts.pop();
    assert_eq!(
        m25::handle(&mut owner, &event),
        Ok(Delivery::Replayed(first))
    );
    assert!(owner.receipts.is_empty());
}

#[test]
#[trace("FR-1577-AC-2", "FR-1577-AC-6")]
fn wrong_issuer_stale_cut_and_missing_claim_never_authorize_dispatch() {
    let (mut store, claim) = launch(false, m25::Placement::Local);
    let mut event = input(
        "ix-runtime/M27",
        "raw-grant",
        m25::Event::Dispatch(Box::new(claim)),
    );
    assert_eq!(m25::handle(&mut store, &event), Err(Refusal::Authority));
    event.occurrence.id = "stale".into();
    event.occurrence.issuer = "ix-runtime/M26".into();
    event.revision = "r0".into();
    assert_eq!(m25::handle(&mut store, &event), Err(Refusal::Stale));
    event.revision = "r1".into();
    event.occurrence.id = "missing".into();
    store.evidence.claim = None;
    assert_eq!(m25::handle(&mut store, &event), Err(Refusal::Unknown));
    assert_eq!(store.case.state.phase, m25::Phase::Validating);
}

#[test]
#[trace("FR-1577-AC-3")]
fn attach_verifies_existing_generation_and_never_asks_for_another_seat() {
    let (mut store, _) = launch(false, m25::Placement::Local);
    store.case.state.phase = m25::Phase::Prepared;
    store.case.state.route = m25::Route::Attach;
    store.evidence.binding = Some(native());
    let grant = record("ix-runtime/M27", "active");
    store.evidence.active_grant = Some(grant.clone());
    let receipt = record("ix-relay/M16", "registration");
    store.evidence.registration = Some(receipt.clone());
    verification_fixture(&mut store, &receipt);
    let observed = [
        input(
            "dev-team/launcher",
            "attach",
            m25::Event::AttachAdmission(native()),
        ),
        input("ix-runtime/M26", "attached", m25::Event::Attached(native())),
        input("ix-runtime/M26", "binding", m25::Event::Bound(native())),
        input(
            "ix-relay/M16",
            "pins",
            m25::Event::Registered {
                native: native(),
                home: home(),
                receipt,
            },
        ),
        input(
            "ix-runtime/M26",
            "read-active",
            m25::Event::ExistingActivation {
                native: native(),
                grant,
            },
        ),
    ];
    for event in observed {
        let decision = recorded(m25::handle(&mut store, &event).unwrap());
        assert!(decision.effects.is_empty());
        assert!(decision.emits.is_empty());
    }
    assert_eq!(store.case.state.phase, m25::Phase::Active);
}

#[test]
#[trace("FR-1577-AC-4", "FR-1577-AC-5")]
fn original_launch_timeout_retains_exact_residue_and_only_reports_to_board() {
    let (mut store, _) = launch(false, m25::Placement::Local);
    let deadline = m25::Deadline {
        record: record("dev-team/launcher", "current-deadline"),
        launch: "scope".into(),
        phase: m25::Phase::Validating,
        expires: 30,
    };
    let residue = BTreeSet::from([m25::Residue {
        resource: record("ix-runtime/M27", "original-seat"),
        owner: "ix-runtime/M27".into(),
    }]);
    store.evidence.deadline = Some(deadline.clone());
    store.evidence.now = Some(30);
    store.evidence.residue = Some(residue.clone());
    let event = input(
        "dev-team/launcher",
        "expiry",
        m25::Event::Deadline(deadline.clone()),
    );
    let decision = recorded(m25::handle(&mut store, &event).unwrap());
    assert_eq!(decision.row, "m25_t25_validating_1_1");
    assert_eq!(decision.state.phase, m25::Phase::Failed);
    assert_eq!(decision.state.residue, residue);
    assert_eq!(
        decision.effects,
        vec![m25::Effect::SubmitBoardResidue {
            original: deadline.record,
            residue
        }]
    );
    assert!(!decision.emits.contains(&"E084"));
}

fn worktree() -> m35::Binding {
    m35::Binding {
        ticket: "FIXTURE-1".into(),
        tenant: "fixture".into(),
        repository: record("github", "repository"),
        case: record("ix-board/M06", "change"),
        epoch: "exact-epoch".into(),
        generation: "binding-generation".into(),
        path: "/fixture/worktree".into(),
        branch: "feature".into(),
        base: "base".into(),
        editor: record("ix-runtime/M28", "child"),
        specification: record("quoin/M02", "approved"),
    }
}

type WorktreeStore = Store<m35::Event, m35::State, m35::Effect, m35::Evidence>;

fn candidate() -> m35::Candidate {
    let binding = worktree();
    m35::Candidate {
        tenant: binding.tenant,
        repository: binding.repository,
        pull: "7".into(),
        branch: binding.branch,
        target: "main".into(),
        pre_merge_base: binding.base,
        head: "frozen-head".into(),
    }
}

fn worktree_store(phase: m35::Phase) -> WorktreeStore {
    let binding = worktree();
    Store::new(
        m35::State {
            phase,
            binding: binding.clone(),
            creation: None,
            builds: BTreeMap::new(),
            terminal_builds: BTreeMap::new(),
            resume_after_build: None,
            candidate: Some(candidate()),
            merge: None,
            cleanup: None,
            uncertain_creation: None,
            creation_cleanup: None,
            duty: None,
            residue: BTreeSet::new(),
        },
        m35::Evidence {
            current_binding: Some(binding),
            ..Default::default()
        },
    )
}

#[test]
#[trace("FR-1596-AC-1")]
fn worktree_binding_uses_the_single_board_compare_and_leaves_start_to_m06() {
    let mut store = worktree_store(m35::Phase::Created);
    let protected = record("ix-board/worktree", "original-binding");
    let binding = worktree();
    let original = record("ix-board/worktree", "original-reservation");
    store.case.state.creation = Some(original.clone());
    let committed = m35::CommittedBinding {
        reservation: original,
        receipt: record("ix-board/worktree", "original-E184"),
        binding: binding.clone(),
    };
    store.evidence.verified_editor = Some(binding.editor.clone());
    store.evidence.approved_specification = Some(binding.specification.clone());
    let confirmation = input(
        "ix-board/worktree",
        "confirmation",
        m35::Event::Bound(committed.clone()),
    );
    assert_eq!(
        m35::handle(&mut store, &confirmation),
        Err(Refusal::Unknown)
    );
    store.evidence.binding_request = Some(protected.clone());
    let commit = input(
        "ix-board/worktree",
        "commit",
        m35::Event::CommitBinding(protected.clone()),
    );
    let decision = recorded(m35::handle(&mut store, &commit).unwrap());
    assert_eq!(decision.emits, vec!["E184"]);
    assert_eq!(
        decision.effects,
        vec![m35::Effect::CommitBinding(protected.clone())]
    );
    assert_eq!(decision.state.phase, m35::Phase::Created);
    store.evidence.binding_commit = Some(committed.clone());
    let confirmation = input(
        "ix-board/worktree",
        "committed-E184",
        m35::Event::Bound(committed),
    );
    let decision = recorded(m35::handle(&mut store, &confirmation).unwrap());
    assert_eq!(decision.state.phase, m35::Phase::Bound);
    assert!(decision.emits.is_empty());
    assert!(decision.effects.is_empty());
}

#[test]
#[trace("FR-1596-AC-3")]
fn merge_readback_cannot_swap_same_head_pr_or_substitute_for_m31_commit() {
    let mut store = worktree_store(m35::Phase::Frozen);
    let mut merge = m35::Merge {
        receipt: record("ix-board/github", "merge"),
        candidate: m35::Candidate {
            pull: "8".into(),
            ..candidate()
        },
        commit: "merge-commit".into(),
    };
    store.evidence.merge_readback = Some(merge.clone());
    let foreign = input(
        "ix-board/github",
        "foreign",
        m35::Event::ActualMerge(merge.clone()),
    );
    let decision = recorded(m35::handle(&mut store, &foreign).unwrap());
    assert_eq!(decision.row, "m35_t36_frozen_1_1");
    assert_eq!(decision.state.phase, m35::Phase::Frozen);
    assert!(decision.state.merge.is_none());

    merge.candidate = candidate();
    store.evidence.merge_readback = Some(merge.clone());
    let exact = input(
        "ix-board/github",
        "exact",
        m35::Event::ActualMerge(merge.clone()),
    );
    let decision = recorded(m35::handle(&mut store, &exact).unwrap());
    assert_eq!(decision.state.phase, m35::Phase::MergeObserved);
    assert!(decision.effects.is_empty());
    let disposition = m35::MergeDisposition {
        commit: record("ix-board/M31", "protected-commit"),
        reported: record("ix-board/M29", "E161"),
        intent: record("ix-board/M31", "original-intent"),
        binding: worktree(),
        merged: merge,
    };
    assert_eq!(
        m35::handle(
            &mut store,
            &input(
                "ix-board/delivery",
                "missing",
                m35::Event::ProtectedMerge(disposition.clone())
            )
        ),
        Err(Refusal::Unknown)
    );
    let mut foreign_scope = disposition.clone();
    foreign_scope.binding.generation = "successor-generation".into();
    store.evidence.merge_disposition = Some(foreign_scope.clone());
    assert_eq!(
        m35::handle(
            &mut store,
            &input(
                "ix-board/delivery",
                "stale",
                m35::Event::ProtectedMerge(foreign_scope)
            )
        ),
        Err(Refusal::Scope)
    );
    store.evidence.merge_disposition = Some(disposition.clone());
    let event = input(
        "ix-board/delivery",
        "verified",
        m35::Event::ProtectedMerge(disposition),
    );
    let decision = recorded(m35::handle(&mut store, &event).unwrap());
    assert_eq!(decision.row, "m35_t21_mergeobserved_1_1");
    assert_eq!(decision.state.phase, m35::Phase::Delivered);
    assert!(decision.effects.is_empty());
}

#[test]
#[trace("FR-1596-AC-4", "FR-1596-AC-5")]
fn uncertain_creation_delegates_evidence_while_proved_absence_releases() {
    let original = record("ix-board/worktree", "original");
    let evidence = record("ix-board/worktree", "original-expiry");
    let possible = BTreeSet::from([record("git", "possibly-created-branch")]);
    for (disposition, phase, row) in [
        (
            m35::CreationDisposition::Possible(possible.clone()),
            m35::Phase::Releasing,
            "m35_t35_reserved_2_1",
        ),
        (
            m35::CreationDisposition::Absent,
            m35::Phase::Released,
            "m35_t05_reserved_2_1",
        ),
    ] {
        let mut store = worktree_store(m35::Phase::Reserved);
        store.case.state.creation = Some(original.clone());
        let readback = m35::CreationReadback {
            attempt: original.clone(),
            evidence: evidence.clone(),
            expiry: 30,
            disposition,
        };
        store.evidence.creation = Some(readback.clone());
        store.evidence.now = Some(30);
        let event = input(
            "ix-board/worktree",
            "expiry",
            m35::Event::CreationExpired(readback.clone()),
        );
        let decision = recorded(m35::handle(&mut store, &event).unwrap());
        assert_eq!(decision.row, row);
        assert_eq!(decision.state.phase, phase);
        assert!(decision.emits.is_empty());
        if phase == m35::Phase::Releasing {
            assert_eq!(decision.state.residue, possible);
            assert_eq!(
                decision.effects,
                vec![m35::Effect::ReportCreationResidue(readback)]
            );
        } else {
            assert!(decision.effects.is_empty());
            assert!(decision.state.residue.is_empty());
        }
    }
}

fn principal(identity: &str) -> m67::Principal {
    m67::Principal {
        identity: identity.into(),
        session: record("ix-runtime/M26", identity),
        grant: record("ix-runtime/M27", identity),
    }
}

type AssessmentStore = Store<m67::Event, m67::State, m67::Effect, m67::Evidence>;

fn assessment() -> AssessmentStore {
    let period = m67::Period {
        job: record("ix-board/M57", "assessment-job"),
        start: 1,
        end: 2,
        due: 3,
        deadline: record("ix-board/M57", "period-deadline"),
    };
    let assessment = record("ix-board/assessment", "job-period");
    let kind = record("ix-board/registry", "department-health");
    let claim = m67::Claim {
        period: period.clone(),
        run: record("ix-board/M57", "original-run"),
        claim: record("ix-board/M57", "exclusive-claim"),
        kind: kind.clone(),
        assessment: assessment.clone(),
        assessor: principal("assessor"),
    };
    let cut = m67::Cut {
        identity: record("ix-board/assessment", "cut"),
        period: period.clone(),
        collected_at: 2,
        sources: BTreeMap::new(),
        gaps: BTreeMap::new(),
    };
    let draft = m67::Draft {
        assessment: assessment.clone(),
        record: record("assessor", "draft"),
        cut: cut.identity.clone(),
        findings: vec![m67::Finding {
            id: "finding".into(),
            support: BTreeSet::from([record("ix-board/M64", "sample")]),
            uncertainty: "sampling window".into(),
        }],
    };
    Store::new(
        m67::State {
            phase: m67::Phase::Drafted,
            assessment,
            period: period.clone(),
            kind,
            assessed: principal("assessed"),
            claim: Some(claim),
            interrupted_claim: None,
            cut: Some(cut),
            draft: Some(draft),
            review: None,
            actions: Vec::new(),
            related: BTreeMap::new(),
            published: None,
        },
        m67::Evidence {
            original_period: Some(period),
            ..Default::default()
        },
    )
}

#[test]
#[trace("FR-1622-AC-2")]
fn e490_requires_exact_v1_draft_cut_reviewer_and_original_protected_exemption() {
    let mut store = assessment();
    let draft = store.case.state.draft.as_ref().unwrap().clone();
    let cut = store.case.state.cut.as_ref().unwrap().identity.clone();
    let mut readback = m67::ReviewReadback {
        outcome: m67::Review::Accepted {
            draft: draft.record.clone(),
        },
        outer_draft: draft.record.clone(),
        cut: cut.clone(),
        receipt: record("reviewer", "review"),
        reviewer: Some(principal("reviewer")),
        exemption: None,
    };
    let accepted = m67::Event::Review(m67::Review::Accepted {
        draft: draft.record.clone(),
    });
    let mut event = input("reviewer", "review", accepted.clone());
    event.version = 0;
    store.evidence.review = Some(readback.clone());
    assert_eq!(m67::handle(&mut store, &event), Err(Refusal::Version));
    let event = input("reviewer", "other-cut", accepted.clone());
    readback.receipt.id = "other-cut".into();
    readback.cut = record("ix-board/assessment", "foreign-cut");
    store.evidence.review = Some(readback.clone());
    assert_eq!(m67::handle(&mut store, &event), Err(Refusal::Scope));
    readback.cut = cut.clone();
    readback.receipt = record("assessor", "self");
    readback.reviewer = Some(principal("assessor"));
    store.evidence.review_grant = Some(review_grant(&store.case.state, principal("assessor")));
    store.evidence.review = Some(readback.clone());
    assert_eq!(
        m67::handle(&mut store, &input("assessor", "self", accepted)),
        Err(Refusal::Authority)
    );
    assert_eq!(store.case.state.phase, m67::Phase::Drafted);
    let policy = record("ix-board/assessment-policy", "approved");
    let kind = store.case.state.kind.clone();
    let rule = "explicit exemption".to_owned();
    let exempt = m67::Review::NotRequired {
        draft: draft.record.clone(),
        kind: kind.clone(),
        policy: policy.clone(),
        rule: rule.clone(),
    };
    readback.reviewer = None;
    readback.outcome = exempt.clone();
    readback.receipt = record("ix-board/assessment-controller", "requested-exemption");
    store.evidence.review = Some(readback.clone());
    let request = input(
        "ix-board/assessment-controller",
        "requested-exemption",
        m67::Event::Review(exempt.clone()),
    );
    assert_eq!(m67::handle(&mut store, &request), Err(Refusal::Unknown));
    readback.receipt.id = "approved-exemption".into();
    readback.exemption = Some(m67::Exemption {
        controller: record("ix-board/assessment-controller", "protected-decision"),
        draft: draft.record,
        cut,
        kind,
        policy: policy.clone(),
        rule: rule.clone(),
        reason: "approved assessment kind rule".into(),
    });
    store.evidence.review = Some(readback);
    store.evidence.exemption_policy = Some((policy, rule));
    let event = input(
        "ix-board/assessment-controller",
        "approved-exemption",
        m67::Event::Review(exempt),
    );
    let decision = recorded(m67::handle(&mut store, &event).unwrap());
    assert_eq!(decision.state.phase, m67::Phase::Reviewed);
    assert_eq!(decision.row, "m67_t25_drafted_1_1");
    assert!(decision.effects.is_empty());
}

#[test]
#[trace("FR-1622-AC-3")]
fn incomplete_publication_retains_owners_and_does_not_settle_duty() {
    let mut store = assessment();
    store.case.state.phase = m67::Phase::ActionsRecorded;
    let mut publication = m67::Publication {
        record: record("ix-board/assessment", "result"),
        draft: store
            .case
            .state
            .draft
            .as_ref()
            .map(|value| value.record.clone()),
        cut: store
            .case
            .state
            .cut
            .as_ref()
            .map(|value| value.identity.clone()),
        actions: Vec::new(),
        unresolved_owners: BTreeMap::new(),
        incomplete_reason: Some("needs action".into()),
    };
    store.evidence.publication = Some(publication.clone());
    let incomplete = input(
        "ix-board/assessment-owner",
        "orphan",
        m67::Event::Publish(publication.clone()),
    );
    assert_eq!(m67::handle(&mut store, &incomplete), Err(Refusal::Unknown));
    publication
        .unresolved_owners
        .insert("finding".into(), "accountable owner".into());
    store.evidence.publication = Some(publication.clone());
    let exact = input(
        "ix-board/assessment-owner",
        "incomplete",
        m67::Event::Publish(publication.clone()),
    );
    let decision = recorded(m67::handle(&mut store, &exact).unwrap());
    assert_eq!(decision.state.phase, m67::Phase::Incomplete);
    assert_eq!(decision.state.published, Some(publication.clone()));
    assert_eq!(decision.effects, vec![m67::Effect::Publish(publication)]);
    assert!(!decision.emits.contains(&"E275"));
}

struct TurnStore {
    turn: Turn,
    selection: Option<Selection>,
    stop: Option<Stop>,
}

impl TurnOwner for TurnStore {
    fn current(&mut self) -> Result<Turn, Refusal> {
        Ok(self.turn.clone())
    }
    fn selected(&mut self) -> Result<Option<Selection>, Refusal> {
        Ok(self.selection.clone())
    }
    fn stop(&mut self, _: &Record) -> Result<Option<Stop>, Refusal> {
        Ok(self.stop.clone())
    }
}

#[test]
#[ignore = "requires the immutable owner repositories mounted read-only"]
#[trace("FR-019-AC-1", "FR-019-AC-6")]
fn role_turn_refuses_observed_or_foreign_moves_and_requires_exact_stop() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let repos = std::path::PathBuf::from(
        std::env::var_os("FACTORY_OWNER_REPOS").expect("owner repositories"),
    );
    let operations = renderer::verified_operations(&root, &repos).unwrap();
    let turn = Turn {
        role: Role::CodeLead,
        profile: record("ix-runtime/profile", "lead"),
        case: record("ix-board/M06", "ticket"),
        assignment: record("ix-board/M12", "assignment"),
        generation: record("ix-runtime/M26", "native"),
    };
    let selection = Selection {
        turn: turn.clone(),
        row: "m06_t07".into(),
        permission: record("ix-board/M29", "original-E159"),
        command: None,
    };
    let mut owner = TurnStore {
        turn: turn.clone(),
        selection: Some(selection),
        stop: None,
    };
    assert_eq!(
        guidance::installed_guide(&mut owner, &turn),
        Ok("skills/code-lead/references/factory.md")
    );
    assert_eq!(
        guidance::selected_move(&mut owner, &turn, &operations),
        Err(Refusal::NoMove)
    );
    owner.selection.as_mut().unwrap().row = "m06_t13".into();
    assert_eq!(
        guidance::selected_move(&mut owner, &turn, &operations),
        Err(Refusal::Unknown)
    );
    owner.selection.as_mut().unwrap().command = Some(guidance::NativeCommand {
        owner: "M06".into(),
        row: "m06_t13".into(),
        revision: "67bd3259f71f5751852d95c5ba3c81a0fbfb67ad".into(),
        actor: "code_lead_through_board".into(),
        trigger: "ix://agent-ix/ix-board/E041".into(),
        receipt: "ix://agent-ix/ix-board/E043".into(),
        binding: record("ix://agent-ix/ix-board/FR-057", "protected-command"),
    });
    assert_eq!(
        guidance::selected_move(&mut owner, &turn, &operations),
        Err(Refusal::Scope)
    );
    owner
        .selection
        .as_mut()
        .unwrap()
        .command
        .as_mut()
        .unwrap()
        .receipt = "ix://agent-ix/ix-board/E041".into();
    assert!(guidance::selected_move(&mut owner, &turn, &operations).is_ok());
    let request = record("native/stop", "E209");
    assert_eq!(
        guidance::allow_stop(&mut owner, &turn, &request),
        Err(Refusal::Unknown)
    );
    owner.stop = Some(Stop {
        turn: turn.clone(),
        request: record("native/stop", "other-request"),
        decision: record("ix-runtime/M30", "E210"),
        disposition: StopDisposition::AllowWait,
    });
    assert_eq!(
        guidance::allow_stop(&mut owner, &turn, &request),
        Err(Refusal::Scope)
    );
    owner.stop.as_mut().unwrap().request = request.clone();
    assert_eq!(
        guidance::allow_stop(&mut owner, &turn, &request),
        Ok(StopDisposition::AllowWait)
    );
}

#[test]
#[ignore = "requires the pinned local owner repositories, mounted read-only"]
#[trace("FR-1577-AC-2", "FR-019-AC-1")]
fn compare_role_guidance_and_generated_owner_table_cases() {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = package.join("../..");
    let repos = std::env::var_os("FACTORY_OWNER_REPOS").expect("owner repositories");
    let repos = Path::new(&repos);
    let rows = renderer::table_rows(&root, repos, "M25").unwrap();
    for (machine, rust) in [
        ("M25", include_str!("../src/launch.rs")),
        ("M35", include_str!("../src/worktree.rs")),
        ("M67", include_str!("../src/assessment.rs")),
    ] {
        for row in renderer::table_rows(&root, repos, machine).unwrap().keys() {
            assert!(
                rust.contains(&format!("\"{row}\"")),
                "{machine} row {row} has no named Rust route"
            );
        }
    }
    for (row, idle, placement) in [
        ("m25_t06_validating_1_1", false, m25::Placement::Local),
        ("m25_t06_validating_2_1", false, m25::Placement::Hosted),
        ("m25_t33_validating_1_1", true, m25::Placement::Local),
        ("m25_t33_validating_2_1", true, m25::Placement::Hosted),
    ] {
        let expected = rows.get(row).unwrap();
        let (mut store, claim) = launch(idle, placement);
        assert_eq!(expected.from, format!("{:?}", store.case.state.phase));
        let event = input(
            "ix-runtime/M26",
            "matching",
            m25::Event::Dispatch(Box::new(claim.clone())),
        );
        let decision = recorded(m25::handle(&mut store, &event).unwrap());
        assert_eq!(expected.id, decision.row);
        assert_eq!(expected.to, format!("{:?}", decision.state.phase));
        assert_eq!(decision.effects, vec![m25::Effect::Start(claim)]);
        assert!(decision.emits.is_empty());
    }
    renderer::check(&root, repos).unwrap();
    let first = renderer::render(&root, repos).unwrap();
    let second = renderer::render(&root, repos).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.len(), 5);
    let code_lead = &first[Path::new(Role::CodeLead.installed())];
    let reviewer = &first[Path::new(Role::Reviewer.installed())];
    assert!(
        code_lead
            .lines()
            .any(|line| line.contains("E040 | Observe only"))
    );
    assert!(
        reviewer
            .lines()
            .any(|line| line.contains("E196 | Observe only"))
    );
}

#[test]
#[ignore = "uses an isolated Git repository with the non-root Docker fixture"]
#[trace("FR-1596-AC-4")]
fn clean_request_does_not_remove_a_dirty_linked_git_worktree() {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let uid = status
        .lines()
        .find_map(|line| line.strip_prefix("Uid:"))
        .unwrap();
    assert_ne!(uid.split_whitespace().nth(1), Some("0"));
    let scratch = tempfile::tempdir().unwrap();
    let source = scratch.path().join("fixture-repo");
    std::fs::create_dir(&source).unwrap();
    let linked = scratch.path().join("fixture-linked");
    let git = |root: &Path, args: &[&str]| {
        let result = std::process::Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout).unwrap()
    };
    git(&source, &["init", "--initial-branch=base"]);
    git(
        &source,
        &[
            "worktree",
            "add",
            "--orphan",
            "-b",
            "feature",
            linked.to_str().unwrap(),
        ],
    );
    let user_file = linked.join("user-owned.txt");
    std::fs::write(&user_file, "Keep the user's changes.").unwrap();
    assert!(git(&linked, &["status", "--porcelain"]).contains("?? user-owned.txt"));

    let mut store = worktree_store(m35::Phase::Releasing);
    store.case.state.binding.path = linked.to_str().unwrap().to_owned();
    store.evidence.current_binding = Some(store.case.state.binding.clone());
    let resource = record("git", "exact-linked-copy");
    store.case.state.cleanup = Some(m35::Cleanup {
        occurrence: record("ix-board/release", "original"),
        binding: store.case.state.binding.clone(),
        authority: m35::ReleaseAuthority::BoardRelease(record("ix-board/M49", "qualified-release")),
        independent_disposition: None,
        resources: vec![resource.clone()],
        exclusions: Vec::new(),
    });
    store.evidence.cleanup_duty = Some(m35::CleanupDuty::NoDuty(record(
        "ix-board/M14",
        "verified-absence",
    )));
    let alleged = vec![m35::ResourceDisposition::Removed {
        resource,
        receipt: record("git", "alleged-removal"),
    }];
    store.evidence.resources = Some(alleged.clone());
    let request = input(
        "ix-board/worktree",
        "attempt",
        m35::Event::ConfirmCleanup(alleged),
    );
    assert_eq!(m35::handle(&mut store, &request), Err(Refusal::Unknown));
    assert_eq!(store.case.state.phase, m35::Phase::Releasing);
    assert_eq!(
        std::fs::read_to_string(user_file).unwrap(),
        "Keep the user's changes."
    );
}

#[test]
#[ignore = "requires the pinned Quire distribution and owner Git objects in a non-root Docker fixture"]
#[trace("FR-1577-AC-2", "FR-1596-AC-3", "FR-1622-AC-2")]
fn independent_owner_adapter_agrees_with_selected_generated_cases() {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    use factory_machine::Code;
    use factory_machine::model::{Machine, Policy};
    use factory_machine::quire::{Artifact, Corpus};
    use serde_json::{Value, json};

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let owners = std::path::PathBuf::from(
        std::env::var_os("FACTORY_OWNER_REPOS").expect("owner repositories"),
    );
    let modules = std::path::PathBuf::from(
        std::env::var_os("FACTORY_QUIRE_NODE_MODULES").expect("pinned Quire"),
    );
    let business = std::path::PathBuf::from(
        std::env::var_os("FACTORY_QUIRE_BUSINESS_MODULE").expect("pinned business module"),
    );
    let mut distributions: Vec<_> = [
        ("spec-artifacts-iso", "0.3.0"),
        ("spec-artifacts-process", "0.3.0"),
        ("spec-objects-enterprise", "0.2.0"),
        ("spec-objects-governance", "0.2.0"),
    ]
    .into_iter()
    .map(|(name, version)| json!({"root":modules.join("@agent-ix").join(name), "version":version}))
    .collect();
    distributions.push(json!({"root":business,"version":"0.12.0"}));
    let dev_team = "f253da83143947cdcf21f562fb2183aa29cd51f0";
    let owner_revisions = [
        ("ix-board", "67bd3259f71f5751852d95c5ba3c81a0fbfb67ad"),
        ("ix-runtime", "11f267cda138309d9bdf89db2c7fd4745262e3f3"),
        ("ix-relay", "568263cef992b6ec8caec8c3d6efc06a81e08a4b"),
        ("ix-build", "d01deb51af1e252a6a55db0f39308e891e896fbd"),
        ("quoin", "602dced53e1b452265ed032e8b205ff858a01176"),
    ];
    let mut repositories =
        vec![json!({"identity": "agent-ix/dev-team", "root": root, "revision": dev_team})];
    repositories.extend(owner_revisions.into_iter().map(|(repo, revision)| {
        json!({"identity":format!("agent-ix/{repo}"),"root":owners.join(repo),"revision":revision})
    }));
    let corpus: Corpus = serde_json::from_value(json!({
        "quire": modules.join("@agent-ix/quire-cli-linux-x64/bin/quire"),
        "cli_version":"0.62.1","engine_version":"0.75.0","modules":distributions,
        "repositories":repositories,
        "common_contract":{"repository":"agent-ix/dev-team","path":"spec/functional/FR-020-factory-operating-contract.md","id":"FR-020","revision":"aba3ce767b18eb268c1bbbb18876d9297d0da7a9"},
        "catalogue":{"repository":"agent-ix/dev-team","path":"spec/functional/FR-1546-factory-event-catalogue.md","id":"FR-1546"},
        "envelope":{"repository":"agent-ix/dev-team","path":"spec/contracts/factory-event-envelope.md","id":"factory-event-envelope"}
    })).unwrap();
    let snapshots = tempfile::tempdir().unwrap();
    let snapshot_roots: Vec<_> = corpus
        .repositories
        .iter()
        .map(|repo| {
            let path = snapshots
                .path()
                .join(repo.identity.strip_prefix("agent-ix/").unwrap());
            std::fs::create_dir(&path).unwrap();
            let archive = Command::new("git")
                .current_dir(&repo.root)
                .args(["archive", &repo.revision, "spec"])
                .output()
                .unwrap();
            assert!(
                archive.status.success(),
                "{}",
                String::from_utf8_lossy(&archive.stderr)
            );
            let mut extract = Command::new("tar")
                .current_dir(&path)
                .arg("-xf")
                .arg("-")
                .stdin(Stdio::piped())
                .spawn()
                .unwrap();
            extract
                .stdin
                .take()
                .unwrap()
                .write_all(&archive.stdout)
                .unwrap();
            assert!(extract.wait().unwrap().success());
            (repo.identity.clone(), path)
        })
        .collect();
    let scenarios = [
        (
            "M25",
            "role-lane-launch/machine_m25.md",
            "m25_t06_validating_1_1",
            "FR-1577-AC-2",
        ),
        (
            "M35",
            "worktree-candidate/machine_m35.md",
            "m35_t21_mergeobserved_1_1",
            "FR-1596-AC-3",
        ),
        (
            "M67",
            "assessment/machine_m67.md",
            "m67_t09_drafted_1_1",
            "FR-1622-AC-2",
        ),
    ];
    for (machine, path, row, criterion) in scenarios {
        let artifact = Artifact {
            repository: "agent-ix/dev-team".into(),
            path: format!("spec/machines/{path}").into(),
            id: machine.into(),
            revision: None,
        };
        // A named requirement here is comparison data, not provider authority.
        // Keep the shared tool's SWM-1745 diagnostic independently visible.
        match Machine::load(&corpus, &artifact) {
            Ok(model) => {
                let manifest = factory_machine::cases::generate(&model, &Policy::default());
                assert!(
                    manifest
                        .cases
                        .iter()
                        .any(|case| case.expected.row.as_deref() == Some(row))
                );
            }
            Err(findings) => {
                assert!(
                    findings
                        .iter()
                        .all(|finding| finding.code == Code::Reference
                            && finding
                                .detail
                                .contains("has no unique pinned effect declaration")),
                    "{machine}: {findings:#?}"
                );
                eprintln!(
                    "{machine} factory-machine authority finding: {}",
                    findings[0]
                );
            }
        }
        let path = snapshot_roots[0].1.join(&artifact.path);
        let mut command = Command::new(&corpus.quire);
        command.args(["--diagnostics-format", "json", "extract", "--semantic"]);
        for module in &corpus.modules {
            command.arg("--module").arg(&module.root);
        }
        for (identity, directory) in &snapshot_roots {
            command
                .arg("--repo")
                .arg(format!("{identity}={}", directory.display()));
        }
        let output = command.arg(path).output().unwrap();
        assert!(
            output.status.success(),
            "{machine}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let extracted: Value = serde_json::from_slice(&output.stdout).unwrap();
        let operating = extracted["semantic"]["record"]["operating_contract"]["transitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|binding| binding["id"] == row)
            .unwrap();
        let reference = format!("ix://agent-ix/dev-team/{criterion}");
        assert!(
            operating["permitted_effects"]
                .as_array()
                .unwrap()
                .iter()
                .any(|effect| effect.as_str() == Some(&reference))
        );
        let expected = extracted["semantic"]["model"]["transitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|transition| transition["trigger"] == operating["operation"])
            .unwrap();
        let actual = match machine {
            "M25" => {
                let (mut store, claim) = launch(false, m25::Placement::Local);
                let event = input(
                    "ix-runtime/M26",
                    "dispatch",
                    m25::Event::Dispatch(Box::new(claim.clone())),
                );
                let decision = recorded(m25::handle(&mut store, &event).unwrap());
                assert_eq!(decision.effects, vec![m25::Effect::Start(claim)]);
                (
                    decision.row,
                    format!("{:?}", decision.state.phase),
                    decision.emits,
                    decision.effects.len(),
                )
            }
            "M35" => {
                let mut store = worktree_store(m35::Phase::MergeObserved);
                let actual = m35::Merge {
                    receipt: record("ix-board/github", "provider-merge"),
                    candidate: candidate(),
                    commit: "merged".into(),
                };
                let disposition = m35::MergeDisposition {
                    commit: record("ix-board/M31", "commit"),
                    reported: record("ix-board/M29", "E161"),
                    intent: record("ix-board/M31", "intent"),
                    binding: worktree(),
                    merged: actual.clone(),
                };
                store.case.state.merge = Some(actual.clone());
                store.evidence.merge_readback = Some(actual);
                store.evidence.merge_disposition = Some(disposition.clone());
                let event = input(
                    "ix-board/delivery",
                    "protected",
                    m35::Event::ProtectedMerge(disposition),
                );
                let decision = recorded(m35::handle(&mut store, &event).unwrap());
                assert!(decision.effects.is_empty());
                (
                    decision.row,
                    format!("{:?}", decision.state.phase),
                    decision.emits,
                    decision.effects.len(),
                )
            }
            _ => {
                let mut store = assessment();
                let draft = store.case.state.draft.as_ref().unwrap();
                store.evidence.review = Some(m67::ReviewReadback {
                    outcome: m67::Review::Accepted {
                        draft: draft.record.clone(),
                    },
                    outer_draft: draft.record.clone(),
                    cut: draft.cut.clone(),
                    receipt: record("reviewer", "review"),
                    reviewer: Some(principal("reviewer")),
                    exemption: None,
                });
                store.evidence.review_grant =
                    Some(review_grant(&store.case.state, principal("reviewer")));
                let event = input(
                    "reviewer",
                    "review",
                    m67::Event::Review(m67::Review::Accepted {
                        draft: draft.record.clone(),
                    }),
                );
                let decision = recorded(m67::handle(&mut store, &event).unwrap());
                assert!(decision.effects.is_empty());
                (
                    decision.row,
                    format!("{:?}", decision.state.phase),
                    decision.emits,
                    decision.effects.len(),
                )
            }
        };
        let expected_effects = usize::from(machine == "M25");
        let check = |actual_row: &str, state: &str, events: &[&str], effects: usize| {
            row == actual_row
                && expected["to"] == state
                && operating["emitted_events"] == json!(events)
                && effects == expected_effects
        };
        assert!(
            check(actual.0, &actual.1, &actual.2, actual.3),
            "{machine}: {actual:?}"
        );
        assert!(!check(actual.0, "wrong-target", &actual.2, actual.3));
        assert!(!check(actual.0, &actual.1, &actual.2, actual.3 + 1));
    }
}

#[test]
#[trace("FR-1577-AC-6", "FR-1577-AC-7")]
fn idle_activation_requires_original_lane_binding_and_spent_claim() {
    let (mut store, claim) = launch(true, m25::Placement::Hosted);
    let dispatch = input(
        "ix-runtime/M26",
        "original-dispatch",
        m25::Event::Dispatch(Box::new(claim.clone())),
    );
    assert_eq!(
        recorded(m25::handle(&mut store, &dispatch).unwrap()).row,
        "m25_t33_validating_2_1"
    );
    store.evidence.spent_claim = Some(claim.record.clone());
    store.evidence.startup = Some(native());
    let started = input(
        "ix-relay/session-start",
        "E112",
        m25::Event::SessionStart(native()),
    );
    assert_eq!(
        recorded(m25::handle(&mut store, &started).unwrap())
            .state
            .phase,
        m25::Phase::Detected
    );
    let mut foreign = native();
    foreign.generation = "foreign-generation".into();
    store.evidence.binding = Some(foreign);
    assert_eq!(
        m25::handle(
            &mut store,
            &input("ix-runtime/M26", "foreign", m25::Event::Bound(native()))
        ),
        Err(Refusal::Scope)
    );
    store.evidence.binding = Some(native());
    let registration = record("ix-relay/M16", "E113");
    verification_fixture(&mut store, &registration);
    let bound = input(
        "ix-runtime/M26",
        "idle-binding",
        m25::Event::Bound(native()),
    );
    let result = recorded(m25::handle(&mut store, &bound).unwrap());
    assert_eq!(result.row, "m25_t34_detected_1_1");
    assert!(result.emits.is_empty());
    store.evidence.registration = Some(registration.clone());
    let verified = input(
        "ix-relay/M16",
        "E113",
        m25::Event::Registered {
            native: native(),
            home: home(),
            receipt: registration,
        },
    );
    assert_eq!(
        recorded(m25::handle(&mut store, &verified).unwrap())
            .state
            .phase,
        m25::Phase::Verified
    );
    let grant = record("ix-runtime/M27", "idle-active");
    store.evidence.active_grant = Some(grant.clone());
    let active = input(
        "ix-runtime/M26",
        "E145",
        m25::Event::Activated {
            native: native(),
            grant,
        },
    );
    let decision = recorded(m25::handle(&mut store, &active).unwrap());
    assert_eq!(decision.row, "m25_t35_verified_1_1");
    assert_eq!(decision.state.phase, m25::Phase::Active);
    assert!(matches!(
        decision.state.scope.assignment,
        m25::Assignment::Idle { .. }
    ));
    assert!(decision.effects.is_empty());
}

#[test]
#[trace("FR-1596-AC-4")]
fn missing_safety_and_foreign_duty_preserve_worktree_custody() {
    let mut store = worktree_store(m35::Phase::Releasing);
    let resource = record("git", "original-checkout");
    let cleanup = m35::Cleanup {
        occurrence: record("ix-board/release", "original-cleanup"),
        binding: worktree(),
        authority: m35::ReleaseAuthority::BoardRelease(record("ix-board/M49", "original-release")),
        independent_disposition: None,
        resources: vec![resource.clone()],
        exclusions: Vec::new(),
    };
    store.case.state.cleanup = Some(cleanup.clone());
    let duty = m35::Duty {
        obligation: record("ix-board/M14", "cleanup-duty"),
        deadline: record("ix-board/M14", "exact-deadline"),
        operation: cleanup.occurrence,
        binding: worktree(),
    };
    store.case.state.duty = Some(duty.clone());
    let removed = vec![m35::ResourceDisposition::Removed {
        resource: resource.clone(),
        receipt: record("git", "removed"),
    }];
    store.evidence.resources = Some(removed.clone());
    let foreign = m35::Duty {
        deadline: record("ix-board/M14", "foreign-deadline"),
        ..duty.clone()
    };
    store.evidence.cleanup_duty = Some(m35::CleanupDuty::Required(Box::new(foreign)));
    let confirmation = |name| {
        input(
            "ix-board/worktree",
            name,
            m35::Event::ConfirmCleanup(removed.clone()),
        )
    };
    assert_eq!(
        m35::handle(&mut store, &confirmation("foreign")),
        Err(Refusal::Scope)
    );
    store.evidence.cleanup_duty = Some(m35::CleanupDuty::Required(Box::new(duty)));
    assert_eq!(
        m35::handle(&mut store, &confirmation("missing-safe-removal")),
        Err(Refusal::Unknown)
    );
    assert_eq!(store.case.state.phase, m35::Phase::Releasing);
    let preserved = vec![m35::ResourceDisposition::Preserved {
        resource,
        custody: record("worktree-owner", "accepted-dirty-copy"),
    }];
    store.evidence.resources = Some(preserved.clone());
    let event = input(
        "ix-board/worktree",
        "preserved",
        m35::Event::ConfirmCleanup(preserved),
    );
    let decision = recorded(m35::handle(&mut store, &event).unwrap());
    assert_eq!(decision.state.phase, m35::Phase::Preserved);
    assert!(decision.effects.is_empty());
}

#[test]
#[trace("FR-1622-AC-1", "FR-1622-AC-4")]
fn assessment_rejects_stale_source_and_seals_only_attributable_coverage() {
    let mut store = assessment();
    store.case.state.phase = m67::Phase::Collecting;
    store.case.state.draft = None;
    store.case.state.cut = None;
    let policy = m67::SourcePolicy {
        owner: "ix-board/M64".into(),
        maximum_age: 2,
        minimum_numerator: 3,
        denominator: 4,
    };
    store.evidence.source_policy = Some(BTreeMap::from([("measurement".into(), policy)]));
    let mut cut = m67::Cut {
        identity: record("ix-board/assessment", "cut"),
        period: store.case.state.period.clone(),
        collected_at: 6,
        sources: BTreeMap::from([(
            "measurement".into(),
            m67::Source {
                observation: record("ix-board/M64", "sample"),
                observed_at: 1,
                numerator: 3,
                denominator: 4,
            },
        )]),
        gaps: BTreeMap::from([("measurement".into(), "one missing lane".into())]),
    };
    store.evidence.sources = Some(cut.sources.clone());
    let event = input("assessor", "stale-evidence", m67::Event::Seal(cut.clone()));
    let refusal = recorded(m67::handle(&mut store, &event).unwrap());
    assert_eq!(refusal.row, "m67_t06_collecting_1_1");
    assert_eq!(refusal.refusal, Some(Refusal::Unknown));
    assert!(refusal.effects.is_empty());
    assert!(store.case.state.cut.is_none());
    cut.sources.get_mut("measurement").unwrap().observed_at = 5;
    store.evidence.sources = Some(cut.sources.clone());
    let event = input("assessor", "known-evidence", m67::Event::Seal(cut.clone()));
    let decision = recorded(m67::handle(&mut store, &event).unwrap());
    assert_eq!(decision.row, "m67_t04_collecting_1_1");
    assert_eq!(decision.state.cut, Some(cut));
    assert_eq!(decision.state.phase, m67::Phase::Evaluating);
}

fn verification_fixture(store: &mut LaunchStore, receipt: &Record) -> m25::VerificationClock {
    let clock = m25::VerificationClock {
        deadline: m25::Deadline {
            record: record("dev-team/launcher", "K25-2"),
            launch: store.case.subject.clone(),
            phase: m25::Phase::Bound,
            expires: 12,
        },
        attempt: record("dev-team/launcher", "initial-verification"),
        native: native(),
        armed_at: 1,
    };
    store.evidence.verification = Some(m25::Verification::Armed(clock.clone()));
    store.evidence.verified_registration = Some(m25::VerifiedRegistration {
        receipt: receipt.clone(),
        deadline: clock.deadline.record.clone(),
        attempt: clock.attempt.clone(),
        observed_at: 5,
    });
    store.evidence.now = Some(6);
    clock
}

fn review_grant(state: &m67::State, reviewer: m67::Principal) -> m67::ReviewGrant {
    m67::ReviewGrant {
        assessment: state.assessment.clone(),
        draft: state.draft.as_ref().unwrap().record.clone(),
        cut: state.cut.as_ref().unwrap().identity.clone(),
        reviewer,
        role_binding: record("ix-runtime/M29", "qualified-reviewer"),
    }
}

#[test]
#[trace("FR-1577-AC-5", "FR-1577-AC-7")]
fn registration_settles_only_the_original_armed_k25_2() {
    let (mut store, claim) = launch(true, m25::Placement::Local);
    store.case.state.phase = m25::Phase::Detected;
    store.case.state.native = Some(native());
    store.case.state.claim = Some(claim.record.clone());
    store.evidence.binding = Some(native());
    store.evidence.spent_claim = Some(claim.record);
    let receipt = record("ix-relay/M16", "E113");
    store.evidence.registration = Some(receipt.clone());
    let clock = verification_fixture(&mut store, &receipt);
    let bound = input("ix-runtime/M26", "bound", m25::Event::Bound(native()));
    let state = recorded(m25::handle(&mut store, &bound).unwrap()).state;
    assert_eq!(
        state.verification,
        Some(m25::Verification::Armed(clock.clone()))
    );
    let registration = |id| {
        input(
            "ix-relay/M16",
            id,
            m25::Event::Registered {
                native: native(),
                home: home(),
                receipt: receipt.clone(),
            },
        )
    };
    let readback = store.evidence.verified_registration.clone().unwrap();
    store
        .evidence
        .verified_registration
        .as_mut()
        .unwrap()
        .attempt = record("dev-team/launcher", "different-attempt");
    assert_eq!(
        m25::handle(&mut store, &registration("foreign-attempt")),
        Err(Refusal::Scope)
    );
    assert_eq!(store.case.state, state);
    store.evidence.verified_registration = Some(readback);
    store.evidence.now = Some(clock.deadline.expires);
    assert_eq!(
        m25::handle(&mut store, &registration("late")),
        Err(Refusal::Stale)
    );
    assert_eq!(store.case.state, state);
    store.evidence.active_grant = Some(record("ix-runtime/M27", "activation"));
    let activation = input(
        "ix-runtime/M26",
        "E145-too-early",
        m25::Event::Activated {
            native: native(),
            grant: store.evidence.active_grant.clone().unwrap(),
        },
    );
    assert_eq!(m25::handle(&mut store, &activation), Err(Refusal::NoMove));

    // A separate successful store has never reached the original deadline.
    let mut timely = Store::new(state, store.evidence.clone());
    timely.evidence.now = Some(clock.deadline.expires - 1);
    let verified = recorded(m25::handle(&mut timely, &registration("timely")).unwrap());
    assert_eq!(verified.row, "m25_t13_bound_1_1");
    assert_eq!(verified.state.phase, m25::Phase::Verified);
    assert_eq!(
        verified.state.verification,
        Some(m25::Verification::Cancelled {
            clock: clock.clone(),
            by: receipt.clone(),
        })
    );
    assert_eq!(
        verified.evidence,
        vec![receipt, clock.deadline.record, clock.attempt]
    );
    assert!(verified.effects.is_empty());
    assert!(verified.emits.is_empty());
}

#[test]
#[trace("FR-1577-AC-3", "FR-1577-AC-4")]
fn attachment_cannot_claim_or_delegate_the_existing_seat() {
    let (mut store, _) = launch(false, m25::Placement::Local);
    store.case.state.route = m25::Route::Attach;
    store.case.state.native = Some(native());
    let original = m25::Residue {
        resource: record("ix-runtime/M27", "already-running-seat"),
        owner: "ix-runtime/M27".into(),
    };
    let own = m25::Residue {
        resource: record("ix-relay/M16", "attachment-attempt-record"),
        owner: "ix-relay/M16".into(),
    };
    let mut wrong = original.clone();
    wrong.resource.revision = "later-revision".into();
    let mut provenance = m25::AttachmentResources {
        launch: store.case.subject.clone(),
        native: native(),
        existing: BTreeSet::from([original]),
        created: BTreeMap::from([(
            own.clone(),
            record("dev-team/launcher", "created-by-attach"),
        )]),
    };
    provenance.created.insert(
        wrong.clone(),
        record("dev-team/launcher", "conflicting-creation-report"),
    );
    store.evidence.attachment_resources = Some(provenance);
    let failure = record("dev-team/launcher", "failed-attachment");
    store.evidence.original_failure = Some(failure.clone());
    store.evidence.residue = Some(BTreeSet::from([wrong.clone()]));
    let failed = |id| {
        input(
            "dev-team/launcher",
            id,
            m25::Event::Failure(failure.clone()),
        )
    };
    assert_eq!(
        m25::handle(&mut store, &failed("original-seat")),
        Err(Refusal::Scope)
    );
    assert!(store.case.state.residue.is_empty());
    store.evidence.residue = Some(BTreeSet::from([own.clone()]));
    let qualified = recorded(m25::handle(&mut store, &failed("own-residue")).unwrap());
    assert_eq!(qualified.state.residue, BTreeSet::from([own.clone()]));
    assert!(qualified.effects.is_empty());

    store.evidence.cleanup_authority = Some(record("dev-team/launcher", "original-cleanup"));
    let cleanup = |id| input("dev-team/launcher", id, m25::Event::CleanupRequested);
    let mut foreign_state = qualified.state.clone();
    foreign_state.residue = BTreeSet::from([wrong]);
    let mut foreign = Store::new(foreign_state, store.evidence.clone());
    assert_eq!(
        m25::handle(&mut foreign, &cleanup("foreign")),
        Err(Refusal::Scope)
    );
    let intent = recorded(m25::handle(&mut store, &cleanup("own")).unwrap());
    assert_eq!(
        intent.effects,
        vec![m25::Effect::RequestOwnerDisposition(own)]
    );
}

#[test]
#[trace("FR-1596-AC-2")]
fn e165_must_join_the_original_queued_or_admitted_request() {
    fn end(
        store: &mut WorktreeStore,
        receipt: m35::BuildResult,
    ) -> Result<Delivery<m35::State, m35::Effect>, Refusal> {
        store.evidence.original_build = Some(receipt.build.clone());
        store.evidence.terminal_build = Some(receipt.clone());
        let id = receipt.receipt.id.clone();
        m35::handle(
            store,
            &input("ix-build/result", &id, m35::Event::BuildEnded(receipt)),
        )
    }
    for admitted in [false, true] {
        let mut store = worktree_store(m35::Phase::Editing);
        let mut build = m35::Build {
            request: record("ix-build/M36", "original-request"),
            owner: "ix-build-instance".into(),
            operation: record("ix-build/M36", "original-operation"),
            worktree: worktree(),
            source: "original-source".into(),
            execution: None,
        };
        store.evidence.original_build = Some(build.clone());
        let mut queued = input("ix-build/M36", "E163", m35::Event::Queue(build.clone()));
        queued.version = 2;
        let queued = recorded(m35::handle(&mut store, &queued).unwrap());
        assert_eq!(queued.row, "m35_t08_editing_1_1");
        if admitted {
            build.execution = Some((
                record("ix-build/scheduler", "placement"),
                record("ix-build/scheduler", "attempt"),
            ));
            store.evidence.original_build = Some(build.clone());
            let event = input(
                "ix-build/scheduler",
                "E164",
                m35::Event::BuildAdmitted(build.clone()),
            );
            let decision = recorded(m35::handle(&mut store, &event).unwrap());
            assert_eq!(decision.row, "m35_t09_verifying_2_1");
        }
        let result = m35::BuildResult {
            build: build.clone(),
            receipt: record("ix-build/result", "E165"),
            outcome: if admitted {
                m35::BuildOutcome::Exited(0)
            } else {
                m35::BuildOutcome::DidNotRun(record("ix-build/result", "definitive-no-execution"))
            },
        };
        let saved = store.case.state.clone();
        let mut foreign_builds = vec![
            m35::Build {
                request: record("ix-build/M36", "foreign"),
                ..build.clone()
            },
            m35::Build {
                owner: "foreign-instance".into(),
                ..build.clone()
            },
            m35::Build {
                source: "foreign-revision".into(),
                ..build.clone()
            },
            m35::Build {
                operation: record("ix-build/M36", "foreign-operation"),
                ..build.clone()
            },
        ];
        if let Some((placement, attempt)) = &build.execution {
            foreign_builds.push(m35::Build {
                execution: Some((
                    record("ix-build/scheduler", "foreign-placement"),
                    attempt.clone(),
                )),
                ..build.clone()
            });
            foreign_builds.push(m35::Build {
                execution: Some((
                    placement.clone(),
                    record("ix-build/scheduler", "foreign-attempt"),
                )),
                ..build.clone()
            });
        } else {
            foreign_builds.push(m35::Build {
                execution: Some((
                    record("ix-build/scheduler", "unexpected-placement"),
                    record("ix-build/scheduler", "unexpected-attempt"),
                )),
                ..build.clone()
            });
        }
        for (index, foreign) in foreign_builds.into_iter().enumerate() {
            let foreign = m35::BuildResult {
                build: foreign,
                receipt: record("ix-build/result", &format!("foreign-E165-{index}")),
                outcome: result.outcome.clone(),
            };
            assert!(matches!(
                end(&mut store, foreign),
                Err(Refusal::Scope | Refusal::Unknown)
            ));
            assert_eq!(store.case.state, saved);
        }
        let decision = recorded(end(&mut store, result.clone()).unwrap());
        assert_eq!(decision.row, "m35_t10editing_verifying_1_1");
        assert_eq!(decision.state.phase, m35::Phase::Editing);
        assert!(decision.state.builds.is_empty());
        assert_eq!(
            decision.state.terminal_builds,
            BTreeMap::from([(build.request.clone(), result.clone())])
        );
        assert_eq!(
            decision.evidence,
            vec![build.request, result.receipt.clone()]
        );
        assert!(decision.effects.is_empty());
        assert!(decision.emits.is_empty());
        assert_eq!(end(&mut store, result), Ok(Delivery::Replayed(decision)));
    }
}

#[test]
#[trace("FR-1596-AC-4", "FR-1596-AC-5")]
fn uncertain_creation_settles_only_after_its_original_e084_and_e207() {
    let mut store = worktree_store(m35::Phase::Reserved);
    let attempt = record("ix-board/worktree", "original-creation");
    let checkout = record("git", "possible-checkout");
    let excluded = record("git", "source-checkout");
    let original = m35::CreationReadback {
        attempt: attempt.clone(),
        evidence: record("ix-board/worktree", "creation-timed-out"),
        expiry: 10,
        disposition: m35::CreationDisposition::Possible(BTreeSet::from([checkout.clone()])),
    };
    store.case.state.creation = Some(attempt.clone());
    store.evidence.creation = Some(original.clone());
    store.evidence.now = Some(10);
    let event = input(
        "ix-board/worktree",
        "expiry",
        m35::Event::CreationExpired(original.clone()),
    );
    let decision = recorded(m35::handle(&mut store, &event).unwrap());
    assert_eq!(decision.state.uncertain_creation, Some(original.clone()));
    assert!(decision.state.cleanup.is_none());
    let duty = m35::Duty {
        operation: attempt.clone(),
        obligation: record("ix-board/M14", "original-E084"),
        deadline: record("ix-board/M14", "original-deadline"),
        binding: worktree(),
    };
    let scope = m35::CreationCleanup {
        duty: duty.clone(),
        original_readback: original.evidence,
        resources: vec![checkout.clone()],
        exclusions: vec![excluded.clone()],
    };
    let resources = vec![m35::ResourceDisposition::Preserved {
        resource: checkout,
        custody: record("named-preservation-owner", "owner-accepted"),
    }];
    store.evidence.resources = Some(resources.clone());
    store.evidence.cleanup_duty = Some(m35::CleanupDuty::Required(Box::new(duty.clone())));
    let confirm = |id| {
        input(
            "ix-board/worktree",
            id,
            m35::Event::ConfirmCleanup(resources.clone()),
        )
    };
    assert_eq!(
        m35::handle(&mut store, &confirm("without-duty")),
        Err(Refusal::Unknown)
    );
    store.evidence.obligation = Some(duty.clone());
    store.evidence.creation_cleanup = Some(m35::CreationCleanup {
        resources: vec![excluded],
        ..scope.clone()
    });
    let admit_duty = |id| input("ix-board/M14", id, m35::Event::Obligation(duty.clone()));
    assert_eq!(
        m35::handle(&mut store, &admit_duty("wrong-residue")),
        Err(Refusal::Scope)
    );
    store.evidence.creation_cleanup = Some(scope.clone());
    let admitted = recorded(m35::handle(&mut store, &admit_duty("exact-E084")).unwrap());
    assert_eq!(admitted.row, "m35_t40_releasing_1_1");
    assert_eq!(admitted.state.creation_cleanup, Some(scope.clone()));
    let mut wrong = scope.clone();
    wrong.duty.operation = record("ix-board/worktree", "successor-creation");
    store.evidence.creation_disposition = Some(m35::CreationDispositionReceipt {
        receipt: record("ix-board/worktree", "foreign-E207"),
        scope: wrong,
        dispositions: resources.clone(),
    });
    assert_eq!(
        m35::handle(&mut store, &confirm("foreign-E207")),
        Err(Refusal::Scope)
    );
    store.evidence.creation_disposition = Some(m35::CreationDispositionReceipt {
        receipt: record("ix-board/worktree", "exact-E207"),
        scope: scope.clone(),
        dispositions: resources.clone(),
    });
    let preserved = recorded(m35::handle(&mut store, &confirm("exact-E207")).unwrap());
    assert_eq!(preserved.row, "m35_t26_releasing_1_1");
    assert_eq!(preserved.state.phase, m35::Phase::Preserved);
    assert_eq!(preserved.state.creation_cleanup, Some(scope));
    assert!(preserved.effects.is_empty());
    assert!(preserved.emits.is_empty());
    assert_eq!(preserved.evidence[0], attempt);
    assert_eq!(preserved.evidence[1], duty.obligation);
}

#[test]
#[trace("FR-1622-AC-2")]
fn e490_cannot_change_its_original_outcome_or_borrow_another_review_grant() {
    let mut store = assessment();
    let draft = store.case.state.draft.as_ref().unwrap().clone();
    let reviewer = principal("reviewer");
    let accepted = m67::Review::Accepted {
        draft: draft.record.clone(),
    };
    let changes = m67::Review::ChangesRequested {
        draft: draft.record.clone(),
    };
    let readback = |id| m67::ReviewReadback {
        outcome: accepted.clone(),
        outer_draft: draft.record.clone(),
        cut: draft.cut.clone(),
        receipt: record("reviewer", id),
        reviewer: Some(reviewer.clone()),
        exemption: None,
    };
    store.evidence.review = Some(readback("flipped"));
    let flipped = input("reviewer", "flipped", m67::Event::Review(changes));
    assert_eq!(m67::handle(&mut store, &flipped), Err(Refusal::Scope));
    store.evidence.review = Some(readback("missing-grant"));
    let event = |id| input("reviewer", id, m67::Event::Review(accepted.clone()));
    assert_eq!(
        m67::handle(&mut store, &event("missing-grant")),
        Err(Refusal::Unknown)
    );
    let exact = review_grant(&store.case.state, reviewer);
    let mut wrong = exact.clone();
    wrong.reviewer.session.revision = "other-generation".into();
    store.evidence.review_grant = Some(wrong);
    store.evidence.review = Some(readback("foreign-grant"));
    assert_eq!(
        m67::handle(&mut store, &event("foreign-grant")),
        Err(Refusal::Scope)
    );
    assert_eq!(store.case.state.phase, m67::Phase::Drafted);
    store.evidence.review_grant = Some(exact.clone());
    store.evidence.review = Some(readback("exact"));
    let decision = recorded(m67::handle(&mut store, &event("exact")).unwrap());
    assert_eq!(decision.row, "m67_t09_drafted_1_1");
    assert_eq!(decision.state.phase, m67::Phase::Reviewed);
    assert_eq!(
        decision.evidence,
        vec![
            record("reviewer", "exact"),
            draft.cut,
            exact.reviewer.grant,
            exact.role_binding
        ]
    );
}

#[test]
#[trace("FR-1622-AC-3")]
fn completion_requires_each_original_action_owner_readback() {
    let mut store = assessment();
    let draft = store.case.state.draft.as_ref().unwrap().clone();
    store.case.state.phase = m67::Phase::ActionsRecorded;
    store.case.state.review = Some(m67::ReviewReadback {
        outcome: m67::Review::Accepted {
            draft: draft.record.clone(),
        },
        outer_draft: draft.record.clone(),
        cut: draft.cut.clone(),
        receipt: record("reviewer", "review"),
        reviewer: Some(principal("reviewer")),
        exemption: None,
    });
    let action = m67::Action {
        finding: "finding".into(),
        disposition: m67::ActionDisposition::Owned {
            record: record("ix-board/M66", "improvement"),
            responsible: "original responsible party".into(),
        },
    };
    store.case.state.actions = vec![action.clone()];
    store.evidence.actions = Some(vec![action.clone()]);
    let publication = m67::Publication {
        record: record("ix-board/assessment", "completion"),
        draft: Some(draft.record.clone()),
        cut: Some(draft.cut.clone()),
        actions: vec![action.clone()],
        unresolved_owners: BTreeMap::new(),
        incomplete_reason: None,
    };
    store.evidence.publication = Some(publication.clone());
    let publish = |id| {
        input(
            "ix-board/assessment-owner",
            id,
            m67::Event::Publish(publication.clone()),
        )
    };
    assert_eq!(
        m67::handle(&mut store, &publish("missing")),
        Err(Refusal::Unknown)
    );
    let receipt = record("ix-board/M66", "original-action-receipt");
    let exact = m67::ActionReadback {
        assessment: store.case.state.assessment.clone(),
        draft: draft.record,
        cut: draft.cut,
        action,
        receipt: receipt.clone(),
    };
    let wrong = m67::ActionReadback {
        receipt: record("ix-board/M01", "foreign-action-receipt"),
        ..exact.clone()
    };
    store
        .evidence
        .action_readbacks
        .insert("finding".into(), wrong);
    assert_eq!(
        m67::handle(&mut store, &publish("foreign")),
        Err(Refusal::Scope)
    );
    assert_eq!(store.case.state.phase, m67::Phase::ActionsRecorded);
    assert!(store.case.state.published.is_none());
    store
        .evidence
        .action_readbacks
        .insert("finding".into(), exact);
    let result = recorded(m67::handle(&mut store, &publish("exact")).unwrap());
    assert_eq!(result.row, "m67_t14_actionsrecorded_1_1");
    assert_eq!(result.state.phase, m67::Phase::Completed);
    assert_eq!(result.evidence, vec![publication.record.clone(), receipt]);
    assert_eq!(
        result.effects,
        vec![
            m67::Effect::Publish(publication.clone()),
            m67::Effect::OfferToDutyOwner(publication.record)
        ]
    );
}

struct Ingress<E, S, F> {
    approved: E,
    original: Option<Receipt<E, S, F>>,
}

impl<E: Clone, S: Clone, F: Clone> Admission<E, S, F, E> for Ingress<E, S, F> {
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<E, S, F>>, Refusal> {
        Ok(self
            .original
            .as_ref()
            .filter(|receipt| {
                receipt.original.subject == subject && &receipt.original.occurrence == occurrence
            })
            .cloned())
    }

    fn qualify(&mut self, _: &Input<E>) -> Result<E, Refusal> {
        Ok(self.approved.clone())
    }

    fn insert(&mut self, receipt: Receipt<E, S, F>) -> Result<Persisted<E, S, F>, Refusal> {
        if self.original.is_some() {
            return Err(Refusal::Conflict);
        }
        self.original = Some(receipt.clone());
        Ok(Persisted::Inserted(receipt))
    }
}

#[test]
#[trace("FR-1577-AC-1", "FR-1596-AC-1", "FR-1622-AC-1")]
fn original_admission_and_redelivery_use_the_protected_source_once() {
    let declaration = m25::Declaration {
        scope: launch_scope(false),
        home: home(),
        route: m25::Route::Start,
        preparation_bound: 20,
    };
    let event = input("dev-team/launcher", "E380", declaration.clone());
    let mut launcher = Ingress {
        approved: declaration.clone(),
        original: None,
    };
    let admitted = recorded(m25::declare(&mut launcher, &event).unwrap());
    assert_eq!(admitted.row, "M25-T01");
    assert_eq!(admitted.state.as_ref().unwrap().phase, m25::Phase::Declared);
    assert_eq!(admitted.state.as_ref().unwrap().native, None);
    assert_eq!(
        admitted.evidence,
        vec![
            declaration.scope.role.clone(),
            declaration.scope.profile.clone(),
            declaration.scope.program.clone()
        ]
    );
    assert!(admitted.effects.is_empty());
    assert!(admitted.emits.is_empty());
    assert_eq!(
        m25::declare(&mut launcher, &event),
        Ok(Delivery::Replayed(admitted.clone()))
    );
    let mut variant = event.clone();
    variant.body.home.relay = "/fixture/wrong-pin".into();
    assert_eq!(
        m25::declare(&mut launcher, &variant),
        Err(Refusal::Conflict)
    );
    let mut denied = Ingress {
        approved: declaration.clone(),
        original: None,
    };
    let rejection = recorded(m25::declare(&mut denied, &variant).unwrap());
    assert_eq!(rejection.row, "M25-T02");
    assert_eq!(rejection.state, None);
    assert_eq!(rejection.refusal, Some(Refusal::Scope));
    assert_eq!(rejection.emits, vec!["E381"]);
    assert!(rejection.effects.is_empty());

    let mut launch = Store::new(
        admitted.state.unwrap(),
        m25::Evidence {
            scope: Some(declaration.scope),
            observed_home: Some(declaration.home.clone()),
            ..Default::default()
        },
    );
    let prepared = input(
        "dev-team/launcher",
        "home",
        m25::Event::HomePrepared(declaration.home),
    );
    let prepared = recorded(m25::handle(&mut launch, &prepared).unwrap());
    assert_eq!(prepared.row, "m25_t03_declared_1_1");
    assert_eq!(prepared.state.phase, m25::Phase::Prepared);
    assert!(prepared.state.native.is_none());
    assert!(prepared.effects.is_empty());
    assert!(prepared.emits.is_empty());

    let original = worktree();
    let event = input("ix-board/worktree-manager", "E400", original.clone());
    let mut board = Ingress {
        approved: original,
        original: None,
    };
    let requested = recorded(m35::request_worktree(&mut board, &event).unwrap());
    assert_eq!(requested.row, "M35-T01");
    assert_eq!(requested.state.phase, m35::Phase::Requested);
    assert!(requested.effects.is_empty());
    assert!(requested.emits.is_empty());
    assert_eq!(
        m35::request_worktree(&mut board, &event),
        Ok(Delivery::Replayed(requested))
    );

    let source = assessment().case.state;
    let declared = m67::Schedule {
        period: source.period,
        kind: source.kind,
        assessment: source.assessment,
        assessed: source.assessed,
    };
    let event = input("ix-board/M57", "E244", declared.clone());
    let mut scheduler = Ingress {
        approved: declared,
        original: None,
    };
    let due = recorded(m67::due(&mut scheduler, &event).unwrap());
    assert_eq!(due.row, "M67-T01");
    assert_eq!(due.state.phase, m67::Phase::Due);
    assert!(due.effects.is_empty());
    assert!(due.emits.is_empty());
    assert_eq!(
        m67::due(&mut scheduler, &event),
        Ok(Delivery::Replayed(due))
    );
}

#[test]
#[trace("FR-019-AC-2")]
fn absent_or_contradictory_governing_cut_prevents_selection_and_effects() {
    struct GoverningCase {
        current: Result<Turn, Refusal>,
        selected_reads: usize,
    }
    impl TurnOwner for GoverningCase {
        fn current(&mut self) -> Result<Turn, Refusal> {
            self.current.clone()
        }
        fn selected(&mut self) -> Result<Option<Selection>, Refusal> {
            self.selected_reads += 1;
            Ok(None)
        }
        fn stop(&mut self, _: &Record) -> Result<Option<Stop>, Refusal> {
            Ok(None)
        }
    }
    let expected = Turn {
        role: Role::CodeLead,
        profile: record("ix-runtime/profile", "lead"),
        case: record("ix-board/M06", "exact-case"),
        assignment: record("ix-board/M12", "assignment"),
        generation: record("ix-runtime/M26", "native"),
    };
    let alternate = Turn {
        case: record("ix-board/M06", "foreign-case"),
        ..expected.clone()
    };
    let operations = guidance::VerifiedOperations::default();
    for current in [Err(Refusal::Unknown), Ok(alternate)] {
        let mut port = GoverningCase {
            current,
            selected_reads: 0,
        };
        let original = port.current.clone();
        assert_eq!(
            guidance::selected_move(&mut port, &expected, &operations),
            Err(Refusal::Unknown)
        );
        assert_eq!(port.selected_reads, 0);
        assert_eq!(port.current, original);
    }
}
