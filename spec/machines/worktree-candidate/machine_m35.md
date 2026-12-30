---
id: M35
title: "M35 Worktree and candidate"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/dev-team/m35_binding_commit_request
  - type: references
    target: ix://agent-ix/dev-team/subject_m35
  - type: consumes
    target: ix://agent-ix/dev-team/E001
  - type: consumes
    target: ix://agent-ix/dev-team/E002
  - type: consumes
    target: ix://agent-ix/quoin/E018
  - type: consumes
    target: ix://agent-ix/quoin/E019
  - type: consumes
    target: ix://agent-ix/ix-board/E040
  - type: consumes
    target: ix://agent-ix/ix-board/E041
  - type: consumes
    target: ix://agent-ix/ix-board/E042
  - type: consumes
    target: ix://agent-ix/ix-board/E043
  - type: consumes
    target: ix://agent-ix/ix-board/E044
  - type: consumes
    target: ix://agent-ix/dev-team/E084
  - type: consumes
    target: ix://agent-ix/ix-board/E085
  - type: consumes
    target: ix://agent-ix/ix-runtime/E155
  - type: consumes
    target: ix://agent-ix/ix-runtime/E156
  - type: consumes
    target: ix://agent-ix/ix-runtime/E157
  - type: consumes
    target: ix://agent-ix/ix-build/E163
  - type: consumes
    target: ix://agent-ix/ix-build/E164
  - type: consumes
    target: ix://agent-ix/ix-build/E165
  - type: consumes
    target: ix://agent-ix/dev-team/E184
  - type: consumes
    target: ix://agent-ix/ix-board/E185
  - type: consumes
    target: ix://agent-ix/ix-board/E186
  - type: consumes
    target: ix://agent-ix/ix-board/E187
  - type: consumes
    target: ix://agent-ix/ix-board/E188
  - type: consumes
    target: ix://agent-ix/ix-board/E201
  - type: consumes
    target: ix://agent-ix/dev-team/E206
  - type: consumes
    target: ix://agent-ix/dev-team/E207
  - type: consumes
    target: ix://agent-ix/dev-team/E400
  - type: consumes
    target: ix://agent-ix/dev-team/E401
  - type: consumes
    target: ix://agent-ix/dev-team/E402
  - type: consumes
    target: ix://agent-ix/dev-team/m35_authority_finding
  - type: consumes
    target: ix://agent-ix/dev-team/m35_protected_disposition
  - type: raises
    target: ix://agent-ix/dev-team/E184
