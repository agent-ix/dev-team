use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use factory_roles::assessment as m67;
use factory_roles::guidance::{self, Role, Selection, Stop, StopDisposition, Turn, TurnOwner};
use factory_roles::launch as m25;
use factory_roles::worktree as m35;
use factory_roles::worktree_owner::{self, BoardCliCaseBindingReadbackV2, CaseBindingReadbackV2};
use factory_roles::{
    Admission, Case, Decision, Delivery, Input, Occurrence, Owner, Persisted, Receipt, Record,
    Refusal, renderer,
};
use ix_factory_contracts::{
    event::{AssignmentCaseBindingReadbackV2, AssignmentEpoch, BuildCaseBindingV2},
    identity::{QualifiedRef, SubjectRevision},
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
#[trace("FR-1577-AC-2", "FR-1577-AC-6", "FR-020-AC-5")]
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
#[trace("FR-1577-AC-2", "FR-020-AC-5")]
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
    assert!(!decision.emits.iter().any(|event| event == "E084"));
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

fn build_case_binding_v2(binding: &m35::Binding, operation: &Record) -> BuildCaseBindingV2 {
    let assignment = QualifiedRef {
        kind: "assignment".into(),
        issuer: "Board".into(),
        issued_id: "assignment-1".into(),
    };
    BuildCaseBindingV2 {
        assignment: assignment.clone(),
        assignment_revision: "assignment-revision-1".into(),
        case: QualifiedRef {
            kind: "case".into(),
            issuer: binding.case.issuer.clone(),
            issued_id: binding.case.id.clone(),
        },
        case_revision: binding.case.revision.clone(),
        role_definition: QualifiedRef {
            kind: "RoleDefinition".into(),
            issuer: "ix-board/role".into(),
            issued_id: "role-1".into(),
        },
        role_definition_revision: "role-revision-1".into(),
        task_kind_definition: QualifiedRef {
            kind: "TaskKindDefinition".into(),
            issuer: "ix-board/task-kind".into(),
            issued_id: "task-kind-1".into(),
        },
        task_kind_definition_revision: "task-kind-revision-1".into(),
        assignment_epoch: AssignmentEpoch {
            assignment,
            epoch: 1,
        },
        requester: QualifiedRef {
            kind: "Principal".into(),
            issuer: "ix-build".into(),
            issued_id: "builder-1".into(),
        },
        operation: QualifiedRef {
            kind: "Operation".into(),
            issuer: operation.issuer.clone(),
            issued_id: operation.id.clone(),
        },
        program_revision: None,
        ticket: Some(QualifiedRef {
            kind: "ticket".into(),
            issuer: "linear".into(),
            issued_id: binding.ticket.clone(),
        }),
        worktree: Some(QualifiedRef {
            kind: "worktree".into(),
            issuer: "ix-board/worktree".into(),
            issued_id: "worktree-1".into(),
        }),
    }
}

fn set_original_build_evidence(store: &mut WorktreeStore, build: &m35::Build) {
    let binding = build.case_binding.as_ref().unwrap();
    store.evidence.original_build = Some(build.clone());
    store.evidence.authorized_case_binding = Some(binding.clone());
    store.evidence.reserved_ticket = binding.ticket.clone();
    store.evidence.reserved_worktree = binding.worktree.clone();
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
    let owners = BTreeMap::from([(
        record("git", "possibly-created-branch"),
        "ix-build/M59".into(),
    )]);
    for (disposition, phase, row) in [
        (
            m35::CreationDisposition::Possible(owners),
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
    assert!(!decision.emits.iter().any(|event| event == "E275"));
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
        binding: record(
            "ix://agent-ix/ix-board/M06-code-lead-through-board",
            "protected-command",
        ),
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
        .receipt = "ix://agent-ix/ix-runtime/E041".into();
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
    let coder = Turn {
        role: Role::Coder,
        ..turn.clone()
    };
    owner.turn = coder.clone();
    owner.selection.as_mut().unwrap().turn = coder.clone();
    assert_eq!(
        guidance::selected_move(&mut owner, &coder, &operations),
        Err(Refusal::NoMove)
    );
    owner.selection.as_mut().unwrap().row = "m35_t06_created_1_1".into();
    assert_eq!(
        guidance::selected_move(&mut owner, &coder, &operations),
        Err(Refusal::NoMove)
    );
    owner.turn = turn.clone();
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
    let actual: BTreeSet<_> = qualified_guide_rows(&first)
        .into_iter()
        .map(|row| {
            format!(
                "{}\t{}\t{}\t{}",
                row.role, row.operation, row.receipt, row.mode
            )
        })
        .collect();
    let independently_expected: BTreeSet<_> = include_str!("qualified-guides.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    assert_eq!(actual, independently_expected);
}

struct QualifiedGuideRow<'a> {
    role: &'static str,
    operation: &'a str,
    source: &'a str,
    receipt: &'a str,
    mode: &'static str,
}

fn qualified_guide_rows(
    guides: &BTreeMap<std::path::PathBuf, String>,
) -> Vec<QualifiedGuideRow<'_>> {
    let mut rows = Vec::new();
    for role in Role::ALL {
        for line in guides[Path::new(role.installed())].lines() {
            let fields: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
            let [_, reference, _, receipt, mode] = fields.as_slice() else {
                continue;
            };
            let mode = match *mode {
                "Observe only" => "observation",
                "Use only the current authorized owner command" => "command",
                _ => continue,
            };
            let (operation, url) = reference
                .strip_prefix('[')
                .unwrap()
                .split_once("](")
                .unwrap();
            rows.push(QualifiedGuideRow {
                role: role.name(),
                operation,
                source: url.strip_suffix(')').unwrap(),
                receipt,
                mode,
            });
        }
    }
    rows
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
#[trace(
    "FR-021-AC-1",
    "FR-021-AC-3",
    "FR-1577-AC-2",
    "FR-1596-AC-3",
    "FR-1622-AC-2"
)]
fn independent_owner_adapter_agrees_with_selected_generated_cases() {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    use factory_machine::model::{Machine, Policy};
    use factory_machine::quire::{Artifact, Corpus};
    use serde_json::json;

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
        ("M25", "role-lane-launch/machine_m25.md", LAUNCH_ROWS),
        ("M35", "worktree-candidate/machine_m35.md", WORKTREE_ROWS),
        ("M67", "assessment/machine_m67.md", ASSESSMENT_ROWS),
    ];
    for (machine, path, required) in scenarios {
        let artifact = Artifact {
            repository: "agent-ix/dev-team".into(),
            path: format!("spec/machines/{path}").into(),
            id: machine.into(),
            revision: None,
        };
        let model = Machine::load(&corpus, &artifact).unwrap_or_else(|findings| {
            panic!("{machine} factory-machine validation: {findings:#?}")
        });
        let manifest = factory_machine::cases::generate(&model, &Policy::default());
        for row in required {
            assert!(
                manifest
                    .cases
                    .iter()
                    .any(|case| case.expected.row.as_deref() == Some(row)),
                "{machine}: generated cases omit {row}"
            );
        }
        let extracted = extract_owner(
            &corpus,
            &snapshot_roots,
            &snapshot_roots[0].1.join(&artifact.path),
        );
        verify_extracted_matrix(machine, &manifest, &extracted, required);
    }
    let guides = renderer::render(&root, &owners).unwrap();
    let mut source_cache = BTreeMap::new();
    for binding in qualified_guide_rows(&guides) {
        let source = binding.source.strip_prefix("https://github.com/").unwrap();
        let (identity, artifact) = source.split_once("/blob/").unwrap();
        let (revision, path) = artifact.split_once('/').unwrap();
        let pinned = corpus
            .repositories
            .iter()
            .find(|repo| repo.identity == identity)
            .unwrap();
        assert_eq!(revision, pinned.revision);
        let directory = &snapshot_roots
            .iter()
            .find(|(member, _)| *member == identity)
            .unwrap()
            .1;
        let extracted = source_cache
            .entry(binding.source)
            .or_insert_with(|| extract_owner(&corpus, &snapshot_roots, &directory.join(path)));
        let operation = binding.operation.split_once(" / ").unwrap().1;
        let actual = extracted["semantic"]["record"]["operating_contract"]["transitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["operation"] == operation)
            .unwrap();
        assert!(
            actual["event"] == binding.receipt
                || actual["emitted_events"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|event| event == binding.receipt),
            "{} {} {}",
            binding.role,
            operation,
            binding.receipt
        );
    }
}

fn extract_owner(
    corpus: &factory_machine::quire::Corpus,
    snapshot_roots: &[(String, std::path::PathBuf)],
    path: &Path,
) -> serde_json::Value {
    let mut command = std::process::Command::new(&corpus.quire);
    command.args(["--diagnostics-format", "json", "extract", "--semantic"]);
    for module in &corpus.modules {
        command.arg("--module").arg(&module.root);
    }
    for (identity, directory) in snapshot_roots {
        command
            .arg("--repo")
            .arg(format!("{identity}={}", directory.display()));
    }
    let output = command.arg(path).output().unwrap();
    assert!(
        output.status.success(),
        "{}: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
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
fn e163_requires_the_original_queue_scoped_occurrence() {
    let mut store = worktree_store(m35::Phase::Editing);
    let build = m35::Build {
        request: record("ix-build/M36", "original-request"),
        owner: "queue-7".into(),
        operation: record("ix-build/M36", "original-operation"),
        worktree: worktree(),
        case_binding: Some(build_case_binding_v2(
            &worktree(),
            &record("ix-build/M36", "original-operation"),
        )),
        source: "original-source".into(),
        execution: None,
    };
    set_original_build_evidence(&mut store, &build);
    let original_state = store.case.state.clone();
    for (index, (issuer, occurrence, refusal)) in [
        (
            "ix-build:other-queue/queue-controller",
            "original-request/E163",
            Refusal::Authority,
        ),
        (
            "ix-build:queue-7/queue-controller",
            "rewritten-request/E163",
            Refusal::Scope,
        ),
        ("ix-build/M36", "original-request/E163", Refusal::Authority),
    ]
    .into_iter()
    .enumerate()
    {
        let mut event = input(issuer, occurrence, m35::Event::Queue(build.clone()));
        event.version = 2;
        assert_eq!(m35::handle(&mut store, &event), Err(refusal));
        assert_eq!(store.case.state, original_state);
        assert_eq!(store.receipts.len(), index + 1);
        assert!(matches!(
            &store.receipts.last().unwrap().result,
            Err(actual) if *actual == refusal
        ));
    }
    let mut event = input(
        "ix-build:queue-7/queue-controller",
        "original-request/E163",
        m35::Event::Queue(build),
    );
    event.version = 2;
    let queued = recorded(m35::handle(&mut store, &event).unwrap());
    assert_eq!(queued.row, "m35_t08_editing_1_1");
    assert_eq!(queued.state.phase, m35::Phase::Verifying);
    assert!(queued.effects.is_empty());
    assert!(queued.emits.is_empty());
}

#[test]
#[trace("FR-1596-AC-2")]
fn e163_v2_requires_and_binds_the_board_case_binding() {
    let build = m35::Build {
        request: record("ix-build/M36", "request-v2"),
        owner: "queue-7".into(),
        operation: record("ix-build/M36", "operation-v2"),
        worktree: worktree(),
        case_binding: Some(build_case_binding_v2(
            &worktree(),
            &record("ix-build/M36", "operation-v2"),
        )),
        source: "source-v2".into(),
        execution: None,
    };

    let original = build.clone();
    let original_binding = original.case_binding.clone().unwrap();
    let queue_with_binding = |build: m35::Build, authorized: Option<BuildCaseBindingV2>| {
        let mut store = worktree_store(m35::Phase::Editing);
        store.evidence.original_build = Some(build.clone());
        store.evidence.authorized_case_binding = authorized;
        store.evidence.reserved_ticket = original_binding.ticket.clone();
        store.evidence.reserved_worktree = original_binding.worktree.clone();
        let mut event = input(
            "ix-build:queue-7/queue-controller",
            "request-v2/E163",
            m35::Event::Queue(build),
        );
        event.version = 2;
        m35::handle(&mut store, &event)
    };
    let queue = |build: m35::Build| queue_with_binding(build, Some(original_binding.clone()));

    assert!(queue(build.clone()).is_ok());

    let mut missing = build.clone();
    missing.case_binding = None;
    assert_eq!(queue(missing), Err(Refusal::Unknown));

    let mut wrong_case = build.clone();
    wrong_case.case_binding.as_mut().unwrap().case.issued_id = "other-case".into();
    assert_eq!(queue(wrong_case), Err(Refusal::Scope));

    let mut wrong_operation = build.clone();
    wrong_operation
        .case_binding
        .as_mut()
        .unwrap()
        .operation
        .issued_id = "other-operation".into();
    assert_eq!(queue(wrong_operation), Err(Refusal::Scope));

    let mut missing_ticket = build.clone();
    missing_ticket.case_binding.as_mut().unwrap().ticket = None;
    assert_eq!(queue(missing_ticket), Err(Refusal::Scope));

    let mut missing_worktree = build.clone();
    missing_worktree.case_binding.as_mut().unwrap().worktree = None;
    assert_eq!(queue(missing_worktree), Err(Refusal::Scope));

    let mut mismatched_epoch = m35::Build {
        request: record("ix-build/M36", "request-v2"),
        owner: "queue-7".into(),
        operation: record("ix-build/M36", "operation-v2"),
        worktree: worktree(),
        case_binding: Some(build_case_binding_v2(
            &worktree(),
            &record("ix-build/M36", "operation-v2"),
        )),
        source: "source-v2".into(),
        execution: None,
    };
    mismatched_epoch
        .case_binding
        .as_mut()
        .unwrap()
        .assignment_epoch
        .assignment
        .issued_id = "other-assignment".into();
    assert_eq!(queue(mismatched_epoch), Err(Refusal::Scope));

    let mut stale_epoch = build.clone();
    stale_epoch
        .case_binding
        .as_mut()
        .unwrap()
        .assignment_epoch
        .epoch = 2;
    assert_eq!(queue(stale_epoch), Err(Refusal::Scope));

    let mut rewritten_requester = build.clone();
    rewritten_requester
        .case_binding
        .as_mut()
        .unwrap()
        .requester
        .issued_id = "other-builder".into();
    assert_eq!(queue(rewritten_requester), Err(Refusal::Scope));

    let mut rewritten_ticket_issuer = build.clone();
    rewritten_ticket_issuer
        .case_binding
        .as_mut()
        .unwrap()
        .ticket
        .as_mut()
        .unwrap()
        .issuer = "other-ticket-owner".into();
    assert_eq!(
        queue_with_binding(
            rewritten_ticket_issuer.clone(),
            rewritten_ticket_issuer.case_binding.clone(),
        ),
        Err(Refusal::Scope)
    );

    let mut rewritten_worktree = build.clone();
    rewritten_worktree
        .case_binding
        .as_mut()
        .unwrap()
        .worktree
        .as_mut()
        .unwrap()
        .issued_id = "other-worktree".into();
    assert_eq!(
        queue_with_binding(
            rewritten_worktree.clone(),
            rewritten_worktree.case_binding.clone(),
        ),
        Err(Refusal::Scope)
    );

    let mut missing_readback = worktree_store(m35::Phase::Editing);
    missing_readback.evidence.original_build = Some(build.clone());
    let mut event = input(
        "ix-build:queue-7/queue-controller",
        "request-v2/E163",
        m35::Event::Queue(build.clone()),
    );
    event.version = 2;
    assert_eq!(
        m35::handle(&mut missing_readback, &event),
        Err(Refusal::Unknown)
    );
}

struct RefusingM12Readback {
    called: bool,
}

impl CaseBindingReadbackV2 for RefusingM12Readback {
    fn case_binding_readback_v2(
        &mut self,
        _: &QualifiedRef,
        _: &SubjectRevision,
    ) -> Result<AssignmentCaseBindingReadbackV2, Refusal> {
        self.called = true;
        Err(Refusal::Unknown)
    }
}

#[test]
#[trace("FR-1596-AC-2")]
fn production_m35_entry_refuses_when_board_m12_readback_is_unavailable() {
    let build = m35::Build {
        request: record("ix-build/M36", "request-m12"),
        owner: "queue-7".into(),
        operation: record("ix-build/M36", "operation-m12"),
        worktree: worktree(),
        case_binding: Some(build_case_binding_v2(
            &worktree(),
            &record("ix-build/M36", "operation-m12"),
        )),
        source: "source-m12".into(),
        execution: None,
    };
    let mut store = worktree_store(m35::Phase::Editing);
    set_original_build_evidence(&mut store, &build);
    let mut event = input(
        "ix-build:queue-7/queue-controller",
        "request-m12/E163",
        m35::Event::Queue(build),
    );
    event.version = 2;
    let mut board = RefusingM12Readback { called: false };

    assert_eq!(
        worktree_owner::handle(&mut store, &mut board, &event),
        Err(Refusal::Unknown)
    );
    assert!(board.called);
    assert!(store.receipts.is_empty());
}

#[test]
#[trace("FR-1596-AC-2")]
fn production_m35_entry_refuses_when_board_cli_is_unavailable() {
    let build = m35::Build {
        request: record("ix-build/M36", "request-cli-m12"),
        owner: "queue-7".into(),
        operation: record("ix-build/M36", "operation-cli-m12"),
        worktree: worktree(),
        case_binding: Some(build_case_binding_v2(
            &worktree(),
            &record("ix-build/M36", "operation-cli-m12"),
        )),
        source: "source-cli-m12".into(),
        execution: None,
    };
    let mut store = worktree_store(m35::Phase::Editing);
    set_original_build_evidence(&mut store, &build);
    let mut event = input(
        "ix-build:queue-7/queue-controller",
        "request-cli-m12/E163",
        m35::Event::Queue(build),
    );
    event.version = 2;
    let mut board = BoardCliCaseBindingReadbackV2::with_executable(
        "dev-team",
        "/missing/ix-board-production-test-binary",
    );

    assert_eq!(
        worktree_owner::handle(&mut store, &mut board, &event),
        Err(Refusal::Unknown)
    );
    assert!(store.receipts.is_empty());
}

#[test]
#[trace("FR-1596-AC-2")]
fn e165_must_join_the_original_queued_or_admitted_request() {
    fn end(
        store: &mut WorktreeStore,
        receipt: m35::BuildResult,
    ) -> Result<Delivery<m35::State, m35::Effect>, Refusal> {
        set_original_build_evidence(store, &receipt.build);
        store.evidence.terminal_build = Some(receipt.clone());
        let id = receipt.receipt.id.clone();
        let issuer = receipt.receipt.issuer.clone();
        m35::handle(store, &input(&issuer, &id, m35::Event::BuildEnded(receipt)))
    }
    for admitted in [false, true] {
        let mut store = worktree_store(m35::Phase::Editing);
        let mut build = m35::Build {
            request: record("ix-build/M36", "original-request"),
            owner: "queue-7".into(),
            operation: record("ix-build/M36", "original-operation"),
            worktree: worktree(),
            case_binding: Some(build_case_binding_v2(
                &worktree(),
                &record("ix-build/M36", "original-operation"),
            )),
            source: "original-source".into(),
            execution: None,
        };
        set_original_build_evidence(&mut store, &build);
        let mut queued = input(
            "ix-build:queue-7/queue-controller",
            "original-request/E163",
            m35::Event::Queue(build.clone()),
        );
        queued.version = 2;
        let queued = recorded(m35::handle(&mut store, &queued).unwrap());
        assert_eq!(queued.row, "m35_t08_editing_1_1");
        if admitted {
            build.execution = Some((
                record("ix-build/scheduler", "placement"),
                record("ix-build/scheduler", "attempt"),
            ));
            set_original_build_evidence(&mut store, &build);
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
            receipt: record(
                "ix-build:queue-7/result-authority",
                "original-request/result/E165",
            ),
            outcome: if admitted {
                m35::BuildOutcome::Exited(0)
            } else {
                m35::BuildOutcome::DidNotRun(record("ix-build/result", "definitive-no-execution"))
            },
        };
        let saved = store.case.state.clone();
        for (issuer, occurrence, refusal) in [
            (
                "ix-build:other-queue/result-authority",
                "original-request/result/E165",
                Refusal::Authority,
            ),
            (
                "ix-build:queue-7/result-authority",
                "rewritten-result/E165",
                Refusal::Scope,
            ),
            (
                "ix-build/result",
                "original-request/result/E165",
                Refusal::Authority,
            ),
        ] {
            let mut foreign = result.clone();
            foreign.receipt = record(issuer, occurrence);
            assert_eq!(end(&mut store, foreign), Err(refusal));
            assert_eq!(store.case.state, saved);
        }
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
        for foreign in foreign_builds {
            store.receipts.clear();
            let expected_refusal = if foreign.request == build.request {
                Refusal::Scope
            } else {
                Refusal::Unknown
            };
            let queue = foreign.owner.clone();
            let request = foreign.request.id.clone();
            let foreign = m35::BuildResult {
                build: foreign,
                receipt: record(
                    &format!("ix-build:{queue}/result-authority"),
                    &format!("{request}/result/E165"),
                ),
                outcome: result.outcome.clone(),
            };
            assert_eq!(end(&mut store, foreign), Err(expected_refusal));
            assert_eq!(store.case.state, saved);
        }
        store.receipts.clear();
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
    let branch = record("git", "possible-branch");
    let excluded = record("git", "source-checkout");
    let m59 = "ix-build/M59/titan";
    let branch_owner = "ix-board/worktree/titan";
    let original = m35::CreationReadback {
        attempt: attempt.clone(),
        evidence: record("ix-board/worktree", "creation-timed-out"),
        expiry: 10,
        disposition: m35::CreationDisposition::Possible(BTreeMap::from([
            (checkout.clone(), m59.into()),
            (branch.clone(), branch_owner.into()),
        ])),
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
        resources: vec![checkout.clone(), branch.clone()],
        exclusions: vec![excluded.clone()],
    };
    let checkout_custody = record("named-preservation-owner", "checkout-accepted");
    let branch_custody = record("named-preservation-owner", "branch-accepted");
    let checkout_preserved = m35::ResourceDisposition::Preserved {
        resource: checkout.clone(),
        custody: checkout_custody.clone(),
    };
    let branch_preserved = m35::ResourceDisposition::Preserved {
        resource: branch.clone(),
        custody: branch_custody.clone(),
    };
    store.evidence.resources = Some(vec![checkout_preserved.clone(), branch_preserved.clone()]);
    store.evidence.cleanup_duty = Some(m35::CleanupDuty::Required(Box::new(duty.clone())));
    let confirm = |owner, id, item| input(owner, id, m35::Event::ConfirmCleanup(vec![item]));
    assert_eq!(
        m35::handle(
            &mut store,
            &confirm(m59, "without-duty", checkout_preserved.clone())
        ),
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
    let original_e207 = |owner, id, item| m35::CreationDispositionReceipt {
        receipt: record(owner, id),
        version: 1,
        scope: scope.clone(),
        dispositions: vec![item],
    };
    let branch_e207 = original_e207(branch_owner, "branch-E207", branch_preserved.clone());
    for (field, issuer, refusal) in [
        ("successor-creation", m59, Refusal::Scope),
        ("foreign-E084", m59, Refusal::Scope),
        ("foreign-deadline", m59, Refusal::Scope),
        (
            "foreign-E207",
            "ix-build/M59/another-host",
            Refusal::Authority,
        ),
        ("wrong-resource-owner", branch_owner, Refusal::Authority),
        ("partial-E207", m59, Refusal::Scope),
    ] {
        let mut receipt = original_e207(issuer, field, checkout_preserved.clone());
        match field {
            "successor-creation" => receipt.scope.duty.operation.id = field.into(),
            "foreign-E084" => receipt.scope.duty.obligation.id = field.into(),
            "foreign-deadline" => receipt.scope.duty.deadline.id = field.into(),
            _ => {}
        }
        store.evidence.creation_dispositions = vec![receipt];
        if field != "partial-E207" {
            store
                .evidence
                .creation_dispositions
                .push(branch_e207.clone());
        }
        let event = confirm(issuer, field, checkout_preserved.clone());
        assert_eq!(m35::handle(&mut store, &event), Err(refusal), "{field}");
        assert_eq!(store.case.state, admitted.state, "{field}");
    }
    let checkout_e207 = original_e207(m59, "checkout-E207", checkout_preserved.clone());
    store.evidence.creation_dispositions = vec![branch_e207.clone(), checkout_e207.clone()];
    assert_eq!(
        m35::handle(
            &mut store,
            &confirm(m59, "unread-E207", checkout_preserved.clone())
        ),
        Err(Refusal::Unknown)
    );
    let event = confirm(m59, "checkout-E207", checkout_preserved);
    let preserved = recorded(m35::handle(&mut store, &event).unwrap());
    assert_eq!(preserved.row, "m35_t26_releasing_1_1");
    assert_eq!(preserved.state.phase, m35::Phase::Preserved);
    assert_eq!(preserved.state.creation_cleanup, Some(scope.clone()));
    assert!(preserved.effects.is_empty());
    assert!(preserved.emits.is_empty());
    assert_eq!(
        preserved.evidence,
        vec![
            attempt.clone(),
            duty.obligation.clone(),
            duty.deadline.clone(),
            branch_e207.receipt,
            checkout_e207.receipt,
            checkout_custody,
            branch_custody,
        ]
    );
    assert_eq!(
        m35::handle(&mut store, &event),
        Ok(Delivery::Replayed(preserved))
    );

    store.case.state = admitted.state;
    let removal = record(m59, "checkout-removal");
    let branch_removal = record(branch_owner, "branch-removal");
    let checkout_removed = m35::ResourceDisposition::Removed {
        resource: checkout.clone(),
        receipt: removal.clone(),
    };
    let branch_removed = m35::ResourceDisposition::Removed {
        resource: branch,
        receipt: branch_removal.clone(),
    };
    store.evidence.resources = Some(vec![checkout_removed.clone(), branch_removed.clone()]);
    let checkout_e207 = original_e207(m59, "checkout-removed-E207", checkout_removed.clone());
    let branch_e207 = original_e207(branch_owner, "branch-removed-E207", branch_removed);
    store.evidence.creation_dispositions = vec![branch_e207.clone(), checkout_e207.clone()];
    store.evidence.safe_removal = Some(m35::SafeRemoval {
        binding: worktree(),
        checkout,
        no_live_holder: record(m59, "no-live-holder"),
        clean_and_pushed: record(m59, "clean-and-pushed"),
        path_policy: record(m59, "safe-path"),
    });
    let released = recorded(
        m35::handle(
            &mut store,
            &confirm(m59, "checkout-removed-E207", checkout_removed),
        )
        .unwrap(),
    );
    assert_eq!(released.row, "m35_t25_releasing_1_1");
    assert_eq!(released.state.phase, m35::Phase::Released);
    assert!(released.effects.is_empty());
    assert!(released.emits.is_empty());
    assert_eq!(
        released.evidence,
        vec![
            attempt,
            duty.obligation,
            duty.deadline,
            branch_e207.receipt,
            checkout_e207.receipt,
            removal,
            branch_removal
        ]
    );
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
    let exact = review_grant(&store.case.state, reviewer.clone());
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
fn improvement_request_requires_an_immutable_baseline_revision() {
    let mut store = assessment();
    store.case.state.phase = m67::Phase::Reviewed;
    let action = m67::Action {
        finding: "finding".into(),
        disposition: m67::ActionDisposition::NoAction("tracked separately".into()),
    };
    let actions = vec![action];
    let proposal = m67::Improvement {
        original: record("ix-board/M66", "original-improvement-request"),
        hypothesis: "reduce the measured delay".into(),
        scope: store.case.state.assessment.clone(),
        baseline: Record {
            issuer: "ix-board/M64".into(),
            id: "baseline-sample".into(),
            revision: String::new(),
        },
    };
    store.evidence.actions = Some(actions.clone());
    store.evidence.improvement = Some(proposal.clone());

    let event = input(
        "ix-board/assessment-owner",
        "unversioned-baseline",
        m67::Event::ActionsWithImprovement { actions, proposal },
    );
    assert_eq!(m67::handle(&mut store, &event), Err(Refusal::Unknown));
    assert_eq!(store.case.state.phase, m67::Phase::Reviewed);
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

const LAUNCH_ROWS: &[&str] = &[
    "m25_t03_declared_1_1",
    "m25_t06_validating_1_1",
    "m25_t06_validating_2_1",
    "m25_t33_validating_1_1",
    "m25_t33_validating_2_1",
    "m25_t13_bound_1_1",
    "m25_t25_validating_1_1",
];
const WORKTREE_ROWS: &[&str] = &[
    "m35_t05_reserved_2_1",
    "m35_t35_reserved_2_1",
    "m35_t10editing_verifying_1_1",
    "m35_t21_mergeobserved_1_1",
    "m35_t41_created_1_1",
];
const ASSESSMENT_ROWS: &[&str] = &[
    "m67_t06_collecting_1_1",
    "m67_t09_drafted_1_1",
    "m67_t10_drafted_1_1",
    "m67_t17_due_1_1",
];

struct PinnedRow<'a> {
    id: &'a str,
    from: &'a str,
    to: &'a str,
    emitted: Vec<&'a str>,
}

fn verify_extracted_matrix(
    machine: &str,
    manifest: &factory_machine::cases::Manifest,
    artifact: &serde_json::Value,
    required: &[&str],
) {
    let authored = artifact["semantic"]["record"]["operating_contract"]["transitions"]
        .as_array()
        .unwrap();
    let quire_rows = artifact["semantic"]["model"]["transitions"]
        .as_array()
        .unwrap();
    let mut exercised = BTreeSet::new();
    for operation in authored {
        let id = operation["id"].as_str().unwrap();
        if !required.contains(&id) {
            continue;
        }
        let graph = quire_rows
            .iter()
            .find(|graph| graph["trigger"] == operation["operation"])
            .unwrap();
        let pinned = PinnedRow {
            id,
            from: graph["from"].as_str().unwrap(),
            to: graph["to"].as_str().unwrap(),
            emitted: operation["emitted_events"]
                .as_array()
                .unwrap()
                .iter()
                .map(|event| event.as_str().unwrap().rsplit('/').next().unwrap())
                .collect(),
        };
        let generated = manifest
            .cases
            .iter()
            .find(|case| case.expected.row.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{machine}: no generated expected outcome for {id}"));
        let owner_effects: BTreeSet<_> = operation["permitted_effects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|effect| effect.as_str().unwrap().to_owned())
            .collect();
        let owner_emits: Vec<_> = operation["emitted_events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|event| event.as_str().unwrap().to_owned())
            .collect();
        assert_eq!(generated.expected.state, pinned.to, "{machine} {id}: state");
        assert_eq!(
            generated.expected.effects, owner_effects,
            "{machine} {id}: effects"
        );
        assert_eq!(
            generated.expected.emitted_events, owner_emits,
            "{machine} {id}: emitted events"
        );
        assert!(
            generated.expected.obligations.is_empty(),
            "{machine} {id}: default policy unexpectedly produced obligations"
        );
        match machine {
            "M25" => replay_launch_case(&pinned),
            "M35" => replay_worktree_case(&pinned),
            "M67" => replay_assessment_case(&pinned),
            _ => panic!("unexpected case source {machine}"),
        }
        assert!(exercised.insert(id), "duplicate pinned row {id}");
    }
    assert_eq!(exercised, required.iter().copied().collect());
    eprintln!(
        "{machine}: {} of {} table rows have independently typed fixtures in this matrix",
        exercised.len(),
        authored.len()
    );
}

struct ExactOutcome<F> {
    effects: Vec<F>,
    evidence: Vec<Record>,
    refusal: Option<Refusal>,
    unrelated_effect: F,
}

type FixtureDriver<E, S, F, Q> =
    fn(&mut Store<E, S, F, Q>, &Input<E>) -> Result<Delivery<S, F>, Refusal>;

fn replay_extracted_case<E, S, F, Q, P>(
    pinned: &PinnedRow<'_>,
    mut store: Store<E, S, F, Q>,
    event: Input<E>,
    drive: FixtureDriver<E, S, F, Q>,
    phase: fn(&S) -> P,
    expected: ExactOutcome<F>,
) where
    E: Clone + Eq + std::fmt::Debug,
    S: Clone + Eq + std::fmt::Debug,
    F: Clone + Eq + std::fmt::Debug,
    P: std::fmt::Debug,
{
    let previous = store.case.state.clone();
    assert_eq!(
        format!("{:?}", phase(&previous)),
        pinned.from,
        "{}",
        pinned.id
    );
    store.unavailable = true;
    assert_eq!(drive(&mut store, &event), Err(Refusal::Unknown));
    assert_eq!(store.case.state, previous);
    assert!(store.receipts.is_empty());
    store.unavailable = false;
    let mut stale = event.clone();
    stale.revision = "stale".into();
    assert_eq!(drive(&mut store, &stale), Err(Refusal::Stale));
    assert_eq!(store.case.state, previous);
    assert!(store.receipts.is_empty());
    let decision = recorded(drive(&mut store, &event).unwrap());
    let matches = |actual: &Decision<S, F>, phase: &str, effects: &[F]| {
        actual.row == pinned.id
            && phase == pinned.to
            && actual.emits == pinned.emitted
            && actual.effects == effects
            && actual.evidence == expected.evidence
            && actual.refusal == expected.refusal
    };
    assert!(
        matches(
            &decision,
            &format!("{:?}", phase(&decision.state)),
            &expected.effects
        ),
        "{}: {decision:?}",
        pinned.id
    );
    assert!(!matches(&decision, "wrong-target", &expected.effects));
    let mut wrong_effect = decision.clone();
    wrong_effect.effects.push(expected.unrelated_effect);
    assert!(!matches(&wrong_effect, pinned.to, &expected.effects));
    let mut wrong_event = decision.clone();
    wrong_event.emits.push("unallocated-test-event".into());
    assert!(!matches(&wrong_event, pinned.to, &expected.effects));
    assert_eq!(
        drive(&mut store, &event),
        Ok(Delivery::Replayed(decision.clone()))
    );
    assert_eq!(drive(&mut store, &stale), Err(Refusal::Conflict));
    assert_eq!(store.case.state, decision.state);
    assert_eq!(store.receipts.len(), 1);
}

fn replay_launch_case(pinned: &PinnedRow<'_>) {
    use m25::{Effect, Event, Phase, Placement};
    let idle = pinned.id.starts_with("m25_t33_");
    let placement = if pinned.id.ends_with("_2_1") {
        Placement::Hosted
    } else {
        Placement::Local
    };
    let (mut store, claim) = launch(idle, placement);
    let (event, effects, evidence) = match pinned.id {
        "m25_t03_declared_1_1" => {
            store.case.state.phase = Phase::Declared;
            (
                input("dev-team/launcher", "prepared", Event::HomePrepared(home())),
                vec![],
                vec![],
            )
        }
        "m25_t13_bound_1_1" => {
            store.case.state.phase = Phase::Bound;
            store.case.state.native = Some(native());
            store.evidence.binding = Some(native());
            let receipt = record("ix-relay/M16", "E113");
            store.evidence.registration = Some(receipt.clone());
            let clock = verification_fixture(&mut store, &receipt);
            store.case.state.verification = Some(m25::Verification::Armed(clock.clone()));
            (
                input(
                    "ix-relay/M16",
                    "E113",
                    Event::Registered {
                        native: native(),
                        home: home(),
                        receipt: receipt.clone(),
                    },
                ),
                vec![],
                vec![receipt, clock.deadline.record, clock.attempt],
            )
        }
        "m25_t25_validating_1_1" => {
            let deadline = m25::Deadline {
                record: record("dev-team/launcher", "launch-expiry"),
                launch: "scope".into(),
                phase: Phase::Validating,
                expires: 30,
            };
            store.evidence.deadline = Some(deadline.clone());
            store.evidence.now = Some(30);
            let residue = BTreeSet::from([m25::Residue {
                resource: record("ix-runtime/M27", "original-seat"),
                owner: "ix-runtime/M27".into(),
            }]);
            store.evidence.residue = Some(residue.clone());
            (
                input(
                    "dev-team/launcher",
                    "E381",
                    Event::Deadline(deadline.clone()),
                ),
                vec![Effect::SubmitBoardResidue {
                    original: deadline.record.clone(),
                    residue,
                }],
                vec![deadline.record],
            )
        }
        _ => (
            input(
                "ix-runtime/M26",
                "dispatch",
                Event::Dispatch(Box::new(claim.clone())),
            ),
            vec![Effect::Start(claim.clone())],
            vec![claim.record, claim.grant, claim.preparation],
        ),
    };
    replay_extracted_case(
        pinned,
        store,
        event,
        m25::handle,
        |state| state.phase,
        ExactOutcome {
            effects,
            evidence,
            refusal: None,
            unrelated_effect: Effect::RequestAssignedSeat(launch_scope(false)),
        },
    );
}

fn replay_worktree_case(pinned: &PinnedRow<'_>) {
    use m35::{Effect, Event, Phase};
    let phase = match pinned.id {
        "m35_t21_mergeobserved_1_1" => Phase::MergeObserved,
        "m35_t41_created_1_1" => Phase::Created,
        "m35_t10editing_verifying_1_1" => Phase::Verifying,
        _ => Phase::Reserved,
    };
    let mut store = worktree_store(phase);
    let (event, effects, evidence) = match phase {
        Phase::MergeObserved => {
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
            (
                input(
                    "ix-board/delivery",
                    "protected",
                    Event::ProtectedMerge(disposition.clone()),
                ),
                vec![],
                vec![
                    disposition.merged.receipt,
                    disposition.commit,
                    disposition.reported,
                    disposition.intent,
                ],
            )
        }
        Phase::Created => {
            let original = record("ix-board/worktree", "binding-request");
            store.evidence.binding_request = Some(original.clone());
            store.evidence.verified_editor = Some(store.case.state.binding.editor.clone());
            (
                input(
                    "ix-board/worktree",
                    "binding",
                    Event::CommitBinding(original.clone()),
                ),
                vec![Effect::CommitBinding(original.clone())],
                vec![original],
            )
        }
        Phase::Verifying => {
            let build = m35::Build {
                request: record("ix-build/M36", "original-request"),
                owner: "queue-7".into(),
                operation: record("ix-build/M36", "original-operation"),
                worktree: worktree(),
                case_binding: Some(build_case_binding_v2(
                    &worktree(),
                    &record("ix-build/M36", "original-operation"),
                )),
                source: "original-source".into(),
                execution: None,
            };
            let terminal = m35::BuildResult {
                build: build.clone(),
                receipt: record(
                    "ix-build:queue-7/result-authority",
                    "original-request/result/E165",
                ),
                outcome: m35::BuildOutcome::DidNotRun(record(
                    "ix-build/result",
                    "proved-no-execution",
                )),
            };
            store
                .case
                .state
                .builds
                .insert(build.request.clone(), build.clone());
            store.case.state.resume_after_build = Some(Phase::Editing);
            set_original_build_evidence(&mut store, &build);
            store.evidence.terminal_build = Some(terminal.clone());
            (
                input(
                    "ix-build:queue-7/result-authority",
                    "original-request/result/E165",
                    Event::BuildEnded(terminal.clone()),
                ),
                vec![],
                vec![build.request, terminal.receipt],
            )
        }
        _ => {
            let attempt = record("ix-board/worktree", "original-creation");
            let absent = pinned.id == "m35_t05_reserved_2_1";
            let readback = m35::CreationReadback {
                attempt: attempt.clone(),
                evidence: record("ix-board/worktree", "creation-expiry"),
                expiry: 10,
                disposition: if absent {
                    m35::CreationDisposition::Absent
                } else {
                    m35::CreationDisposition::Possible(BTreeMap::from([(
                        record("git", "uncertain"),
                        "ix-build/M59".into(),
                    )]))
                },
            };
            store.case.state.creation = Some(attempt);
            store.evidence.creation = Some(readback.clone());
            store.evidence.now = Some(10);
            let effects = if absent {
                vec![]
            } else {
                vec![Effect::ReportCreationResidue(readback.clone())]
            };
            (
                input(
                    "ix-board/worktree",
                    "expiry",
                    Event::CreationExpired(readback.clone()),
                ),
                effects,
                vec![readback.evidence],
            )
        }
    };
    replay_extracted_case(
        pinned,
        store,
        event,
        m35::handle,
        |state| state.phase,
        ExactOutcome {
            effects,
            evidence,
            refusal: None,
            unrelated_effect: Effect::CommitBinding(record(
                "ix-board/worktree",
                "unrelated-binding",
            )),
        },
    );
}

fn replay_assessment_case(pinned: &PinnedRow<'_>) {
    use m67::{Event, Phase, Review};
    let mut store = assessment();
    let (event, evidence, refusal) = match pinned.id {
        "m67_t17_due_1_1" => {
            store.case.state.phase = Phase::Due;
            let period = store.case.state.period.clone();
            store.evidence.schedule_due = Some(period.clone());
            (
                input("ix-board/M57", "overdue", Event::Overdue(period.clone())),
                vec![period.deadline],
                None,
            )
        }
        "m67_t06_collecting_1_1" => {
            store.case.state.phase = Phase::Collecting;
            let cut = store.case.state.cut.take().unwrap();
            (
                input("assessor", "coverage-unavailable", Event::Seal(cut.clone())),
                vec![cut.identity],
                Some(Refusal::Unknown),
            )
        }
        _ => {
            let draft = store.case.state.draft.as_ref().unwrap().clone();
            let outcome = if pinned.id == "m67_t09_drafted_1_1" {
                Review::Accepted {
                    draft: draft.record.clone(),
                }
            } else {
                Review::ChangesRequested {
                    draft: draft.record.clone(),
                }
            };
            let reviewer = principal("reviewer");
            let receipt = record("reviewer", "review");
            let grant = review_grant(&store.case.state, reviewer.clone());
            store.evidence.review = Some(m67::ReviewReadback {
                outcome: outcome.clone(),
                outer_draft: draft.record,
                cut: draft.cut.clone(),
                receipt: receipt.clone(),
                reviewer: Some(reviewer),
                exemption: None,
            });
            store.evidence.review_grant = Some(grant.clone());
            (
                input("reviewer", "review", Event::Review(outcome)),
                vec![receipt, draft.cut, grant.reviewer.grant, grant.role_binding],
                None,
            )
        }
    };
    replay_extracted_case(
        pinned,
        store,
        event,
        m67::handle,
        |state| state.phase,
        ExactOutcome {
            effects: vec![],
            evidence,
            refusal,
            unrelated_effect: m67::Effect::OfferToDutyOwner(record(
                "ix-board/M68",
                "unrelated-artifact",
            )),
        },
    );
}

/// The authenticated-evidence fixture for one M25 table row. The evidence is
/// typed by hand: it drives the production reducer and supplies no proof that
/// any peer owner published it.
fn m25_row_case(row: &str) -> (LaunchStore, Input<m25::Event>) {
    use m25::{Event, Phase, Placement, RegistrationChange, Route, Verification};

    let idle = ["m25_t32_", "m25_t33_", "m25_t34_", "m25_t35_"]
        .iter()
        .any(|prefix| row.starts_with(prefix));
    let placement = if row.ends_with("_2_1") {
        Placement::Hosted
    } else {
        Placement::Local
    };
    let (mut store, claim) = launch(idle, placement);
    let phase = match row.split('_').nth(1).unwrap() {
        "t03" | "t04" => Phase::Declared,
        "t05" | "t28" | "t32" => Phase::Prepared,
        "t06" | "t07" | "t08" | "t27" | "t29" | "t33" => Phase::Validating,
        "t09" | "t10" => Phase::Starting,
        "t11" | "t12" | "t30" | "t34" => Phase::Detected,
        "t13" | "t14" => Phase::Bound,
        "t15" | "t16" | "t31" | "t35" => Phase::Verified,
        "t19" => Phase::Failed,
        "t20" | "t21" => Phase::Cleaning,
        "t17" | "t18" | "t22" | "t23" | "t25" => match row.split('_').nth(2).unwrap() {
            "declared" => Phase::Declared,
            "prepared" => Phase::Prepared,
            "validating" => Phase::Validating,
            "starting" => Phase::Starting,
            "detected" => Phase::Detected,
            "bound" => Phase::Bound,
            "verified" => Phase::Verified,
            other => panic!("unknown phase {other} in {row}"),
        },
        other => panic!("M25 table row {row} ({other}) has no fixture"),
    };
    store.case.state.phase = phase;

    // Every phase after dispatch holds the original native binding and claim.
    let bound = !matches!(
        phase,
        Phase::Declared | Phase::Prepared | Phase::Validating | Phase::Failed
    ) || matches!(row, "m25_t19_failed_1_1" | "m25_t22_validating_2_1");
    if bound {
        store.case.state.native = Some(native());
        store.case.state.claim = Some(claim.record.clone());
        store.evidence.binding = Some(native());
        store.evidence.spent_claim = Some(claim.record.clone());
    }

    let none = BTreeSet::new();
    let launcher = "dev-team/launcher";
    let runtime = "ix-runtime/M26";
    let relay = "ix-relay/M16";
    let active = record("ix-runtime/M27", "active");
    let failure = record(launcher, "failure");
    let receipt = record(relay, "registration");
    let (issuer, event) = match row.split('_').nth(1).unwrap() {
        "t03" => (launcher, Event::HomePrepared(home())),
        "t04" | "t08" | "t12" | "t14" => {
            store.evidence.original_failure = Some(failure.clone());
            store.evidence.residue = Some(none);
            (launcher, Event::Failure(failure))
        }
        "t05" => (launcher, Event::AssignedAdmission),
        "t32" => (runtime, Event::IdleAdmission),
        "t06" | "t33" => (runtime, Event::Dispatch(Box::new(claim))),
        "t07" | "t16" => {
            store.evidence.original_failure = Some(failure.clone());
            store.evidence.residue = Some(none);
            ("ix-runtime/M27", Event::GrantRefused(failure))
        }
        "t09" => {
            store.evidence.startup = Some(native());
            ("ix-relay/session-start", Event::SessionStart(native()))
        }
        "t10" | "t25" => {
            let deadline = m25::Deadline {
                record: record(launcher, "deadline"),
                launch: "scope".into(),
                phase,
                expires: 30,
            };
            store.evidence.deadline = Some(deadline.clone());
            store.evidence.now = Some(30);
            store.evidence.residue = Some(none);
            (launcher, Event::Deadline(deadline))
        }
        "t11" | "t30" | "t34" => {
            if row.starts_with("m25_t30_") {
                store.case.state.route = Route::Attach;
            }
            verification_fixture(&mut store, &receipt);
            (runtime, Event::Bound(native()))
        }
        "t13" => {
            store.evidence.registration = Some(receipt.clone());
            let clock = verification_fixture(&mut store, &receipt);
            store.case.state.verification = Some(Verification::Armed(clock));
            (
                relay,
                Event::Registered {
                    native: native(),
                    home: home(),
                    receipt,
                },
            )
        }
        "t15" | "t35" => {
            if idle {
                let clock = verification_fixture(&mut store, &receipt);
                store.case.state.verification =
                    Some(Verification::Cancelled { clock, by: receipt });
            }
            store.evidence.active_grant = Some(active.clone());
            (
                runtime,
                Event::Activated {
                    native: native(),
                    grant: active,
                },
            )
        }
        "t31" => {
            store.case.state.route = Route::Attach;
            store.evidence.active_grant = Some(active.clone());
            (
                runtime,
                Event::ExistingActivation {
                    native: native(),
                    grant: active,
                },
            )
        }
        "t17" => {
            let successor = m25::Native {
                generation: "successor".into(),
                ..native()
            };
            store.evidence.binding = Some(successor);
            store.evidence.registration = Some(receipt.clone());
            store.evidence.residue = Some(none);
            let change = if row.ends_with("_2_1") {
                RegistrationChange::Claimed
            } else {
                RegistrationChange::Replaced
            };
            (relay, Event::RegistrationChanged { receipt, change })
        }
        "t18" => {
            let relinked = m25::Native {
                pane: "relinked".into(),
                ..native()
            };
            store.evidence.binding = Some(relinked.clone());
            store.evidence.registration = Some(receipt.clone());
            (
                relay,
                Event::Relinked {
                    native: relinked,
                    receipt,
                },
            )
        }
        "t19" => {
            store.evidence.cleanup_authority = Some(record(launcher, "cleanup"));
            (launcher, Event::CleanupRequested)
        }
        "t20" => {
            store.evidence.dispositions = Some(none.clone());
            (launcher, Event::CleanupConfirmed(none))
        }
        "t21" => {
            let unresolved = record(launcher, "unresolved");
            store.evidence.cleanup_authority = Some(unresolved.clone());
            (launcher, Event::CleanupUnresolved(unresolved))
        }
        "t22" | "t23" => {
            let request = record(launcher, "cancel");
            store.evidence.cancellation = Some(request.clone());
            store.evidence.residue = Some(none);
            (launcher, Event::Cancel(request))
        }
        "t27" if row.ends_with("_2_1") => (
            runtime,
            Event::NativePrepared(record("ix-runtime/M26", "prepared")),
        ),
        "t27" => (
            runtime,
            Event::SeatReserved(record("ix-runtime/M27", "seat")),
        ),
        "t28" => {
            store.case.state.route = Route::Attach;
            store.evidence.binding = Some(native());
            store.evidence.active_grant = Some(active);
            (launcher, Event::AttachAdmission(native()))
        }
        "t29" => {
            store.case.state.route = Route::Attach;
            store.case.state.native = Some(native());
            store.evidence.binding = Some(native());
            (runtime, Event::Attached(native()))
        }
        other => panic!("M25 table row {row} ({other}) has no event"),
    };
    (store, input(issuer, row, event))
}

#[test]
#[trace("FR-1577-AC-2", "FR-1577-AC-3", "FR-1577-AC-6", "FR-1577-AC-7")]
fn every_m25_table_row_moves_and_refuses_in_the_production_reducer() {
    let table = include_str!("../../../spec/machines/role-lane-launch/machine_m25.md");
    let rows: Vec<Vec<&str>> = table
        .lines()
        .skip_while(|line| *line != "## Transitions")
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .filter(|fields: &Vec<&str>| fields.len() == 5 && fields[2].starts_with("m25_"))
        .collect();
    assert!(!rows.is_empty());
    for fields in rows {
        let (from, to, row) = (fields[0], fields[1], fields[2]);

        // Without its authenticated evidence the row's event moves nothing.
        let (mut store, event) = m25_row_case(row);
        let before = store.case.state.clone();
        assert_eq!(format!("{:?}", before.phase), from, "{row}");
        store.evidence = m25::Evidence::default();
        assert!(m25::handle(&mut store, &event).is_err(), "{row}");
        assert_eq!(store.case.state, before, "{row}");

        let (mut store, event) = m25_row_case(row);
        let decision = recorded(m25::handle(&mut store, &event).unwrap());
        assert_eq!(decision.row, row);
        assert_eq!(format!("{:?}", decision.state.phase), to, "{row}");
        // An attachment requests no grant, starts nothing and publishes nothing.
        if ["m25_t28_", "m25_t29_", "m25_t30_", "m25_t31_"]
            .iter()
            .any(|attach| row.starts_with(attach))
        {
            assert!(decision.effects.is_empty(), "{row}");
            assert!(decision.emits.is_empty(), "{row}");
        }
        assert_eq!(
            m25::handle(&mut store, &event),
            Ok(Delivery::Replayed(decision)),
            "{row}"
        );
    }
}

fn residue(owner: &str) -> m25::Residue {
    m25::Residue {
        resource: record(owner, "resource"),
        owner: owner.into(),
    }
}

#[test]
#[trace("FR-1577-AC-2", "FR-1577-AC-6")]
fn m25_dispatch_refuses_each_mismatched_expired_spent_or_foreign_claim() {
    type Change = fn(&mut m25::Evidence);
    let cases: [(&str, Change, Refusal); 6] = [
        (
            "scope",
            |evidence| evidence.scope.as_mut().unwrap().lane = "other".into(),
            Refusal::Scope,
        ),
        (
            "preparation",
            |evidence| evidence.preparation = Some(record("ix-runtime/M26", "other")),
            Refusal::Scope,
        ),
        (
            "seat",
            |evidence| evidence.seat = Some(record("ix-runtime/M27", "other")),
            Refusal::Scope,
        ),
        (
            "expired",
            |evidence| evidence.now = Some(u64::MAX),
            Refusal::Stale,
        ),
        (
            "spent",
            |evidence| evidence.spent_claim = Some(record("ix-runtime/M27", "spent")),
            Refusal::Stale,
        ),
        (
            "foreign",
            |evidence| {
                evidence.claim.as_mut().unwrap().record = record("ix-runtime/M26", "foreign")
            },
            Refusal::Scope,
        ),
    ];
    for (name, change, refusal) in cases {
        let (mut store, event) = m25_row_case("m25_t06_validating_1_1");
        change(&mut store.evidence);
        assert_eq!(m25::handle(&mut store, &event), Err(refusal), "{name}");
        assert_eq!(store.case.state.phase, m25::Phase::Validating, "{name}");
    }
}

#[test]
#[trace("FR-1577-AC-4")]
fn m25_cleanup_keeps_each_original_resource_with_its_owner() {
    let originals = BTreeSet::from([residue("ix-runtime/M26"), residue("ix-relay/M16")]);

    let (mut store, event) = m25_row_case("m25_t19_failed_1_1");
    store.case.state.residue = originals.clone();
    let decision = recorded(m25::handle(&mut store, &event).unwrap());
    assert_eq!(
        decision.effects,
        std::iter::once(m25::Effect::RequestRuntimeCleanup {
            native: native(),
            authority: record("dev-team/launcher", "cleanup"),
        })
        .chain(
            originals
                .iter()
                .cloned()
                .map(m25::Effect::RequestOwnerDisposition)
        )
        .collect::<Vec<_>>()
    );

    let (mut store, event) = m25_row_case("m25_t21_cleaning_1_1");
    store.case.state.residue = originals.clone();
    let decision = recorded(m25::handle(&mut store, &event).unwrap());
    assert_eq!(
        decision.effects,
        vec![m25::Effect::SubmitBoardResidue {
            original: record("dev-team/launcher", "unresolved"),
            residue: originals.clone(),
        }]
    );

    // A successor's release does not settle the original resources, whether
    // the confirmation names the originals or only the successor.
    let successor = BTreeSet::from([residue("ix-runtime/M27")]);
    for confirmed in [&originals, &successor] {
        let (mut store, mut event) = m25_row_case("m25_t20_cleaning_1_1");
        store.case.state.residue = originals.clone();
        event.body = m25::Event::CleanupConfirmed(confirmed.clone());
        store.evidence.dispositions = Some(successor.clone());
        assert_eq!(m25::handle(&mut store, &event), Err(Refusal::Scope));
        assert_eq!(store.case.state.residue, originals);
    }

    for row in [
        "m25_t07_validating_1_1",
        "m25_t16_verified_1_1",
        "m25_t17_bound_1_1",
        "m25_t22_prepared_1_1",
        "m25_t23_starting_1_1",
    ] {
        let (mut store, event) = m25_row_case(row);
        let decision = recorded(m25::handle(&mut store, &event).unwrap());
        assert_eq!(decision.emits, vec!["E381".to_owned()], "{row}");
    }
}