operating_contract:
  owner: ix://agent-ix/dev-team/FR-1596
  subject: ix://agent-ix/dev-team/subject_m35
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Requested
  terminal_states: ["Released","Preserved"]
  actors:
    - id: qualified_cleanup_request_issuer
      authority: ix://agent-ix/dev-team/E206
    - id: authorized_case_owner
      authority: ix://agent-ix/dev-team/FR-1596
    - id: authorized_design_owner
      authority: ix://agent-ix/dev-team/FR-1596
    - id: board_after_verified_editor_or_managed_submission
      authority: ix://agent-ix/dev-team/FR-1596
    - id: board_deadline_evaluator
      authority: ix://agent-ix/ix-board/FR-1574
    - id: board_delivery_controller
      authority: ix://agent-ix/dev-team/FR-1596
    - id: board_obligation_evaluator
      authority: ix://agent-ix/ix-board/FR-1574
    - id: board_review_authority
      authority: ix://agent-ix/dev-team/FR-1596
    - id: case_authorized_worktree_manager
      authority: ix://agent-ix/dev-team/FR-1596
    - id: case_authorized_worktree_manager_through_board
      authority: ix://agent-ix/dev-team/FR-1596
    - id: design_reviewer
      authority: ix://agent-ix/dev-team/FR-1596
    - id: git_hub_adapter
      authority: ix://agent-ix/dev-team/FR-1596
    - id: ix_build_local_scheduler
      authority: ix://agent-ix/dev-team/FR-1596
    - id: ix_build_requester_queue
      authority: ix://agent-ix/dev-team/FR-1596
    - id: ix_build_result_authority
      authority: ix://agent-ix/dev-team/FR-1596
    - id: native_dispatcher
      authority: ix://agent-ix/ix-runtime/M28
    - id: native_observer
      authority: ix://agent-ix/ix-runtime/M28
    - id: owning_source_adapter
      authority: ix://agent-ix/dev-team/FR-1596
    - id: resource_owners
      authority: ix://agent-ix/dev-team/FR-1596
    - id: runtime_child_controller
      authority: ix://agent-ix/ix-runtime/M28
    - id: source_clock
      authority: ix://agent-ix/dev-team/FR-1596
    - id: worktree_controller
      authority: ix://agent-ix/dev-team/FR-1596
  transitions:
    - id: m35_t41_created_1_1
      operation: m35_t41_created_1_1
      event: ix://agent-ix/dev-team/m35_binding_commit_request
      actor: worktree_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: ["ix://agent-ix/dev-team/E184"]
    - id: m35_t40_mergeobserved_1_1
      operation: m35_t40_mergeobserved_1_1
      event: ix://agent-ix/dev-team/E084
      actor: board_obligation_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t02_requested_1_1
      operation: m35_t02_requested_1_1
      event: ix://agent-ix/dev-team/E401
      actor: worktree_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t03_requested_1_1
      operation: m35_t03_requested_1_1
      event: ix://agent-ix/dev-team/E402
      actor: worktree_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t04_reserved_1_1
      operation: m35_t04_reserved_1_1
      event: ix://agent-ix/dev-team/E402
      actor: worktree_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t05_reserved_1_1
      operation: m35_t05_reserved_1_1
      event: ix://agent-ix/dev-team/E402
      actor: worktree_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t05_reserved_2_1
      operation: m35_t05_reserved_2_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t06_created_1_1
      operation: m35_t06_created_1_1
      event: ix://agent-ix/dev-team/E184
      actor: worktree_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m35_t07_bound_1_1
      operation: m35_t07_bound_1_1
      event: ix://agent-ix/ix-board/E040
      actor: board_after_verified_editor_or_managed_submission
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m35_t08_editing_1_1
      operation: m35_t08_editing_1_1
      event: ix://agent-ix/ix-build/E163
      actor: ix_build_requester_queue
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t08_published_1_1
      operation: m35_t08_published_1_1
      event: ix://agent-ix/ix-build/E163
      actor: ix_build_requester_queue
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t08_revising_1_1
      operation: m35_t08_revising_1_1
      event: ix://agent-ix/ix-build/E163
      actor: ix_build_requester_queue
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t09_verifying_1_1
      operation: m35_t09_verifying_1_1
      event: ix://agent-ix/ix-build/E163
      actor: ix_build_requester_queue
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t09_verifying_2_1
      operation: m35_t09_verifying_2_1
      event: ix://agent-ix/ix-build/E164
      actor: ix_build_local_scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t10editing_verifying_1_1
      operation: m35_t10editing_verifying_1_1
      event: ix://agent-ix/ix-build/E165
      actor: ix_build_result_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t10published_verifying_1_1
      operation: m35_t10published_verifying_1_1
      event: ix://agent-ix/ix-build/E165
      actor: ix_build_result_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t10revising_verifying_1_1
      operation: m35_t10revising_verifying_1_1
      event: ix://agent-ix/ix-build/E165
      actor: ix_build_result_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t11_verifying_1_1
      operation: m35_t11_verifying_1_1
      event: ix://agent-ix/ix-build/E165
      actor: ix_build_result_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t12editing_editing_1_1
      operation: m35_t12editing_editing_1_1
      event: ix://agent-ix/ix-board/E185
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t12editing_editing_2_1
      operation: m35_t12editing_editing_2_1
      event: ix://agent-ix/ix-board/E187
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t12verifying_verifying_1_1
      operation: m35_t12verifying_verifying_1_1
      event: ix://agent-ix/ix-board/E185
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t12verifying_verifying_2_1
      operation: m35_t12verifying_verifying_2_1
      event: ix://agent-ix/ix-board/E187
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t13_published_1_1
      operation: m35_t13_published_1_1
      event: ix://agent-ix/ix-board/E187
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t14_published_1_1
      operation: m35_t14_published_1_1
      event: ix://agent-ix/ix-board/E186
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t14_published_2_1
      operation: m35_t14_published_2_1
      event: ix://agent-ix/ix-board/E188
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-2"]
      emitted_events: []
    - id: m35_t15_published_1_1
      operation: m35_t15_published_1_1
      event: ix://agent-ix/ix-board/E041
      actor: case_authorized_worktree_manager_through_board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t16_published_1_1
      operation: m35_t16_published_1_1
      event: ix://agent-ix/ix-board/E041
      actor: case_authorized_worktree_manager_through_board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m35_t17_frozen_1_1
      operation: m35_t17_frozen_1_1
      event: ix://agent-ix/ix-board/E042
      actor: board_review_authority
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t17_frozen_2_1
      operation: m35_t17_frozen_2_1
      event: ix://agent-ix/quoin/E019
      actor: design_reviewer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t18_frozen_1_1
      operation: m35_t18_frozen_1_1
      event: ix://agent-ix/ix-board/E187
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t19_revising_1_1
      operation: m35_t19_revising_1_1
      event: ix://agent-ix/ix-board/E187
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t20_revising_1_1
      operation: m35_t20_revising_1_1
      event: ix://agent-ix/ix-board/E043
      actor: case_authorized_worktree_manager_through_board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t21_mergeobserved_1_1
      operation: m35_t21_mergeobserved_1_1
      event: ix://agent-ix/dev-team/m35_protected_disposition
      actor: board_delivery_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t22_published_1_1
      operation: m35_t22_published_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t22_frozen_1_1
      operation: m35_t22_frozen_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t22_revising_1_1
      operation: m35_t22_revising_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t22_mergeobserved_1_1
      operation: m35_t22_mergeobserved_1_1
      event: ix://agent-ix/dev-team/m35_authority_finding
      actor: board_delivery_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t22_mergeobserved_2_1
      operation: m35_t22_mergeobserved_2_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t23_delivered_1_1
      operation: m35_t23_delivered_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t36_published_1_1
      operation: m35_t36_published_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t36_frozen_1_1
      operation: m35_t36_frozen_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t36_revising_1_1
      operation: m35_t36_revising_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t36_mergeobserved_1_1
      operation: m35_t36_mergeobserved_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t36_deliverydisputed_1_1
      operation: m35_t36_deliverydisputed_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t37_deliverydisputed_1_1
      operation: m35_t37_deliverydisputed_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t38_deliverydisputed_1_1
      operation: m35_t38_deliverydisputed_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t38_mergeobserved_1_1
      operation: m35_t38_mergeobserved_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t39_frozen_1_1
      operation: m35_t39_frozen_1_1
      event: ix://agent-ix/ix-board/E201
      actor: git_hub_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-3"]
      emitted_events: []
    - id: m35_t40_releasing_1_1
      operation: m35_t40_releasing_1_1
      event: ix://agent-ix/dev-team/E084
      actor: board_obligation_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t40_deliverydisputed_1_1
      operation: m35_t40_deliverydisputed_1_1
      event: ix://agent-ix/dev-team/E084
      actor: board_obligation_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t24_reserved_1_1
      operation: m35_t24_reserved_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t24_created_1_1
      operation: m35_t24_created_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t24_bound_1_1
      operation: m35_t24_bound_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t24_editing_1_1
      operation: m35_t24_editing_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t24_verifying_1_1
      operation: m35_t24_verifying_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t24_published_1_1
      operation: m35_t24_published_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t24_frozen_1_1
      operation: m35_t24_frozen_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t24_revising_1_1
      operation: m35_t24_revising_1_1
      event: ix://agent-ix/dev-team/E206
      actor: qualified_cleanup_request_issuer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t25_releasing_1_1
      operation: m35_t25_releasing_1_1
      event: ix://agent-ix/dev-team/E207
      actor: resource_owners
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t26_releasing_1_1
      operation: m35_t26_releasing_1_1
      event: ix://agent-ix/dev-team/E207
      actor: resource_owners
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t27_releasing_1_1
      operation: m35_t27_releasing_1_1
      event: ix://agent-ix/dev-team/E001
      actor: owning_source_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t27_releasing_2_1
      operation: m35_t27_releasing_2_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t28_releasing_1_1
      operation: m35_t28_releasing_1_1
      event: ix://agent-ix/ix-board/E085
      actor: board_deadline_evaluator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t29_bound_1_1
      operation: m35_t29_bound_1_1
      event: ix://agent-ix/ix-runtime/E155
      actor: native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: ["ix://agent-ix/dev-team/E184"]
    - id: m35_t29_editing_1_1
      operation: m35_t29_editing_1_1
      event: ix://agent-ix/ix-runtime/E155
      actor: native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: ["ix://agent-ix/dev-team/E184"]
    - id: m35_t29_verifying_1_1
      operation: m35_t29_verifying_1_1
      event: ix://agent-ix/ix-runtime/E155
      actor: native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: ["ix://agent-ix/dev-team/E184"]
    - id: m35_t29_published_1_1
      operation: m35_t29_published_1_1
      event: ix://agent-ix/ix-runtime/E155
      actor: native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: ["ix://agent-ix/dev-team/E184"]
    - id: m35_t29_frozen_1_1
      operation: m35_t29_frozen_1_1
      event: ix://agent-ix/ix-runtime/E155
      actor: native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: ["ix://agent-ix/dev-team/E184"]
    - id: m35_t29_revising_1_1
      operation: m35_t29_revising_1_1
      event: ix://agent-ix/ix-runtime/E155
      actor: native_dispatcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: ["ix://agent-ix/dev-team/E184"]
    - id: m35_t30_bound_1_1
      operation: m35_t30_bound_1_1
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_bound_2_1
      operation: m35_t30_bound_2_1
      event: ix://agent-ix/ix-runtime/E157
      actor: runtime_child_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_editing_1_1
      operation: m35_t30_editing_1_1
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_editing_2_1
      operation: m35_t30_editing_2_1
      event: ix://agent-ix/ix-runtime/E157
      actor: runtime_child_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_verifying_1_1
      operation: m35_t30_verifying_1_1
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_verifying_2_1
      operation: m35_t30_verifying_2_1
      event: ix://agent-ix/ix-runtime/E157
      actor: runtime_child_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_published_1_1
      operation: m35_t30_published_1_1
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_published_2_1
      operation: m35_t30_published_2_1
      event: ix://agent-ix/ix-runtime/E157
      actor: runtime_child_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_frozen_1_1
      operation: m35_t30_frozen_1_1
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_frozen_2_1
      operation: m35_t30_frozen_2_1
      event: ix://agent-ix/ix-runtime/E157
      actor: runtime_child_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_revising_1_1
      operation: m35_t30_revising_1_1
      event: ix://agent-ix/ix-runtime/E156
      actor: native_observer
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t30_revising_2_1
      operation: m35_t30_revising_2_1
      event: ix://agent-ix/ix-runtime/E157
      actor: runtime_child_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_bound_1_1
      operation: m35_t31_bound_1_1
      event: ix://agent-ix/quoin/E018
      actor: authorized_design_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_bound_2_1
      operation: m35_t31_bound_2_1
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_editing_1_1
      operation: m35_t31_editing_1_1
      event: ix://agent-ix/quoin/E018
      actor: authorized_design_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_editing_2_1
      operation: m35_t31_editing_2_1
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_verifying_1_1
      operation: m35_t31_verifying_1_1
      event: ix://agent-ix/quoin/E018
      actor: authorized_design_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_verifying_2_1
      operation: m35_t31_verifying_2_1
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_published_1_1
      operation: m35_t31_published_1_1
      event: ix://agent-ix/quoin/E018
      actor: authorized_design_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_published_2_1
      operation: m35_t31_published_2_1
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_frozen_1_1
      operation: m35_t31_frozen_1_1
      event: ix://agent-ix/quoin/E018
      actor: authorized_design_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_frozen_2_1
      operation: m35_t31_frozen_2_1
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_revising_1_1
      operation: m35_t31_revising_1_1
      event: ix://agent-ix/quoin/E018
      actor: authorized_design_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t31_revising_2_1
      operation: m35_t31_revising_2_1
      event: ix://agent-ix/ix-board/E044
      actor: authorized_case_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-1"]
      emitted_events: []
    - id: m35_t35_reserved_1_1
      operation: m35_t35_reserved_1_1
      event: ix://agent-ix/dev-team/E402
      actor: worktree_controller
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
    - id: m35_t35_reserved_2_1
      operation: m35_t35_reserved_2_1
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1596-AC-4"]
      emitted_events: []
  guards:
    - clause: exact_initial_worktree_bind_compare
      evidence:
        - fact: ix://agent-ix/dev-team/m35_binding_commit_request
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-runtime/E154
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: refuse
    - clause: exact_protected_merge_deadline_obligation
      evidence:
        - fact: ix://agent-ix/dev-team/E084
          authority: ix://agent-ix/ix-board/FR-1574
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: atomic_free_path_and_branch_reservation
      evidence:
        - fact: ix://agent-ix/dev-team/E401
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: bound_actual_merge_and_protected_authority_fails
      evidence:
        - fact: ix://agent-ix/dev-team/m35_authority_finding
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: bound_merge_and_missing_pin_or_verified_mismatch
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: cleanup_evidence_expired
      evidence:
        - fact: ix://agent-ix/dev-team/E002
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: wait-for-evidence
    - clause: cleanup_evidence_unknown
      evidence:
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: wait-for-evidence
    - clause: cleanup_for_exact_verified_delivery
      evidence:
        - fact: ix://agent-ix/dev-team/E206
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: cleanup_obligation_due
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: refuse
    - clause: creation_expired_and_absence_proved
      evidence:
        - fact: ix://agent-ix/dev-team/E002
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: creation_expired_with_possible_residue
      evidence:
        - fact: ix://agent-ix/dev-team/E002
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: creation_failed_and_absence_proved
      evidence:
        - fact: ix://agent-ix/dev-team/E402
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: creation_uncertain_with_possible_residue
      evidence:
        - fact: ix://agent-ix/dev-team/E402
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: current_case_cancel_return_or_retirement_authorizes_cleanup
      evidence:
        - fact: ix://agent-ix/dev-team/E206
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: current_case_move_matches_worktree
      evidence:
        - fact: ix://agent-ix/ix-board/E040
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: current_child_and_approved_spec
      evidence:
        - fact: ix://agent-ix/dev-team/E184
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-runtime/E154
          authority: ix://agent-ix/ix-runtime/M28
        - fact: ix://agent-ix/quoin/E018
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: current_pull_and_head
      evidence:
        - fact: ix://agent-ix/ix-board/E186
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-board/E188
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: design_change_for_governing_spec
      evidence:
        - fact: ix://agent-ix/quoin/E019
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: exact_accepted_build_receipt_and_all_other_requests_ended_return_editing
      evidence:
        - fact: ix://agent-ix/ix-build/E165
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-build/E163
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: wait-for-evidence
    - clause: exact_accepted_build_receipt_and_all_other_requests_ended_return_published
      evidence:
        - fact: ix://agent-ix/ix-build/E165
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-build/E163
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: wait-for-evidence
    - clause: exact_accepted_build_receipt_and_all_other_requests_ended_return_revising
      evidence:
        - fact: ix://agent-ix/ix-build/E165
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-build/E163
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: wait-for-evidence
    - clause: exact_accepted_build_receipt_and_another_verified_bound_request_remains_live
      evidence:
        - fact: ix://agent-ix/ix-build/E165
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-build/E163
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: wait-for-evidence
    - clause: exact_bound_head_changed_while_frozen
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: exact_bound_pull_and_head
      evidence:
        - fact: ix://agent-ix/ix-board/E185
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: exact_bound_ref_and_head
      evidence:
        - fact: ix://agent-ix/ix-board/E187
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: exact_child_closed
      evidence:
        - fact: ix://agent-ix/ix-runtime/E157
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: refuse
    - clause: exact_child_unresolved
      evidence:
        - fact: ix://agent-ix/ix-runtime/E156
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: refuse
    - clause: exact_disposition_deadline_still_unresolved
      evidence:
        - fact: ix://agent-ix/ix-board/E085
          authority: ix://agent-ix/ix-board/FR-1574
      on_unknown: reconcile
    - clause: exact_linked_checkout_created
      evidence:
        - fact: ix://agent-ix/dev-team/E402
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: exact_original_cleanup_condition_obligation
      evidence:
        - fact: ix://agent-ix/dev-team/E084
          authority: ix://agent-ix/ix-board/FR-1574
        - fact: ix://agent-ix/dev-team/E402
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: exact_original_dispute_condition_obligation
      evidence:
        - fact: ix://agent-ix/dev-team/E084
          authority: ix://agent-ix/ix-board/FR-1574
        - fact: ix://agent-ix/dev-team/E402
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: exact_protected_committed_merge_and_candidate_binding
      evidence:
        - fact: ix://agent-ix/dev-team/m35_protected_disposition
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-board/E161
          authority: ix://agent-ix/ix-board/FR-1592
      on_unknown: reconcile
    - clause: exact_replacement_editor_for_case
      evidence:
        - fact: ix://agent-ix/ix-runtime/E155
          authority: ix://agent-ix/ix-runtime/M28
      on_unknown: refuse
    - clause: exact_request_admitted
      evidence:
        - fact: ix://agent-ix/ix-build/E164
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: failed_before_reservation_no_allocation
      evidence:
        - fact: ix://agent-ix/dev-team/E402
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: findings_for_frozen_head
      evidence:
        - fact: ix://agent-ix/ix-board/E042
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: foreign_or_unattributable_repository_candidate
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: freeze_requirements_not_proved
      evidence:
        - fact: ix://agent-ix/ix-board/E041
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: independent_exact_custody_disposition
      evidence:
        - fact: ix://agent-ix/dev-team/E206
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-board/E394
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: merge_disposition_pending
      evidence:
        - fact: ix://agent-ix/dev-team/E206
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: missing_exact_dispute_cleanup_disposition
      evidence:
        - fact: ix://agent-ix/dev-team/E206
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: named_owner_accepts_preserved_copy
      evidence:
        - fact: ix://agent-ix/dev-team/E207
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: new_approved_revision_for_case
      evidence:
        - fact: ix://agent-ix/quoin/E018
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: owned_case_blocked
      evidence:
        - fact: ix://agent-ix/ix-board/E044
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: owned_further_request_matches_source
      evidence:
        - fact: ix://agent-ix/ix-build/E163
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: owned_request_matches_source_revision
      evidence:
        - fact: ix://agent-ix/ix-build/E163
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: raw_actual_merge_matches_candidate_readback
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: reconcile
    - clause: verified_head_current_spec_and_no_live_build
      evidence:
        - fact: ix://agent-ix/ix-board/E041
          authority: ix://agent-ix/dev-team/FR-1596
        - fact: ix://agent-ix/ix-board/E043
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: refuse
    - clause: verified_removal_with_safe_resource_proof
      evidence:
        - fact: ix://agent-ix/dev-team/E207
          authority: ix://agent-ix/dev-team/FR-1596
      on_unknown: wait-for-evidence
  clocks:
    - id: worktree_creation
      authority: ix://agent-ix/dev-team/FR-1596
      starts_on: ix://agent-ix/dev-team/E401
      expires_as: ix://agent-ix/dev-team/E002
      duration_rule: ix://agent-ix/dev-team/FR-1596-AC-5
      cancel_on: ["ix://agent-ix/dev-team/E402"]
    - id: cleanup
      authority: ix://agent-ix/ix-board/FR-1574
      starts_on: ix://agent-ix/dev-team/E084
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/dev-team/FR-1596-AC-5
      cancel_on: []
    - id: protected_merge_disposition
      authority: ix://agent-ix/ix-board/FR-1574
      starts_on: ix://agent-ix/dev-team/E084
      expires_as: ix://agent-ix/ix-board/E085
      duration_rule: ix://agent-ix/dev-team/FR-1596-AC-5
      cancel_on: []
---
# [M35] M35 Worktree and candidate

Normative transition model for SWM-1596. Reserve and prove the linked checkout by exact ticket, case, repository, branch/base, path and authorized child. Board owns the only protected record; dev-team owns the specification and role bindings.

The [acceptance contract](FR-1596.md) binds the scoped authority and the [protected subject](subject_m35.md) defines the instance identity. FR-020 revision `aba3ce767b18eb268c1bbbb18876d9297d0da7a9` provides the operating contract. Public E-number kinds use the SWM-1546 catalogue namespace. Final catalogue approval and owner codec verification remain prerequisites for operational qualification.

## Properties

Each guard field projects the named condition from authenticated, versioned evidence in a single eligible cut. A missing or contradictory fact is unknown under the guard binding. It cannot be supplied by role text or by default. These Boolean projections do not create independent controller authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| condition_exact_initial_worktree_bind_compare | Boolean | 0..1 | |
| condition_exact_protected_merge_deadline_obligation | Boolean | 0..1 | |
| condition_atomic_free_path_and_branch_reservation | Boolean | 0..1 | |
| condition_bound_actual_merge_and_protected_authority_fails | Boolean | 0..1 | |
| condition_bound_merge_and_missing_pin_or_verified_mismatch | Boolean | 0..1 | |
| condition_cleanup_evidence_expired | Boolean | 0..1 | |
| condition_cleanup_evidence_unknown | Boolean | 0..1 | |
| condition_cleanup_for_exact_verified_delivery | Boolean | 0..1 | |
| condition_cleanup_obligation_due | Boolean | 0..1 | |
| condition_creation_expired_and_absence_proved | Boolean | 0..1 | |
| condition_creation_expired_with_possible_residue | Boolean | 0..1 | |
| condition_creation_failed_and_absence_proved | Boolean | 0..1 | |
| condition_creation_uncertain_with_possible_residue | Boolean | 0..1 | |
| condition_current_case_cancel_return_or_retirement_authorizes_cleanup | Boolean | 0..1 | |
| condition_current_case_move_matches_worktree | Boolean | 0..1 | |
| condition_current_child_and_approved_spec | Boolean | 0..1 | |
| condition_current_pull_and_head | Boolean | 0..1 | |
| condition_design_change_for_governing_spec | Boolean | 0..1 | |
| condition_exact_accepted_build_receipt_and_all_other_requests_ended_return_editing | Boolean | 0..1 | |
| condition_exact_accepted_build_receipt_and_all_other_requests_ended_return_published | Boolean | 0..1 | |
| condition_exact_accepted_build_receipt_and_all_other_requests_ended_return_revising | Boolean | 0..1 | |
| condition_exact_accepted_build_receipt_and_another_verified_bound_request_remains_live | Boolean | 0..1 | |
| condition_exact_bound_head_changed_while_frozen | Boolean | 0..1 | |
| condition_exact_bound_pull_and_head | Boolean | 0..1 | |
| condition_exact_bound_ref_and_head | Boolean | 0..1 | |
| condition_exact_child_closed | Boolean | 0..1 | |
| condition_exact_child_unresolved | Boolean | 0..1 | |
| condition_exact_disposition_deadline_still_unresolved | Boolean | 0..1 | |
| condition_exact_linked_checkout_created | Boolean | 0..1 | |
| condition_exact_original_cleanup_condition_obligation | Boolean | 0..1 | |
| condition_exact_original_dispute_condition_obligation | Boolean | 0..1 | |
| condition_exact_protected_committed_merge_and_candidate_binding | Boolean | 0..1 | |
| condition_exact_replacement_editor_for_case | Boolean | 0..1 | |
| condition_exact_request_admitted | Boolean | 0..1 | |
| condition_failed_before_reservation_no_allocation | Boolean | 0..1 | |
| condition_findings_for_frozen_head | Boolean | 0..1 | |
| condition_foreign_or_unattributable_repository_candidate | Boolean | 0..1 | |
| condition_freeze_requirements_not_proved | Boolean | 0..1 | |
| condition_independent_exact_custody_disposition | Boolean | 0..1 | |
| condition_merge_disposition_pending | Boolean | 0..1 | |
| condition_missing_exact_dispute_cleanup_disposition | Boolean | 0..1 | |
| condition_named_owner_accepts_preserved_copy | Boolean | 0..1 | |
| condition_new_approved_revision_for_case | Boolean | 0..1 | |
| condition_owned_case_blocked | Boolean | 0..1 | |
| condition_owned_further_request_matches_source | Boolean | 0..1 | |
| condition_owned_request_matches_source_revision | Boolean | 0..1 | |
| condition_raw_actual_merge_matches_candidate_readback | Boolean | 0..1 | |
| condition_verified_head_current_spec_and_no_live_build | Boolean | 0..1 | |
| condition_verified_removal_with_safe_resource_proof | Boolean | 0..1 | |

## Invariants

### exact_initial_worktree_bind_compare

The Board worktree controller compares the original created checkout, exact assigned role/task kind and case, immutable repository/branch/path, current epoch, verified authorized editing child and its native/binding generation. Replay reads the original compare and cannot create a second binding.

```filament
self.condition_exact_initial_worktree_bind_compare = true
```

### exact_protected_merge_deadline_obligation

M14's Board evaluator supplies E084 for the original authenticated E201, exact case/worktree binding and pending protected merge disposition. Apply G35-19 to the original condition and compare the persisted clock instance, revisioned policy and pending-merge owner.

```filament
self.condition_exact_protected_merge_deadline_obligation = true
```

### atomic_free_path_and_branch_reservation

Verified condition for M35-T02. G35-3.

```filament
self.condition_atomic_free_path_and_branch_reservation = true
```

### bound_actual_merge_and_protected_authority_fails

Verified condition for M35-T22. actual merge and candidate are proved; pin is proven absent, readback differs from the pin, the authorization/disposition compare is false, or the declared reconciliation deadline is due with the protected input still unknown.

```filament
self.condition_bound_actual_merge_and_protected_authority_fails = true
```

### bound_merge_and_missing_pin_or_verified_mismatch

Verified condition for M35-T22. actual merge and candidate are proved; pin is proven absent, readback differs from the pin, the authorization/disposition compare is false, or the declared reconciliation deadline is due with the protected input still unknown.

```filament
self.condition_bound_merge_and_missing_pin_or_verified_mismatch = true
```

### cleanup_evidence_expired

Verified condition for M35-T27.

```filament
self.condition_cleanup_evidence_expired = true
```

### cleanup_evidence_unknown

Verified condition for M35-T27.

```filament
self.condition_cleanup_evidence_unknown = true
```

### cleanup_for_exact_verified_delivery

Verified condition for M35-T23. exact matching worktree and protected delivery disposition for the current case/custody revision.

```filament
self.condition_cleanup_for_exact_verified_delivery = true
```

### cleanup_obligation_due

Verified condition for M35-T28. Require the exact E085 from Board M14 for the already-bound CompleteCleanup condition and its original deadline and cleanup custody.

```filament
self.condition_cleanup_obligation_due = true
```

### creation_expired_and_absence_proved

Verified condition for M35-T05. authoritative readback proves no worktree or branch residue is held.

```filament
self.condition_creation_expired_and_absence_proved = true
```

### creation_expired_with_possible_residue

Verified condition for M35-T35. current reservation and exact named possible residue.

```filament
self.condition_creation_expired_with_possible_residue = true
```

### creation_failed_and_absence_proved

Verified condition for M35-T05. authoritative readback proves no worktree or branch residue is held.

```filament
self.condition_creation_failed_and_absence_proved = true
```

### creation_uncertain_with_possible_residue

Verified condition for M35-T35. current reservation and exact named possible residue.

```filament
self.condition_creation_uncertain_with_possible_residue = true
```

### current_case_cancel_return_or_retirement_authorizes_cleanup

Verified condition for M35-T24. exact authorized cancellation/return and matching custody.

```filament
self.condition_current_case_cancel_return_or_retirement_authorizes_cleanup = true
```

### current_case_move_matches_worktree

Verified condition for M35-T07. G35-1.

```filament
self.condition_current_case_move_matches_worktree = true
```

### current_child_and_approved_spec

Verified condition for M35-T06. G35-5, G35-6.

```filament
self.condition_current_child_and_approved_spec = true
```

### current_pull_and_head

Verified condition for M35-T14. exact current PR/head.

```filament
self.condition_current_pull_and_head = true
```

### design_change_for_governing_spec

Verified condition for M35-T17.

```filament
self.condition_design_change_for_governing_spec = true
```

### exact_accepted_build_receipt_and_all_other_requests_ended_return_editing

Verified condition for M35-T10. G35-16 and G35-8.

```filament
self.condition_exact_accepted_build_receipt_and_all_other_requests_ended_return_editing = true
```

### exact_accepted_build_receipt_and_all_other_requests_ended_return_published

Verified condition for M35-T10. G35-16 and G35-8.

```filament
self.condition_exact_accepted_build_receipt_and_all_other_requests_ended_return_published = true
```

### exact_accepted_build_receipt_and_all_other_requests_ended_return_revising

Verified condition for M35-T10. G35-16 and G35-8.

```filament
self.condition_exact_accepted_build_receipt_and_all_other_requests_ended_return_revising = true
```

### exact_accepted_build_receipt_and_another_verified_bound_request_remains_live

Verified condition for M35-T11. G35-16; G35-8 is proven false.

```filament
self.condition_exact_accepted_build_receipt_and_another_verified_bound_request_remains_live = true
```

### exact_bound_head_changed_while_frozen

Verified condition for M35-T18.

```filament
self.condition_exact_bound_head_changed_while_frozen = true
```

### exact_bound_pull_and_head

Verified condition for M35-T12. G35-9.

```filament
self.condition_exact_bound_pull_and_head = true
```

### exact_bound_ref_and_head

Verified condition for M35-T12, M35-T13, M35-T19. G35-9.

```filament
self.condition_exact_bound_ref_and_head = true
```

### exact_child_closed

Verified condition for M35-T30.

```filament
self.condition_exact_child_closed = true
```

### exact_child_unresolved

Verified condition for M35-T30.

```filament
self.condition_exact_child_unresolved = true
```

### exact_disposition_deadline_still_unresolved

Verified condition for M35-T22. The actual merge and candidate are proved, and the Board M14 E085 matches their original pending-merge condition and deadline. The pin is proven absent, readback differs from the pin, the authorization/disposition compare is false, or the deadline is due with the protected input still unknown.

```filament
self.condition_exact_disposition_deadline_still_unresolved = true
```

### exact_linked_checkout_created

Verified condition for M35-T04. G35-4.

```filament
self.condition_exact_linked_checkout_created = true
```

### exact_original_cleanup_condition_obligation

Verified condition for M35-T40. G35-19.

```filament
self.condition_exact_original_cleanup_condition_obligation = true
```

### exact_original_dispute_condition_obligation

Verified condition for M35-T40. G35-19.

```filament
self.condition_exact_original_dispute_condition_obligation = true
```

### exact_protected_committed_merge_and_candidate_binding

Verified condition for M35-T21. G35-11.

```filament
self.condition_exact_protected_committed_merge_and_candidate_binding = true
```

### exact_replacement_editor_for_case

Verified condition for M35-T29. G35-5.

```filament
self.condition_exact_replacement_editor_for_case = true
```

### exact_request_admitted

Verified condition for M35-T09. G35-7.

```filament
self.condition_exact_request_admitted = true
```

### failed_before_reservation_no_allocation

Verified condition for M35-T03. no allocation/creation for this proposal occurred.

```filament
self.condition_failed_before_reservation_no_allocation = true
```

### findings_for_frozen_head

Verified condition for M35-T17.

```filament
self.condition_findings_for_frozen_head = true
```

### foreign_or_unattributable_repository_candidate

Verified condition for M35-T36. different or unverified repository or PR.

```filament
self.condition_foreign_or_unattributable_repository_candidate = true
```

### freeze_requirements_not_proved

Verified condition for M35-T16.

```filament
self.condition_freeze_requirements_not_proved = true
```

### independent_exact_custody_disposition

Verified condition for M35-T37. G35-17.

```filament
self.condition_independent_exact_custody_disposition = true
```

### merge_disposition_pending

Verified condition for M35-T38. exact worktree; still MergeObserved, or in DeliveryDisputed with G35-17 false or unknown.

```filament
self.condition_merge_disposition_pending = true
```

### missing_exact_dispute_cleanup_disposition

Verified condition for M35-T38. exact worktree; still MergeObserved, or in DeliveryDisputed with G35-17 false or unknown.

```filament
self.condition_missing_exact_dispute_cleanup_disposition = true
```

### named_owner_accepts_preserved_copy

Verified condition for M35-T26. G35-15.

```filament
self.condition_named_owner_accepts_preserved_copy = true
```

### new_approved_revision_for_case

Verified condition for M35-T31.

```filament
self.condition_new_approved_revision_for_case = true
```

### owned_case_blocked

Verified condition for M35-T31.

```filament
self.condition_owned_case_blocked = true
```

### owned_further_request_matches_source

Verified condition for M35-T09. G35-7.

```filament
self.condition_owned_further_request_matches_source = true
```

### owned_request_matches_source_revision

Verified condition for M35-T08. G35-7.

```filament
self.condition_owned_request_matches_source_revision = true
```

### raw_actual_merge_matches_candidate_readback

Verified condition for M35-T39. G35-18.

```filament
self.condition_raw_actual_merge_matches_candidate_readback = true
```

### verified_head_current_spec_and_no_live_build

Verified condition for M35-T15, M35-T20. G35-10.

```filament
self.condition_verified_head_current_spec_and_no_live_build = true
```

### verified_removal_with_safe_resource_proof

Verified condition for M35-T25. G35-12, G35-13, G35-14 checked by the resource owner immediately before its action, plus end-of-use/removal receipt from that owner.

```filament
self.condition_verified_removal_with_safe_resource_proof = true
```

## Operations

### m35_t41_created_1_1

M35-T41. The Board worktree controller alone commits the exact initial binding and stable E184 outbox in one protected compare. Emit the original E184 after that commit. No case-start effect follows from this compare.

Pre: exact_initial_worktree_bind_compare

### m35_t40_mergeobserved_1_1

M35-T40. Join M14's exact pending-merge disposition obligation to the original bound GitHub E201 and current protected custody. Keep the original deadline and hold cleanup while the protected merge result remains unknown.

Pre: exact_protected_merge_deadline_obligation

### m35_t02_requested_1_1

M35-T02. Read E401 `worktree.reserved`. Reserve path and branch name

Pre: atomic_free_path_and_branch_reservation

### m35_t03_requested_1_1

M35-T03. Read E402 (failed before reservation; G35-2 or G35-3 false). Record failure against its proposed-worktree identity; never synthesize an E401 reservation

Pre: failed_before_reservation_no_allocation

### m35_t04_reserved_1_1

M35-T04. Read E402 `worktree.created` (created). Accept verified created checkout for the reserved path and branch

Pre: exact_linked_checkout_created

### m35_t05_reserved_1_1

M35-T05. Read E402 (failed) or recorded creation expiry. Remove the reservation with proof that no cleanup remains

Pre: creation_failed_and_absence_proved

### m35_t05_reserved_2_1

M35-T05. Read E402 (failed) or recorded creation expiry. Remove the reservation with proof that no cleanup remains

Pre: creation_expired_and_absence_proved

### m35_t06_created_1_1

M35-T06. Read the original E184 from T41 and verify the already-committed case, repository, branch and authorized editing-child binding. Correlate the protected original operation and epoch/generation; E184 alone cannot supply them. Replay preserves the producer ID. M06 alone can subsequently commit E040 when its conditions hold. The managed E163 path remains independent.

Pre: current_child_and_approved_spec

### m35_t07_bound_1_1

M35-T07. Read E040 `change.started`. Record no further effect.

Pre: current_case_move_matches_worktree

### m35_t08_editing_1_1

M35-T08. Read E163 `build.queued` bound to this worktree. Record request ID and source revision; remember the state to return to

Pre: owned_request_matches_source_revision

### m35_t08_published_1_1

M35-T08. Read E163 `build.queued` bound to this worktree. Record request ID and source revision; remember the state to return to

Pre: owned_request_matches_source_revision

### m35_t08_revising_1_1

M35-T08. Read E163 `build.queued` bound to this worktree. Record request ID and source revision; remember the state to return to

Pre: owned_request_matches_source_revision

### m35_t09_verifying_1_1

M35-T09. Read E163, E164 `build.admitted` (further or same request). Record

Pre: owned_further_request_matches_source

### m35_t09_verifying_2_1

M35-T09. Read E163, E164 `build.admitted` (further or same request). Record

Pre: exact_request_admitted

### m35_t10editing_verifying_1_1

M35-T10. Read E165 `build.ended` (any outcome), no other bound request live. Record authoritative terminal result and ran flag for that exact accepted request

Pre: exact_accepted_build_receipt_and_all_other_requests_ended_return_editing

### m35_t10published_verifying_1_1

M35-T10. Read E165 `build.ended` (any outcome), no other bound request live. Record authoritative terminal result and ran flag for that exact accepted request

Pre: exact_accepted_build_receipt_and_all_other_requests_ended_return_published

### m35_t10revising_verifying_1_1

M35-T10. Read E165 `build.ended` (any outcome), no other bound request live. Record authoritative terminal result and ran flag for that exact accepted request

Pre: exact_accepted_build_receipt_and_all_other_requests_ended_return_revising

### m35_t11_verifying_1_1

M35-T11. Read E165, another bound request still live. Record only that request's terminal result; keep other live requests

Pre: exact_accepted_build_receipt_and_another_verified_bound_request_remains_live

### m35_t12editing_editing_1_1

M35-T12. Read E185 `repo.pull_opened` or E187 `repo.pushed` to the bound branch. Record PR and head

Pre: exact_bound_pull_and_head

### m35_t12editing_editing_2_1

M35-T12. Read E185 `repo.pull_opened` or E187 `repo.pushed` to the bound branch. Record PR and head

Pre: exact_bound_ref_and_head

### m35_t12verifying_verifying_1_1

M35-T12. Read E185 `repo.pull_opened` or E187 `repo.pushed` to the bound branch. Record PR and head

Pre: exact_bound_pull_and_head

### m35_t12verifying_verifying_2_1

M35-T12. Read E185 `repo.pull_opened` or E187 `repo.pushed` to the bound branch. Record PR and head

Pre: exact_bound_ref_and_head

### m35_t13_published_1_1

M35-T13. Read E187 `repo.pushed`. Record the new head

Pre: exact_bound_ref_and_head

### m35_t14_published_1_1

M35-T14. Read E186 `repo.draft_changed`, E188 `repo.status_changed`. Record the provider status as evidence only

Pre: current_pull_and_head

### m35_t14_published_2_1

M35-T14. Read E186 `repo.draft_changed`, E188 `repo.status_changed`. Record the provider status as evidence only

Pre: current_pull_and_head

### m35_t15_published_1_1

M35-T15. Read E041 `change.frozen`. Pin the candidate head

Pre: verified_head_current_spec_and_no_live_build

### m35_t16_published_1_1

M35-T16. Read E041 with G35-10 false or unknown. Refuse with the named reason

Pre: freeze_requirements_not_proved

### m35_t17_frozen_1_1

M35-T17. Read E042 `change.findings_recorded` or E019 `design.changes_requested`. Record no further effect.

Pre: findings_for_frozen_head

### m35_t17_frozen_2_1

M35-T17. Read E042 `change.findings_recorded` or E019 `design.changes_requested`. Record no further effect.

Pre: design_change_for_governing_spec

### m35_t18_frozen_1_1

M35-T18. Drop the stale pin and submit exact typed changed-head evidence to M32 for controlled divergence publication.

Pre: exact_bound_head_changed_while_frozen

### m35_t19_revising_1_1

M35-T19. Read E187 `repo.pushed`. Record the new head

Pre: exact_bound_ref_and_head

### m35_t20_revising_1_1

M35-T20. Read E043 `change.refrozen`. Pin the head (the same head when the disposition needed no source change)

Pre: verified_head_current_spec_and_no_live_build

### m35_t21_mergeobserved_1_1

M35-T21. The Board delivery controller evaluates the [local protected disposition](m35_protected_disposition.md). G35-11 joins the original GitHub E201 with the original owning Board commit receipt recorded as E161 for the same exact merge intent, current candidate and custody. E161 is read from that ledger under this guard.

Pre: exact_protected_committed_merge_and_candidate_binding

### m35_t22_published_1_1

M35-T22. Read authenticated E201 or an exact subsequent failed-authority finding, or original reconciliation deadline with merge authority still unreadable. retain actual outcome and original custody; open independent reconciliation and hold cleanup

Pre: bound_merge_and_missing_pin_or_verified_mismatch

### m35_t22_frozen_1_1

M35-T22. Read authenticated E201 or an exact subsequent failed-authority finding, or original reconciliation deadline with merge authority still unreadable. retain actual outcome and original custody; open independent reconciliation and hold cleanup

Pre: bound_merge_and_missing_pin_or_verified_mismatch

### m35_t22_revising_1_1

M35-T22. Read authenticated E201 or an exact subsequent failed-authority finding, or original reconciliation deadline with merge authority still unreadable. retain actual outcome and original custody; open independent reconciliation and hold cleanup

Pre: bound_merge_and_missing_pin_or_verified_mismatch

### m35_t22_mergeobserved_1_1

M35-T22. Read authenticated E201 or an exact subsequent failed-authority finding, or original reconciliation deadline with merge authority still unreadable. retain actual outcome and original custody; open independent reconciliation and hold cleanup

Pre: bound_actual_merge_and_protected_authority_fails

### m35_t22_mergeobserved_2_1

M35-T22. Retain the original custody and unknown disposition at exact M14 expiry. Route independently confirmed discrepancies to Board M32 for qualified publication. This row emits no E211.

Pre: exact_disposition_deadline_still_unresolved

### m35_t23_delivered_1_1

M35-T23. Read E206 `cleanup.requested`. retain bound resources and issue a cleanup request to the resource owners

Pre: cleanup_for_exact_verified_delivery

### m35_t36_published_1_1

M35-T36. Read E201 that fails the bound repository/PR join, or cannot be attributed to that identity. retain independently attributable evidence under that observed subject; refuse its use for this worktree

Pre: foreign_or_unattributable_repository_candidate

### m35_t36_frozen_1_1

M35-T36. Read E201 that fails the bound repository/PR join, or cannot be attributed to that identity. retain independently attributable evidence under that observed subject; refuse its use for this worktree

Pre: foreign_or_unattributable_repository_candidate

### m35_t36_revising_1_1

M35-T36. Read E201 that fails the bound repository/PR join, or cannot be attributed to that identity. retain independently attributable evidence under that observed subject; refuse its use for this worktree

Pre: foreign_or_unattributable_repository_candidate

### m35_t36_mergeobserved_1_1

M35-T36. Read E201 that fails the bound repository/PR join, or cannot be attributed to that identity. retain independently attributable evidence under that observed subject; refuse its use for this worktree

Pre: foreign_or_unattributable_repository_candidate

### m35_t36_deliverydisputed_1_1

M35-T36. Read E201 that fails the bound repository/PR join, or cannot be attributed to that identity. retain independently attributable evidence under that observed subject; refuse its use for this worktree

Pre: foreign_or_unattributable_repository_candidate

### m35_t37_deliverydisputed_1_1

M35-T37. Read exact Board custody disposition followed by E206. retain actual merge and divergence history; request only the cleanup authorised by the disposition

Pre: independent_exact_custody_disposition

### m35_t38_deliverydisputed_1_1

M35-T38. Read E206 without applicable G35-11/G35-17 disposition. retain named cleanup hold and original owner; issue no cleanup

Pre: missing_exact_dispute_cleanup_disposition

### m35_t38_mergeobserved_1_1

M35-T38. Read E206 without applicable G35-11/G35-17 disposition. retain named cleanup hold and original owner; issue no cleanup

Pre: merge_disposition_pending

### m35_t39_frozen_1_1

M35-T39. Retain raw GitHub E201 when the actual bound PR identity matches and there is no verified conflict. A known pin or target mismatch follows T22.

Pre: raw_actual_merge_matches_candidate_readback

### m35_t40_releasing_1_1

M35-T40. Read Board E084 `intervention.observed` for the exact qualifying residue, drift or cleanup condition. bind the protected obligation receipt and original custody to current worktree record; expose the exact active duty for Stop evidence if required

Pre: exact_original_cleanup_condition_obligation

### m35_t40_deliverydisputed_1_1

M35-T40. Read Board E084 `intervention.observed` for the exact qualifying residue, drift or cleanup condition. bind the protected obligation receipt and original custody to current worktree record; expose the exact active duty for Stop evidence if required

Pre: exact_original_dispute_condition_obligation

### m35_t24_reserved_1_1

M35-T24. Request M36 cancellation only through the original accepted request authority; M36 publishes authorized E176 for its queue attempt.

Pre: current_case_cancel_return_or_retirement_authorizes_cleanup

### m35_t24_created_1_1

M35-T24. Read E048 `change.cancelled`, E049 `change.returned` or E020 `design.retired`, then E206. request cancellation through M36 only for exact accepted bound requests whose stopping authority allows it. No externally owned request is acted on.

Pre: current_case_cancel_return_or_retirement_authorizes_cleanup

### m35_t24_bound_1_1

M35-T24. Read E048 `change.cancelled`, E049 `change.returned` or E020 `design.retired`, then E206. request cancellation through M36 only for exact accepted bound requests whose stopping authority allows it. No externally owned request is acted on.

Pre: current_case_cancel_return_or_retirement_authorizes_cleanup

### m35_t24_editing_1_1

M35-T24. Read E048 `change.cancelled`, E049 `change.returned` or E020 `design.retired`, then E206. request cancellation through M36 only for exact accepted bound requests whose stopping authority allows it. No externally owned request is acted on.

Pre: current_case_cancel_return_or_retirement_authorizes_cleanup

### m35_t24_verifying_1_1

M35-T24. Read E048 `change.cancelled`, E049 `change.returned` or E020 `design.retired`, then E206. request cancellation through M36 only for exact accepted bound requests whose stopping authority allows it. No externally owned request is acted on.

Pre: current_case_cancel_return_or_retirement_authorizes_cleanup

### m35_t24_published_1_1

M35-T24. Read E048 `change.cancelled`, E049 `change.returned` or E020 `design.retired`, then E206. request cancellation through M36 only for exact accepted bound requests whose stopping authority allows it. No externally owned request is acted on.

Pre: current_case_cancel_return_or_retirement_authorizes_cleanup

### m35_t24_frozen_1_1

M35-T24. Read E048 `change.cancelled`, E049 `change.returned` or E020 `design.retired`, then E206. request cancellation through M36 only for exact accepted bound requests whose stopping authority allows it. No externally owned request is acted on.

Pre: current_case_cancel_return_or_retirement_authorizes_cleanup

### m35_t24_revising_1_1

M35-T24. Read E048 `change.cancelled`, E049 `change.returned` or E020 `design.retired`, then E206. request cancellation through M36 only for exact accepted bound requests whose stopping authority allows it. No externally owned request is acted on.

Pre: current_case_cancel_return_or_retirement_authorizes_cleanup

### m35_t25_releasing_1_1

M35-T25. Read E207 `cleanup.confirmed` (removed). Record the removal receipt; delegated target deletion remains M59

Pre: verified_removal_with_safe_resource_proof

### m35_t26_releasing_1_1

M35-T26. Read E207 (preserved), or any of G35-12 to G35-14 false and explicit preservation proposed. Record the admitted owner/reason and leave contents intact

Pre: named_owner_accepts_preserved_copy

### m35_t27_releasing_1_1

M35-T27. Read any of G35-12 to G35-14 unknown. Record `unknown` and the missing fact

Pre: cleanup_evidence_unknown

### m35_t27_releasing_2_1

M35-T27. Read any of G35-12 to G35-14 unknown. Record `unknown` and the missing fact

Pre: cleanup_evidence_expired

### m35_t28_releasing_1_1

M35-T28. Record the exact M14 E085 `intervention.due` for the bound CompleteCleanup obligation. Keep the pending cleanup and its original custody. The receipt grants no further action.

Pre: cleanup_obligation_due

### m35_t29_bound_1_1

M35-T29. Read E155 `child.started` for a replacement child with declared edit capability on the same case. Rebind the child; binding generation plus one

Pre: exact_replacement_editor_for_case

### m35_t29_editing_1_1

M35-T29. Read E155 `child.started` for a replacement child with declared edit capability on the same case. Rebind the child; binding generation plus one

Pre: exact_replacement_editor_for_case

### m35_t29_verifying_1_1

M35-T29. Read E155 `child.started` for a replacement child with declared edit capability on the same case. Rebind the child; binding generation plus one

Pre: exact_replacement_editor_for_case

### m35_t29_published_1_1

M35-T29. Read E155 `child.started` for a replacement child with declared edit capability on the same case. Rebind the child; binding generation plus one

Pre: exact_replacement_editor_for_case

### m35_t29_frozen_1_1

M35-T29. Read E155 `child.started` for a replacement child with declared edit capability on the same case. Rebind the child; binding generation plus one

Pre: exact_replacement_editor_for_case

### m35_t29_revising_1_1

M35-T29. Read E155 `child.started` for a replacement child with declared edit capability on the same case. Rebind the child; binding generation plus one

Pre: exact_replacement_editor_for_case

### m35_t30_bound_1_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_unresolved

### m35_t30_bound_2_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_closed

### m35_t30_editing_1_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_unresolved

### m35_t30_editing_2_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_closed

### m35_t30_verifying_1_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_unresolved

### m35_t30_verifying_2_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_closed

### m35_t30_published_1_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_unresolved

### m35_t30_published_2_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_closed

### m35_t30_frozen_1_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_unresolved

### m35_t30_frozen_2_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_closed

### m35_t30_revising_1_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_unresolved

### m35_t30_revising_2_1

M35-T30. Read E156 `child.outcome_observed` (interrupted, unresolved), E157 `child.closed`. Custody stays with the case; record that no editing child is bound

Pre: exact_child_closed

### m35_t31_bound_1_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: new_approved_revision_for_case

### m35_t31_bound_2_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: owned_case_blocked

### m35_t31_editing_1_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: new_approved_revision_for_case

### m35_t31_editing_2_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: owned_case_blocked

### m35_t31_verifying_1_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: new_approved_revision_for_case

### m35_t31_verifying_2_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: owned_case_blocked

### m35_t31_published_1_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: new_approved_revision_for_case

### m35_t31_published_2_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: owned_case_blocked

### m35_t31_frozen_1_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: new_approved_revision_for_case

### m35_t31_frozen_2_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: owned_case_blocked

### m35_t31_revising_1_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: new_approved_revision_for_case

### m35_t31_revising_2_1

M35-T31. Read E018 `design.approved` (new revision), E044 `change.blocked`. Update the governing specification pin; record the block

Pre: owned_case_blocked

### m35_t35_reserved_1_1

M35-T35. Read E402 failed/uncertain or creation deadline, without verified absence. Keep original custody, record possibly created resources and their owners, and supply exact cleanup-condition evidence to the Board obligation evaluator.

Pre: creation_uncertain_with_possible_residue

### m35_t35_reserved_2_1

M35-T35. Read E402 failed/uncertain or creation deadline, without verified absence. Keep original custody, record possibly created resources and their owners, and supply exact cleanup-condition evidence to the Board obligation evaluator.

Pre: creation_expired_with_possible_residue

## States

| State | Description |
|---|---|
| Requested | One worktree proposed under the current case |
| Reserved | Board holds exact path and branch under one allocation |
| Created | Git provider confirms the reserved checkout |
| Bound | The worktree, candidate branch and authorized editor belong to one case |
| Editing | Bound source is available for editing |
| Verifying | Exact accepted ix-build requests are tracked |
| Published | The current bound PR or ref is verified |
| Frozen | One approved snapshot and exact PR head are pinned |
| Revising | The prior freeze has a scoped correction or supersession |
| MergeObserved | Original GitHub merge evidence is present while protected decision is pending |
| DeliveryDisputed | Unexpected actual merge keeps custody and withholds release |
| Delivered | Exact authorised delivery has joined GitHub readback and protected Board commit |
| Releasing | The authorised original resources have an owner-led cleanup disposition in progress |
| Released | Exact owner publishes verified removal or settled absence |
| Preserved | Exact verified custodian retains the original contents |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Created | Created | m35_t41_created_1_1 | exact_initial_worktree_bind_compare | |
| MergeObserved | MergeObserved | m35_t40_mergeobserved_1_1 | exact_protected_merge_deadline_obligation | |
| Requested | Reserved | m35_t02_requested_1_1 | atomic_free_path_and_branch_reservation | |
| Requested | Released | m35_t03_requested_1_1 | failed_before_reservation_no_allocation | |
| Reserved | Created | m35_t04_reserved_1_1 | exact_linked_checkout_created | |
| Reserved | Released | m35_t05_reserved_1_1 | creation_failed_and_absence_proved | |
| Reserved | Released | m35_t05_reserved_2_1 | creation_expired_and_absence_proved | |
| Created | Bound | m35_t06_created_1_1 | current_child_and_approved_spec | |
| Bound | Editing | m35_t07_bound_1_1 | current_case_move_matches_worktree | |
| Editing | Verifying | m35_t08_editing_1_1 | owned_request_matches_source_revision | |
| Published | Verifying | m35_t08_published_1_1 | owned_request_matches_source_revision | |
| Revising | Verifying | m35_t08_revising_1_1 | owned_request_matches_source_revision | |
| Verifying | Verifying | m35_t09_verifying_1_1 | owned_further_request_matches_source | |
| Verifying | Verifying | m35_t09_verifying_2_1 | exact_request_admitted | |
| Verifying | Editing | m35_t10editing_verifying_1_1 | exact_accepted_build_receipt_and_all_other_requests_ended_return_editing | |
| Verifying | Published | m35_t10published_verifying_1_1 | exact_accepted_build_receipt_and_all_other_requests_ended_return_published | |
| Verifying | Revising | m35_t10revising_verifying_1_1 | exact_accepted_build_receipt_and_all_other_requests_ended_return_revising | |
| Verifying | Verifying | m35_t11_verifying_1_1 | exact_accepted_build_receipt_and_another_verified_bound_request_remains_live | |
| Editing | Published | m35_t12editing_editing_1_1 | exact_bound_pull_and_head | |
| Editing | Published | m35_t12editing_editing_2_1 | exact_bound_ref_and_head | |
| Verifying | Verifying | m35_t12verifying_verifying_1_1 | exact_bound_pull_and_head | |
| Verifying | Verifying | m35_t12verifying_verifying_2_1 | exact_bound_ref_and_head | |
| Published | Published | m35_t13_published_1_1 | exact_bound_ref_and_head | |
| Published | Published | m35_t14_published_1_1 | current_pull_and_head | |
| Published | Published | m35_t14_published_2_1 | current_pull_and_head | |
| Published | Frozen | m35_t15_published_1_1 | verified_head_current_spec_and_no_live_build | |
| Published | Published | m35_t16_published_1_1 | freeze_requirements_not_proved | |
| Frozen | Revising | m35_t17_frozen_1_1 | findings_for_frozen_head | |
| Frozen | Revising | m35_t17_frozen_2_1 | design_change_for_governing_spec | |
| Frozen | Revising | m35_t18_frozen_1_1 | exact_bound_head_changed_while_frozen | |
| Revising | Revising | m35_t19_revising_1_1 | exact_bound_ref_and_head | |
| Revising | Frozen | m35_t20_revising_1_1 | verified_head_current_spec_and_no_live_build | |
| MergeObserved | Delivered | m35_t21_mergeobserved_1_1 | exact_protected_committed_merge_and_candidate_binding | |
| Published | DeliveryDisputed | m35_t22_published_1_1 | bound_merge_and_missing_pin_or_verified_mismatch | |
| Frozen | DeliveryDisputed | m35_t22_frozen_1_1 | bound_merge_and_missing_pin_or_verified_mismatch | |
| Revising | DeliveryDisputed | m35_t22_revising_1_1 | bound_merge_and_missing_pin_or_verified_mismatch | |
| MergeObserved | DeliveryDisputed | m35_t22_mergeobserved_1_1 | bound_actual_merge_and_protected_authority_fails | |
| MergeObserved | DeliveryDisputed | m35_t22_mergeobserved_2_1 | exact_disposition_deadline_still_unresolved | |
| Delivered | Releasing | m35_t23_delivered_1_1 | cleanup_for_exact_verified_delivery | |
| Published | Published | m35_t36_published_1_1 | foreign_or_unattributable_repository_candidate | |
| Frozen | Frozen | m35_t36_frozen_1_1 | foreign_or_unattributable_repository_candidate | |
| Revising | Revising | m35_t36_revising_1_1 | foreign_or_unattributable_repository_candidate | |
| MergeObserved | MergeObserved | m35_t36_mergeobserved_1_1 | foreign_or_unattributable_repository_candidate | |
| DeliveryDisputed | DeliveryDisputed | m35_t36_deliverydisputed_1_1 | foreign_or_unattributable_repository_candidate | |
| DeliveryDisputed | Releasing | m35_t37_deliverydisputed_1_1 | independent_exact_custody_disposition | |
| DeliveryDisputed | DeliveryDisputed | m35_t38_deliverydisputed_1_1 | missing_exact_dispute_cleanup_disposition | |
| MergeObserved | MergeObserved | m35_t38_mergeobserved_1_1 | merge_disposition_pending | |
| Frozen | MergeObserved | m35_t39_frozen_1_1 | raw_actual_merge_matches_candidate_readback | |
| Releasing | Releasing | m35_t40_releasing_1_1 | exact_original_cleanup_condition_obligation | |
| DeliveryDisputed | DeliveryDisputed | m35_t40_deliverydisputed_1_1 | exact_original_dispute_condition_obligation | |
| Reserved | Releasing | m35_t24_reserved_1_1 | current_case_cancel_return_or_retirement_authorizes_cleanup | |
| Created | Releasing | m35_t24_created_1_1 | current_case_cancel_return_or_retirement_authorizes_cleanup | |
| Bound | Releasing | m35_t24_bound_1_1 | current_case_cancel_return_or_retirement_authorizes_cleanup | |
| Editing | Releasing | m35_t24_editing_1_1 | current_case_cancel_return_or_retirement_authorizes_cleanup | |
| Verifying | Releasing | m35_t24_verifying_1_1 | current_case_cancel_return_or_retirement_authorizes_cleanup | |
| Published | Releasing | m35_t24_published_1_1 | current_case_cancel_return_or_retirement_authorizes_cleanup | |
| Frozen | Releasing | m35_t24_frozen_1_1 | current_case_cancel_return_or_retirement_authorizes_cleanup | |
| Revising | Releasing | m35_t24_revising_1_1 | current_case_cancel_return_or_retirement_authorizes_cleanup | |
| Releasing | Released | m35_t25_releasing_1_1 | verified_removal_with_safe_resource_proof | |
| Releasing | Preserved | m35_t26_releasing_1_1 | named_owner_accepts_preserved_copy | |
| Releasing | Releasing | m35_t27_releasing_1_1 | cleanup_evidence_unknown | |
| Releasing | Releasing | m35_t27_releasing_2_1 | cleanup_evidence_expired | |
| Releasing | Releasing | m35_t28_releasing_1_1 | cleanup_obligation_due | |
| Bound | Bound | m35_t29_bound_1_1 | exact_replacement_editor_for_case | |
| Editing | Editing | m35_t29_editing_1_1 | exact_replacement_editor_for_case | |
| Verifying | Verifying | m35_t29_verifying_1_1 | exact_replacement_editor_for_case | |
| Published | Published | m35_t29_published_1_1 | exact_replacement_editor_for_case | |
| Frozen | Frozen | m35_t29_frozen_1_1 | exact_replacement_editor_for_case | |
| Revising | Revising | m35_t29_revising_1_1 | exact_replacement_editor_for_case | |
| Bound | Bound | m35_t30_bound_1_1 | exact_child_unresolved | |
| Bound | Bound | m35_t30_bound_2_1 | exact_child_closed | |
| Editing | Editing | m35_t30_editing_1_1 | exact_child_unresolved | |
| Editing | Editing | m35_t30_editing_2_1 | exact_child_closed | |
| Verifying | Verifying | m35_t30_verifying_1_1 | exact_child_unresolved | |
| Verifying | Verifying | m35_t30_verifying_2_1 | exact_child_closed | |
| Published | Published | m35_t30_published_1_1 | exact_child_unresolved | |
| Published | Published | m35_t30_published_2_1 | exact_child_closed | |
| Frozen | Frozen | m35_t30_frozen_1_1 | exact_child_unresolved | |
| Frozen | Frozen | m35_t30_frozen_2_1 | exact_child_closed | |
| Revising | Revising | m35_t30_revising_1_1 | exact_child_unresolved | |
| Revising | Revising | m35_t30_revising_2_1 | exact_child_closed | |
| Bound | Bound | m35_t31_bound_1_1 | new_approved_revision_for_case | |
| Bound | Bound | m35_t31_bound_2_1 | owned_case_blocked | |
| Editing | Editing | m35_t31_editing_1_1 | new_approved_revision_for_case | |
| Editing | Editing | m35_t31_editing_2_1 | owned_case_blocked | |
| Verifying | Verifying | m35_t31_verifying_1_1 | new_approved_revision_for_case | |
| Verifying | Verifying | m35_t31_verifying_2_1 | owned_case_blocked | |
| Published | Published | m35_t31_published_1_1 | new_approved_revision_for_case | |
| Published | Published | m35_t31_published_2_1 | owned_case_blocked | |
| Frozen | Frozen | m35_t31_frozen_1_1 | new_approved_revision_for_case | |
| Frozen | Frozen | m35_t31_frozen_2_1 | owned_case_blocked | |
| Revising | Revising | m35_t31_revising_1_1 | new_approved_revision_for_case | |
| Revising | Revising | m35_t31_revising_2_1 | owned_case_blocked | |
| Reserved | Releasing | m35_t35_reserved_1_1 | creation_uncertain_with_possible_residue | |
| Reserved | Releasing | m35_t35_reserved_2_1 | creation_expired_with_possible_residue | |

## Admission and replay

- E400 is admitted at the constructor into Requested. T32–T34 preserve original results at duplicate, stale or terminal ingress. An unrelated E201 is retained only under its own attributable scope.
- The Board delivery controller reads the original E161 recorded by M31's protected compare through the T21 disposition. The state remains MergeObserved while that disposition is pending. Exact independent reconciliation is required before disputed resource cleanup. The controller submits residue evidence to the Board obligation evaluator and consumes exact E084 if required.

- **M35-T01** (none). E400 `worktree.requested`. Principal with assigned worktree-management authority. G35-1, G35-2. Requested. Record the request
- **M35-T32** any. duplicate event ID. any. unchanged. Acknowledge
- **M35-T33** any. stale case revision or binding generation; wrong actor; no row. any. unchanged. Typed refusal
- **M35-T34** Released, Preserved. any event. any. unchanged. Refuse; late evidence is appended as a record only

## Authority and scope

Board admits worktree operations using the exact assignment ID and epoch, role declaration and revision, task-kind declaration and revision, case of that kind and applicable worktree capability. The manager, editing child and independent reviewer are capability bindings in those declarations. Role names alone confer no authority. A replacement child must match the same authorized task-kind/case scope before changing the binding generation. Different, unregistered or unreadable scope cannot reserve, rebind, authorize delivery or release custody.



## Guard evidence catalogue

- **G35-1**. The case is Assigned or later, not terminal, and the event carries its current revision and assignment epoch. Board case controller (M06, M12). No move
- **G35-2**. No other worktree record for this ticket and repository is outside Released or Preserved. Worktree controller's own records. No move
- **G35-3**. The path and the branch name are free in the repository. Local git readback by the controller. No move
- **G35-4**. The working copy is the exact reserved linked checkout on the expected repo/base/branch. Its creation receipt is bound to the compare-and-create attempt. Local git readback and Board compare. No move, with retained reservation; expiry is T05 or T35 depending on proven residue
- **G35-5**. A child reserved or running under the exact assignment has the declared worktree edit capability for this task kind and case (E154, E155). Runtime child controller (M28). No move
- **G35-6**. The governing specification revision is Approved. M02 through Board. No move
- **G35-7**. The request's worktree ID and source revision match this record. ix-build request identity (M36). Event recorded as unbound evidence; no move
- **G35-8**. Every other request bound to this worktree is terminal. ix-build (M36). Stays Verifying
- **G35-9**. The pushed ref is the bound branch of the bound repository. GitHub adapter. Recorded as evidence; no move
- **G35-10**. The PR head equals the recorded head, the PR is not a draft, no bound request is live, and the governing spec revision and assignment remain verified. GitHub adapter; M36; Board and approved design ledger. Refuse the freeze
- **G35-11**. One readback joins the original GitHub E201/provider receipt with the owning Board commit and E161 outbox recorded by M31-T19 and published by the M29 Board decision adapter. Match the exact tenant, immutable repository ID, bound candidate/PR ID, target/base ref and authorized pre-merge base revision, frozen head, case and authorized case revision, assignment epoch, binding generation and merge intent. If E201 omits coordinates, the authorized candidate and original operation receipt supply the exact joins, including merge commit and target readback. Compare current custody and freeze against the protected M31, M06/M48 and worktree ledgers. While the join is unresolved, retain the current phase and hold custody for an exact observed merge.
- **G35-12**. No live process uses the path. Process evidence from the host (M41, M59). Stays Releasing
- **G35-13**. The working tree is clean and nothing is unpushed. Local git readback. Stays Releasing
- **G35-14**. The path is inside the declared worktree root and is not source, a backup or a shared directory. Controller path policy. Stays Releasing
- **G35-15**. A named owner accepts the preserved copy. record of a principal with declared preservation acceptance authority. Stays Releasing
- **G35-16**. E165 comes from the authoritative ix-build result scope and joins its accepted original request ID, owner/source instance, worktree and exact source revision and operation. If admission established placement/attempt, the reported exact attempt and recorded placement must match. A queued terminal outcome follows the same request and declared absence of an execution attempt. If another request's status is unknown, retain Verifying and that request's custody.. M36 accepted/admitted request ledger and ix-build original terminal receipt. reject foreign/unverified result; do not record it as candidate evidence or discard another request
- **G35-17**. Independent Board reconciliation commits a specific authorized cleanup/preservation disposition naming the original E201, disputed custody/occurrence, exact worktree and candidate, case and current protected revision, epoch and binding generation. E206 matches and consumes that authority once. An authorization for ordinary Delivered, another PR or successor generation cannot discharge this hold.. M32 reconciliation and authorized Board case/worktree controller, with protected compare and verified continuation owner. stays DeliveryDisputed with original custody
- **G35-18**. Original E201 authenticates the exact bound repository ID and PR. The frozen head, target, base and protected disposition may still be pending. Known contrary head or target/base data follows T22.. GitHub adapter and frozen binding. retain exact observed fact if attributable; hold cleanup without treating absence of a pending commit as verified mismatch
- **G35-19**. The Board M14 E084 and original protected readback must join the exact obligation and condition, worktree, current case revision and epoch, binding generation, original reservation/merge or cleanup attempt and any applicable recorded ordinal. Match the residue, drift, cleanup or pending-merge evidence and named custody owner. An unreadable or mismatched join retains original custody and names the missing evidence.

## Operating clocks

- **Creation**. Board worktree controller. D-077: declare a positive finite duration in the repository's revisioned controller policy before reserving; existing dev-team manual workflow gives no managed default. A missing bound refuses admission. The expiry carries its attempt and results in E402 (failed) only with proved no residue, otherwise T35.
- **Cleanup due**. Board (M14). Consume exact persisted M14 deadline. E085 `intervention.due` for CompleteCleanup is a reminder and keeps custody. Missing clocks are traced to the obligation owner and do not authorize deletion.
- **Merge disposition due**. Board (M14). Persist a finite deadline from the governing delivery declaration. At expiry, retained original E201 and still-unknown disposition enter T22 for independent reconciliation; no cleanup follows from expiry.

The published E084 wire v1 consumer agreement covers T40 in MergeObserved, Releasing and DeliveryDisputed. It grants receipt intake for the exact M14 condition while preserving original custody. [FR-1546 at dev-team b3e63c4](https://github.com/agent-ix/dev-team/blob/b3e63c4de1d07c475169e5397d1850701bbae14c/spec/functional/FR-1546-factory-event-catalogue.md#L393) · [E084](https://github.com/agent-ix/dev-team/blob/b3e63c4de1d07c475169e5397d1850701bbae14c/spec/events/E084.md#L13)

Both due rows compare Board M14's E085 with the original E084 and persisted obligation, exact worktree/case binding, condition, deadline identity and any applicable original ordinal. Resolve those coordinates from the owning record where the wire omits them. Readback and replay preserve the existing condition and custody. A foreign or superseded obligation, ordinal, deadline or cleanup scope leaves the record unchanged. Only M14 owns the deadline and any subsequent attempt admission. The published E085 consumer agreement covers the T22 and T28 due rows. [FR-1546 at dev-team 919d0f8](https://github.com/agent-ix/dev-team/blob/919d0f82e771aa68f10a07e1d57b2243748cc8fe/spec/functional/FR-1546-factory-event-catalogue.md#L394)

## Decision and compatibility notes



## Protected operating records

For a replacement editing child, T29's original Board compare independently commits the changed binding generation and its new stable E184. A later E184 is readback of the existing commit. Wrong child, stale epoch or precommit receipt cannot move custody.

E206 wire v1, published in dev-team #150 at `8d1e7717`, records the original cleanup request. Match the published issuer arm, exact case revision, original operation, worktree and ordered resources and exclusions. The issuer is either the declared case role with cleanup-request authority or the Board release authority with the original protected causal record of the exact M06/M49 release. Other publishers cannot substitute for either authorization. The ordered resources and exclusions retain their original identities and constraints. E048, E049 and E020 are causal authorization readbacks only; they do not substitute for qualified E206. An ordinary cleanup request cannot discharge disputed custody without G35-17.

E207 is resource-owner evidence under the ordered projection published in dev-team #150 at `8d1e7717`, with each item attributed to its original owner and position. Empty, partial, mixed without fully accounted ownership, excluded, foreign or unreadable dispositions cannot settle the exact M14 CompleteCleanup condition. M14 reads a complete terminal disposition only when it covers the original obligation, worktree generation, all required resources, preserved owners and exclusions. The owner settles or transfers the persisted deadline explicitly. This does not supply M12 fencing/custody or M13 capacity-headroom proof.

An authenticated E201 for the bound candidate can lead M14 to arm the original pending-merge condition. A raw E161 never cancels that clock. M14 accepts only the original G35-11-qualified protected merge disposition or separately authorized successor with verified original settlement. At expiry T22 preserves evidence and cleanup hold.

D-071 recorded Board operational custody. SWM-1596 specifically resolves the specification-placement half to dev-team. Publish this machine once under dev-team and retain the single Board record/controller. Board validation, approval and provider ownership remain separately controlled. No local Git title, branch name or tool transcript can establish the case relation. D-077 leaves new policy values owner-controlled and supplies no guessed default.

## Actor authority

- **authorized_case_owner** Authorized case owner. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **authorized_design_owner** Authorized design owner. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_after_verified_editor_or_managed_submission** Board after verified authorized editor or managed submission. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_deadline_evaluator** Board deadline evaluator. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_delivery_controller** Board delivery controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_obligation_evaluator** Board obligation evaluator. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_review_authority** Board review authority. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **case_authorized_worktree_manager** Principal with assigned worktree-management authority. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **case_authorized_worktree_manager_through_board** Worktree-management authority through Board. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **design_reviewer** Design reviewer. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **git_hub_adapter** GitHub adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **ix_build_local_scheduler** ix-build local scheduler. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **ix_build_requester_queue** ix-build requester/queue. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **ix_build_result_authority** ix-build result authority. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **native_dispatcher** Native dispatcher. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **native_observer** Native observer. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **owning_source_adapter** Owning source adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **resource_owners** Resource owners. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_child_controller** Runtime child controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **source_clock** Source clock. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **worktree_controller** Worktree controller. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.

## Qualification and migration

- **Competing worktree requests for one ticket/repository**. One reservation owns the key. A later copy must obtain a new matching slot and cannot reuse a preserved unretired path.
- **Create call times out after Git may have created branch or checkout**. Reservation survives into Releasing with residue; no second creation or cleanup without readback.
- **Another actor or child generation pushes a mismatched ref**. Preserve evidence without authorizing freeze or transferring custody. Newly verified head ends any old freeze.
- **Authentic same-head E201 belongs to a foreign PR, repository or target**. A foreign PR or repository follows T36 and leaves the worktree unchanged. A proven actual merge of the bound PR to a wrong target follows T22. Neither can authorize T23.
- **Matching merge receipt arrives before E161**. T39 enters MergeObserved and keeps original custody. T21 requires a separate joined current Board disposition.
- **Authentic bound merge arrives with no legal pin, then an ordinary matching E206**. T22 records the actual effect under dispute; T38 refuses E206 and retains custody. T37 requires independent exact disposition and a matching request.
- **Genuine ix-build terminal report belongs to a different accepted request or source revision**. Neither T10 nor T11 records it against the candidate. Preserve the original live request until its own qualified result.
- **Dirty, unpushed or live checkout**. Preserve when the exact owner accepts; otherwise retain cleanup obligation and both original and recovered evidence.

## Verification

Run FSL 0.4.0 using the [structural prove inputs](formal/prove.json) and the [authority and adverse boundary inputs](formal/delivery-boundary/prove.json). They check finite reachability, possible terminal paths and the named safety conditions. The [owning projection proof](formal/owner-projections/prove.json) checks precommit E184 rejection, separate M06 start, partial versus settled owner disposition, and retention of the original M66 proposal. Provider and native qualification require independent evidence.
