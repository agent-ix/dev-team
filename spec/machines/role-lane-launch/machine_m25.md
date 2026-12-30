---
id: M25
title: "M25 Role lane and launch"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-runtime/runtime_idle_native_binding
  - type: consumes
    target: ix://agent-ix/ix-runtime/runtime_idle_admission
  - type: references
    target: ix://agent-ix/dev-team/subject_m25
  - type: consumes
    target: ix://agent-ix/ix-relay/E112
  - type: consumes
    target: ix://agent-ix/ix-relay/E113
  - type: consumes
    target: ix://agent-ix/ix-relay/E116
  - type: consumes
    target: ix://agent-ix/ix-relay/E117
  - type: consumes
    target: ix://agent-ix/ix-relay/E118
  - type: consumes
    target: ix://agent-ix/dev-team/E141
  - type: consumes
    target: ix://agent-ix/ix-runtime/E142
  - type: consumes
    target: ix://agent-ix/ix-runtime/E143
  - type: consumes
    target: ix://agent-ix/ix-runtime/E144
  - type: consumes
    target: ix://agent-ix/ix-runtime/E145
  - type: consumes
    target: ix://agent-ix/dev-team/E380
  - type: consumes
    target: ix://agent-ix/dev-team/E381
  - type: consumes
    target: ix://agent-ix/dev-team/E382
  - type: consumes
    target: ix://agent-ix/ix-runtime/E384
  - type: consumes
    target: ix://agent-ix/ix-runtime/E386
  - type: consumes
    target: ix://agent-ix/dev-team/m25_cancellation
  - type: consumes
    target: ix://agent-ix/dev-team/m25_cleanup_request
  - type: consumes
    target: ix://agent-ix/dev-team/m25_existing_activation_readback
  - type: consumes
    target: ix://agent-ix/dev-team/m25_existing_attach_admission
  - type: consumes
    target: ix://agent-ix/dev-team/m25_existing_attach_readback
  - type: consumes
    target: ix://agent-ix/dev-team/m25_existing_binding_readback
  - type: consumes
    target: ix://agent-ix/dev-team/m25_launch_home_prepared
  - type: consumes
    target: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
  - type: raises
    target: ix://agent-ix/dev-team/E381
operating_contract:
  owner: ix://agent-ix/dev-team/FR-1577
  subject: ix://agent-ix/dev-team/subject_m25
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Declared
  terminal_states: ["Active","Cleaned"]
  actors:
    - id: authorized_launcher
      authority: ix://agent-ix/dev-team/FR-1577
    - id: authorized_operator
      authority: ix://agent-ix/dev-team/FR-1577
    - id: genuine_session_start
      authority: ix://agent-ix/dev-team/FR-1577
    - id: local_watcher
      authority: ix://agent-ix/dev-team/FR-1577
    - id: m26_and_designated_hosted_adapter
      authority: ix://agent-ix/ix-runtime/M26
    - id: m26_and_designated_local_launcher_adapter
      authority: ix://agent-ix/ix-runtime/M26
    - id: native_adapter
      authority: ix://agent-ix/dev-team/FR-1577
    - id: role_lane_launcher
      authority: ix://agent-ix/dev-team/FR-1577
    - id: role_launcher
      authority: ix://agent-ix/dev-team/FR-1577
    - id: runtime
      authority: ix://agent-ix/dev-team/FR-1577
    - id: runtime_authority
      authority: ix://agent-ix/ix-runtime/M26
    - id: runtime_m26
      authority: ix://agent-ix/ix-runtime/M26
    - id: runtime_m26_m27
      authority: ix://agent-ix/ix-runtime/M26
    - id: runtime_m27
      authority: ix://agent-ix/ix-runtime/M27
    - id: runtime_or_designated_launcher
      authority: ix://agent-ix/ix-runtime/M26
    - id: runtime_owner_read
      authority: ix://agent-ix/ix-runtime/M26
  transitions:
    - id: m25_t34_detected_1_1
      operation: m25_t34_detected_1_1
      event: ix://agent-ix/ix-runtime/runtime_idle_native_binding
      actor: runtime_m26
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t35_verified_1_1
      operation: m25_t35_verified_1_1
      event: ix://agent-ix/ix-runtime/E145
      actor: runtime_m26
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t32_prepared_1_1
      operation: m25_t32_prepared_1_1
      event: ix://agent-ix/ix-runtime/runtime_idle_admission
      actor: runtime_m26
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-6"]
      emitted_events: []
    - id: m25_t33_validating_1_1
      operation: m25_t33_validating_1_1
      event: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
      actor: m26_and_designated_local_launcher_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t33_validating_2_1
      operation: m25_t33_validating_2_1
      event: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
      actor: m26_and_designated_hosted_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t03_declared_1_1
      operation: m25_t03_declared_1_1
      event: ix://agent-ix/dev-team/m25_launch_home_prepared
      actor: role_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-1"]
      emitted_events: []
    - id: m25_t04_declared_1_1
      operation: m25_t04_declared_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t05_prepared_1_1
      operation: m25_t05_prepared_1_1
      event: ix://agent-ix/dev-team/E141
      actor: role_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t06_validating_1_1
      operation: m25_t06_validating_1_1
      event: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
      actor: m26_and_designated_local_launcher_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t06_validating_2_1
      operation: m25_t06_validating_2_1
      event: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
      actor: m26_and_designated_hosted_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t28_prepared_1_1
      operation: m25_t28_prepared_1_1
      event: ix://agent-ix/dev-team/m25_existing_attach_admission
      actor: runtime_owner_read
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-3"]
      emitted_events: []
    - id: m25_t29_validating_1_1
      operation: m25_t29_validating_1_1
      event: ix://agent-ix/dev-team/m25_existing_attach_readback
      actor: native_adapter
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-3"]
      emitted_events: []
    - id: m25_t30_detected_1_1
      operation: m25_t30_detected_1_1
      event: ix://agent-ix/dev-team/m25_existing_binding_readback
      actor: runtime_m26
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-3"]
      emitted_events: []
    - id: m25_t31_verified_1_1
      operation: m25_t31_verified_1_1
      event: ix://agent-ix/dev-team/m25_existing_activation_readback
      actor: runtime_m26_m27
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-3"]
      emitted_events: []
    - id: m25_t27_validating_1_1
      operation: m25_t27_validating_1_1
      event: ix://agent-ix/ix-runtime/E142
      actor: runtime_m26
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t27_validating_2_1
      operation: m25_t27_validating_2_1
      event: ix://agent-ix/ix-runtime/E143
      actor: runtime_or_designated_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t07_validating_1_1
      operation: m25_t07_validating_1_1
      event: ix://agent-ix/ix-runtime/E386
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t08_validating_1_1
      operation: m25_t08_validating_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t09_starting_1_1
      operation: m25_t09_starting_1_1
      event: ix://agent-ix/ix-relay/E112
      actor: genuine_session_start
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t10_starting_1_1
      operation: m25_t10_starting_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t11_detected_1_1
      operation: m25_t11_detected_1_1
      event: ix://agent-ix/ix-runtime/E144
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t12_detected_1_1
      operation: m25_t12_detected_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t13_bound_1_1
      operation: m25_t13_bound_1_1
      event: ix://agent-ix/ix-relay/E113
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t14_bound_1_1
      operation: m25_t14_bound_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t15_verified_1_1
      operation: m25_t15_verified_1_1
      event: ix://agent-ix/ix-runtime/E145
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t16_verified_1_1
      operation: m25_t16_verified_1_1
      event: ix://agent-ix/ix-runtime/E386
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t17_starting_1_1
      operation: m25_t17_starting_1_1
      event: ix://agent-ix/ix-relay/E116
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t17_starting_2_1
      operation: m25_t17_starting_2_1
      event: ix://agent-ix/ix-relay/E118
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t17_detected_1_1
      operation: m25_t17_detected_1_1
      event: ix://agent-ix/ix-relay/E116
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t17_detected_2_1
      operation: m25_t17_detected_2_1
      event: ix://agent-ix/ix-relay/E118
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t17_bound_1_1
      operation: m25_t17_bound_1_1
      event: ix://agent-ix/ix-relay/E116
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t17_bound_2_1
      operation: m25_t17_bound_2_1
      event: ix://agent-ix/ix-relay/E118
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t17_verified_1_1
      operation: m25_t17_verified_1_1
      event: ix://agent-ix/ix-relay/E116
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t17_verified_2_1
      operation: m25_t17_verified_2_1
      event: ix://agent-ix/ix-relay/E118
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t18_starting_1_1
      operation: m25_t18_starting_1_1
      event: ix://agent-ix/ix-relay/E117
      actor: local_watcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-3"]
      emitted_events: []
    - id: m25_t18_detected_1_1
      operation: m25_t18_detected_1_1
      event: ix://agent-ix/ix-relay/E117
      actor: local_watcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-3"]
      emitted_events: []
    - id: m25_t19_failed_1_1
      operation: m25_t19_failed_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t19_failed_2_1
      operation: m25_t19_failed_2_1
      event: ix://agent-ix/dev-team/m25_cleanup_request
      actor: authorized_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t20_cleaning_1_1
      operation: m25_t20_cleaning_1_1
      event: ix://agent-ix/dev-team/E382
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t21_cleaning_1_1
      operation: m25_t21_cleaning_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t22_declared_1_1
      operation: m25_t22_declared_1_1
      event: ix://agent-ix/dev-team/m25_cancellation
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t22_prepared_1_1
      operation: m25_t22_prepared_1_1
      event: ix://agent-ix/dev-team/m25_cancellation
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t22_validating_1_1
      operation: m25_t22_validating_1_1
      event: ix://agent-ix/dev-team/m25_cancellation
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t22_validating_2_1
      operation: m25_t22_validating_2_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t23_starting_1_1
      operation: m25_t23_starting_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t23_detected_1_1
      operation: m25_t23_detected_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t23_bound_1_1
      operation: m25_t23_bound_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t23_verified_1_1
      operation: m25_t23_verified_1_1
      event: ix://agent-ix/ix-runtime/E384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/E381"]
    - id: m25_t25_prepared_1_1
      operation: m25_t25_prepared_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t25_validating_1_1
      operation: m25_t25_validating_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t25_detected_1_1
      operation: m25_t25_detected_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t25_verified_1_1
      operation: m25_t25_verified_1_1
      event: ix://agent-ix/dev-team/E381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
  guards:
    - clause: exact_idle_native_binding
      evidence:
        - fact: ix://agent-ix/ix-runtime/runtime_idle_admission
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/runtime_idle_native_binding
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: exact_idle_activation_and_spent_start
      evidence:
        - fact: ix://agent-ix/ix-runtime/runtime_idle_native_binding
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E145
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E152
          authority: ix://agent-ix/ix-runtime/M27
      on_unknown: wait-for-evidence
    - clause: verified_idle_scope_and_exact_infrastructure_authority
      evidence:
        - fact: ix://agent-ix/ix-runtime/runtime_idle_admission
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E152
          authority: ix://agent-ix/ix-runtime/M27
      on_unknown: refuse
    - clause: idle_scope_and_single_matching_start_claim
      evidence:
        - fact: ix://agent-ix/ix-runtime/runtime_idle_admission
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E152
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/ix-runtime/E143
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
          authority: ix://agent-ix/ix-runtime/M33
      on_unknown: wait-for-evidence
    - clause: activation_grant_refusal_matches
      evidence:
        - fact: ix://agent-ix/ix-runtime/E386
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: active_grant_and_program_match
      evidence:
        - fact: ix://agent-ix/ix-runtime/E145
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: allocated_native_session_and_exact_prepared_home
      evidence:
        - fact: ix://agent-ix/ix-runtime/E143
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: authorized_possible_start_cancellation
      evidence:
        - fact: ix://agent-ix/ix-runtime/E384
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: binding_failure_matches
      evidence:
        - fact: ix://agent-ix/dev-team/E381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: cleanup_proof_unavailable
      evidence:
        - fact: ix://agent-ix/dev-team/E381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: detection_deadline_matches
      evidence:
        - fact: ix://agent-ix/dev-team/E381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: different_current_session_took_address
      evidence:
        - fact: ix://agent-ix/ix-relay/E116
          authority: ix://agent-ix/dev-team/FR-1577
        - fact: ix://agent-ix/ix-relay/E118
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: e152_and_single_matching_hosted_start_claim
      evidence:
        - fact: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E152
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/ix-runtime/E142
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E143
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: e152_and_single_matching_local_start_claim
      evidence:
        - fact: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E152
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/ix-runtime/E142
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E143
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: every_residue_disposition_verified
      evidence:
        - fact: ix://agent-ix/dev-team/E382
          authority: ix://agent-ix/dev-team/FR-1577
        - fact: ix://agent-ix/ix-runtime/E387
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/ix-relay/E119
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: reconcile
    - clause: exact_bound_native_generation_cancellation
      evidence:
        - fact: ix://agent-ix/ix-runtime/E384
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: exact_bound_native_session_cleanup_request
      evidence:
        - fact: ix://agent-ix/ix-runtime/E384
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: reconcile
    - clause: exact_current_existing_owner_no_seat_or_start
      evidence:
        - fact: ix://agent-ix/dev-team/m25_existing_attach_admission
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E145
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E144
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: exact_current_original_binding
      evidence:
        - fact: ix://agent-ix/dev-team/m25_existing_binding_readback
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E144
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: exact_original_active_authority_and_native_pins
      evidence:
        - fact: ix://agent-ix/dev-team/m25_existing_activation_readback
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-runtime/E145
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-relay/E113
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: wait-for-evidence
    - clause: exact_original_role_launch_cancellation
      evidence:
        - fact: ix://agent-ix/dev-team/m25_cancellation
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: exact_start_claim_and_genuine_new_session_start
      evidence:
        - fact: ix://agent-ix/ix-relay/E112
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: failure_matches_phase_attempt_and_deadline
      evidence:
        - fact: ix://agent-ix/dev-team/E381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: generated_home_verified_without_native_session
      evidence:
        - fact: ix://agent-ix/dev-team/m25_launch_home_prepared
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: wait-for-evidence
    - clause: grant_refusal_matches_reservation
      evidence:
        - fact: ix://agent-ix/ix-runtime/E386
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: native_pins_and_registration_match
      evidence:
        - fact: ix://agent-ix/ix-relay/E113
          authority: ix://agent-ix/dev-team/FR-1577
        - fact: ix://agent-ix/ix-runtime/E144
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: original_role_launch_cleanup_request
      evidence:
        - fact: ix://agent-ix/dev-team/m25_cleanup_request
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: reconcile
    - clause: preparation_failure_matches
      evidence:
        - fact: ix://agent-ix/dev-team/E381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: prepared_hooks_pins_and_program_match
      evidence:
        - fact: ix://agent-ix/dev-team/E141
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: reserved_seat_matches_original_e141
      evidence:
        - fact: ix://agent-ix/ix-runtime/E142
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: same_generation_relink_verified
      evidence:
        - fact: ix://agent-ix/ix-relay/E117
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: same_original_thread_already_running
      evidence:
        - fact: ix://agent-ix/dev-team/m25_existing_attach_readback
          authority: ix://agent-ix/dev-team/FR-1577
        - fact: ix://agent-ix/ix-runtime/E145
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: validation_failure_matches
      evidence:
        - fact: ix://agent-ix/dev-team/E381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: verification_failure_matches
      evidence:
        - fact: ix://agent-ix/dev-team/E381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: verified_session_generation_and_seat
      evidence:
        - fact: ix://agent-ix/ix-runtime/E144
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
  clocks:
    - id: preparation
      authority: ix://agent-ix/dev-team/FR-1577
      starts_on: ix://agent-ix/dev-team/E380
      expires_as: ix://agent-ix/dev-team/E381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: ["ix://agent-ix/dev-team/m25_launch_home_prepared"]
    - id: native_detection
      authority: ix://agent-ix/dev-team/FR-1577
      starts_on: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
      expires_as: ix://agent-ix/dev-team/E381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: []
    - id: verification
      authority: ix://agent-ix/dev-team/FR-1577
      starts_on: ix://agent-ix/ix-runtime/E144
      expires_as: ix://agent-ix/dev-team/E381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: []
    - id: attach_verification
      authority: ix://agent-ix/dev-team/FR-1577
      starts_on: ix://agent-ix/dev-team/m25_existing_binding_readback
      expires_as: ix://agent-ix/dev-team/E381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: []
    - id: idle_verification
      authority: ix://agent-ix/dev-team/FR-1577
      starts_on: ix://agent-ix/ix-runtime/runtime_idle_native_binding
      expires_as: ix://agent-ix/dev-team/E381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: ["ix://agent-ix/ix-relay/E113"]
---
# [M25] M25 Role lane and launch

Normative transition model for SWM-1577. Accept generated homes only with the declared role, allowed hooks, separate sessions directory, exact provider pins and verified upgrade provenance. Prepared does not require a native session.

The [acceptance contract](FR-1577.md) binds the scoped authority and the [protected subject](subject_m25.md) defines the instance identity. FR-020 revision `aba3ce767b18eb268c1bbbb18876d9297d0da7a9` provides the operating contract. Public E-number kinds use the SWM-1546 catalogue namespace. Final catalogue approval and owner codec verification remain prerequisites for operational qualification.

## Properties

Each guard field projects the named condition from authenticated, versioned evidence in a single eligible cut. A missing or contradictory fact is unknown under the guard binding. It cannot be supplied by role text or by default. These Boolean projections do not create independent controller authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| condition_exact_idle_native_binding | Boolean | 0..1 | |
| condition_exact_idle_activation_and_spent_start | Boolean | 0..1 | |
| condition_verified_idle_scope_and_exact_infrastructure_authority | Boolean | 0..1 | |
| condition_idle_scope_and_single_matching_start_claim | Boolean | 0..1 | |
| condition_activation_grant_refusal_matches | Boolean | 0..1 | |
| condition_active_grant_and_program_match | Boolean | 0..1 | |
| condition_allocated_native_session_and_exact_prepared_home | Boolean | 0..1 | |
| condition_authorized_possible_start_cancellation | Boolean | 0..1 | |
| condition_binding_failure_matches | Boolean | 0..1 | |
| condition_cleanup_proof_unavailable | Boolean | 0..1 | |
| condition_detection_deadline_matches | Boolean | 0..1 | |
| condition_different_current_session_took_address | Boolean | 0..1 | |
| condition_e152_and_single_matching_hosted_start_claim | Boolean | 0..1 | |
| condition_e152_and_single_matching_local_start_claim | Boolean | 0..1 | |
| condition_every_residue_disposition_verified | Boolean | 0..1 | |
| condition_exact_bound_native_generation_cancellation | Boolean | 0..1 | |
| condition_exact_bound_native_session_cleanup_request | Boolean | 0..1 | |
| condition_exact_current_existing_owner_no_seat_or_start | Boolean | 0..1 | |
| condition_exact_current_original_binding | Boolean | 0..1 | |
| condition_exact_original_active_authority_and_native_pins | Boolean | 0..1 | |
| condition_exact_original_role_launch_cancellation | Boolean | 0..1 | |
| condition_exact_start_claim_and_genuine_new_session_start | Boolean | 0..1 | |
| condition_failure_matches_phase_attempt_and_deadline | Boolean | 0..1 | |
| condition_generated_home_verified_without_native_session | Boolean | 0..1 | |
| condition_grant_refusal_matches_reservation | Boolean | 0..1 | |
| condition_native_pins_and_registration_match | Boolean | 0..1 | |
| condition_original_role_launch_cleanup_request | Boolean | 0..1 | |
| condition_preparation_failure_matches | Boolean | 0..1 | |
| condition_prepared_hooks_pins_and_program_match | Boolean | 0..1 | |
| condition_reserved_seat_matches_original_e141 | Boolean | 0..1 | |
| condition_same_generation_relink_verified | Boolean | 0..1 | |
| condition_same_original_thread_already_running | Boolean | 0..1 | |
| condition_validation_failure_matches | Boolean | 0..1 | |
| condition_verification_failure_matches | Boolean | 0..1 | |
| condition_verified_session_generation_and_seat | Boolean | 0..1 | |

## Invariants

### exact_idle_native_binding

The original M26 lane-only binding follows the authenticated startup of this exact idle admission and M33 claim. Its lane, program, role declaration, session and provider generations, native identity and placement match the original detected process and current absence evidence. Assigned E144, a foreign generation or an unreadable binding cannot satisfy this guard.

```filament
self.condition_exact_idle_native_binding = true
```

### exact_idle_activation_and_spent_start

The original E145 identifies this verified native generation, exact protected idle binding, original M33 start claim, and M27's matching one-use infrastructure grant recorded as spent. M27's resource grant remains outside general Active execution. Current Board readback still verifies case and assignment absence.

```filament
self.condition_exact_idle_activation_and_spent_start = true
```

### verified_idle_scope_and_exact_infrastructure_authority

G25-14. M26 authenticates the explicit idle admission for this exact program, lane, selected role declaration and revision, target native generation and provider placement. Current Board readback verifies absence of assignment and case. The existing M27 one-use infrastructure grant is for this exact start and confers no case authority.

```filament
self.condition_verified_idle_scope_and_exact_infrastructure_authority = true
```

### idle_scope_and_single_matching_start_claim

G25-4 and G25-14. Match the idle admission, current protected absence evidence, E143 preparation and E152 lane/resource-only start grant to the same M33 claim, native generation and designated adapter. Assigned scope cannot satisfy this guard.

```filament
self.condition_idle_scope_and_single_matching_start_claim = true
```

### activation_grant_refusal_matches

Verified condition for M25-T16.

```filament
self.condition_activation_grant_refusal_matches = true
```

### active_grant_and_program_match

Verified condition for assigned M25-T15. G25-8, exact assigned scope and a newly started provider.

```filament
self.condition_active_grant_and_program_match = true
```

### allocated_native_session_and_exact_prepared_home

Verified condition for M25-T27. G25-11.

```filament
self.condition_allocated_native_session_and_exact_prepared_home = true
```

### authorized_possible_start_cancellation

Verified condition for M25-T23. authorized.

```filament
self.condition_authorized_possible_start_cancellation = true
```

### binding_failure_matches

Verified condition for M25-T12.

```filament
self.condition_binding_failure_matches = true
```

### cleanup_proof_unavailable

Verified condition for M25-T21. exact original attempt and residue.

```filament
self.condition_cleanup_proof_unavailable = true
```

### detection_deadline_matches

Verified condition for M25-T10.

```filament
self.condition_detection_deadline_matches = true
```

### different_current_session_took_address

Verified condition for M25-T17.

```filament
self.condition_different_current_session_took_address = true
```

### e152_and_single_matching_hosted_start_claim

Verified assigned-scope condition for M25-T06. G25-4 with exact E141/E142 and role, task kind and case tuple. Idle scope cannot satisfy this guard.

```filament
self.condition_e152_and_single_matching_hosted_start_claim = true
```

### e152_and_single_matching_local_start_claim

Verified assigned-scope condition for M25-T06. G25-4 with exact E141/E142 and role, task kind and case tuple. Idle scope cannot satisfy this guard.

```filament
self.condition_e152_and_single_matching_local_start_claim = true
```

### every_residue_disposition_verified

Verified condition for M25-T20. G25-10.

```filament
self.condition_every_residue_disposition_verified = true
```

### exact_bound_native_generation_cancellation

Verified condition for M25-T22. authorized against the original launch and any current native generation.

```filament
self.condition_exact_bound_native_generation_cancellation = true
```

### exact_bound_native_session_cleanup_request

Verified condition for M25-T19. G25-9.

```filament
self.condition_exact_bound_native_session_cleanup_request = true
```

### exact_current_existing_owner_no_seat_or_start

Verified condition for M25-T28. G25-3, G25-12 and mode `resume`.

```filament
self.condition_exact_current_existing_owner_no_seat_or_start = true
```

### exact_current_original_binding

Verified condition for M25-T30. G25-6 and G25-13; exact original M26 binding.

```filament
self.condition_exact_current_original_binding = true
```

### exact_original_active_authority_and_native_pins

Verified condition for M25-T31. G25-7, G25-8 and G25-13 on the current Running/Attached and Active cut.

```filament
self.condition_exact_original_active_authority_and_native_pins = true
```

### exact_original_role_launch_cancellation

Verified condition for M25-T22. authorized against the original launch and any current native generation.

```filament
self.condition_exact_original_role_launch_cancellation = true
```

### exact_start_claim_and_genuine_new_session_start

Verified condition for M25-T09. G25-5.

```filament
self.condition_exact_start_claim_and_genuine_new_session_start = true
```

### failure_matches_phase_attempt_and_deadline

Verified condition for M25-T25. phase, attempt and deadline revision match.

```filament
self.condition_failure_matches_phase_attempt_and_deadline = true
```

### generated_home_verified_without_native_session

Verified condition for M25-T03. G25-2.

```filament
self.condition_generated_home_verified_without_native_session = true
```

### grant_refusal_matches_reservation

Verified condition for M25-T07.

```filament
self.condition_grant_refusal_matches_reservation = true
```

### native_pins_and_registration_match

Verified condition for M25-T13. G25-7.

```filament
self.condition_native_pins_and_registration_match = true
```

### original_role_launch_cleanup_request

Verified condition for M25-T19. G25-9.

```filament
self.condition_original_role_launch_cleanup_request = true
```

### preparation_failure_matches

Verified condition for M25-T04.

```filament
self.condition_preparation_failure_matches = true
```

### prepared_hooks_pins_and_program_match

Verified condition for M25-T05. G25-3 and requested path needs a new provider start.

```filament
self.condition_prepared_hooks_pins_and_program_match = true
```

### reserved_seat_matches_original_e141

M26 authenticates the original E142 producer receipt and M27 owns the reserved seat record. The receipt joins original E380/E141 and exact declared role, lane, case revision, task kind and native provider scope.

Verified condition for M25-T27. G25-11.

```filament
self.condition_reserved_seat_matches_original_e141 = true
```

### same_generation_relink_verified

Verified condition for M25-T18. exact same provider session and generation, exact new pane with unchanged process ownership.

```filament
self.condition_same_generation_relink_verified = true
```

### same_original_thread_already_running

Verified condition for M25-T29. G25-13.

```filament
self.condition_same_original_thread_already_running = true
```

### validation_failure_matches

Verified condition for M25-T08.

```filament
self.condition_validation_failure_matches = true
```

### verification_failure_matches

Verified condition for M25-T14.

```filament
self.condition_verification_failure_matches = true
```

### verified_session_generation_and_seat

Verified condition for assigned M25-T11. G25-6, exact assigned E144 and a newly started provider.

```filament
self.condition_verified_session_generation_and_seat = true
```

## Operations

### m25_t34_detected_1_1

M25-T34. Read the original committed M26 lane-only binding and retain its receipt once. This projects the detected idle session into Bound without E144 or a synthetic assignment. Duplicates report the original receipt and cannot bind the session again.

Pre: exact_idle_native_binding

### m25_t35_verified_1_1

M25-T35. After T13 verifies the original E113, launcher pins and native identity, project the original matching E145 into launcher Active for the idle session. M27's startup claim is spent. This phase conveys no case or assignment authority and no second start. An early E145 can be read back once verification is current; it cannot skip verification.

Pre: exact_idle_activation_and_spent_start

### m25_t03_declared_1_1

M25-T03. Read local `LaunchHomePrepared` readback. record generated home, hooks, pins and sessions directory under RoleLaunch only; no NativeSession or generation exists by implication

Pre: generated_home_verified_without_native_session

### m25_t04_declared_1_1

M25-T04. Read E381 `launch.failed` (stage `prepare`). Record no further effect.

Pre: preparation_failure_matches

### m25_t05_prepared_1_1

M25-T05. Read E141 `seat.requested` for the exact protected role, task kind and case of that kind. Ask M26 to admit the assigned session and M27 to reserve the seat on that same assignment cut.

Pre: prepared_hooks_pins_and_program_match

### m25_t32_prepared_1_1

M25-T32. Consume Runtime's idle admission and preserve its lane-only scope and start authority. Proceed through T33 with the same protected M33 single-use claim. This operation creates no assignment or case-action authority.

Pre: verified_idle_scope_and_exact_infrastructure_authority

### m25_t33_validating_1_1

M25-T33. The designated local adapter spends the exact one-use M33 claim from the existing M27 idle start grant. Current case and assignment absence are rechecked before invocation.

Pre: idle_scope_and_single_matching_start_claim

### m25_t33_validating_2_1

M25-T33. The designated hosted adapter spends the exact one-use M33 claim from the existing M27 idle start grant. Current case and assignment absence are rechecked before invocation.

Pre: idle_scope_and_single_matching_start_claim

### m25_t06_validating_1_1

M25-T06. M33 delegated local claim; compare E152 and exact provider placement before the sole invocation.

Pre: e152_and_single_matching_local_start_claim

### m25_t06_validating_2_1

M25-T06. M33 delegated hosted claim; compare E152 and exact provider placement before the sole invocation.

Pre: e152_and_single_matching_hosted_start_claim

### m25_t28_prepared_1_1

M25-T28. Read local `ExistingAttachAdmission`. bind admission to this RoleLaunch and the original verified running session; request no seat or start grant

Pre: exact_current_existing_owner_no_seat_or_start

### m25_t29_validating_1_1

M25-T29. Exact stock readback of already-running original thread; no new native invocation.

Pre: same_original_thread_already_running

### m25_t30_detected_1_1

M25-T30. Read protected existing-binding readback. project current association and cite original binding evidence; issue no new E144

Pre: exact_current_original_binding

### m25_t31_verified_1_1

M25-T31. Join existing M26 Running/Attached and M27 Active readback. Do not issue a new E145.

Pre: exact_original_active_authority_and_native_pins

### m25_t27_validating_1_1

M25-T27. Read E142 `seat.reserved` or E143 `session.prepared`. attach original seat or native preparation; neither dispatches

Pre: reserved_seat_matches_original_e141

### m25_t27_validating_2_1

M25-T27. Read E142 `seat.reserved` or E143 `session.prepared`. attach original seat or native preparation; neither dispatches

Pre: allocated_native_session_and_exact_prepared_home

### m25_t07_validating_1_1

M25-T07. Read E386 `grant.refused`. Record no further effect.

Pre: grant_refusal_matches_reservation

### m25_t08_validating_1_1

M25-T08. Read E381 (stage `validate`). Record no further effect.

Pre: validation_failure_matches

### m25_t09_starting_1_1

M25-T09. Read E112 `registration.requested`. Record no further effect.

Pre: exact_start_claim_and_genuine_new_session_start

### m25_t10_starting_1_1

M25-T10. Read E381 (stage `detect`, cause `timeout`). none; residue names the running pane process

Pre: detection_deadline_matches

### m25_t11_detected_1_1

M25-T11. Read E144 `session.bound`. Record no further effect.

Pre: verified_session_generation_and_seat

### m25_t12_detected_1_1

M25-T12. Read E381 (stage `bind`). Record no further effect.

Pre: binding_failure_matches

### m25_t13_bound_1_1

M25-T13. Read E113 `registration.verified`. Record no further effect.

Pre: native_pins_and_registration_match

### m25_t14_bound_1_1

M25-T14. Read E381 (stage `verify`). Record no further effect.

Pre: verification_failure_matches

### m25_t15_verified_1_1

M25-T15. Read E145 `session.activated`. Record no further effect.

Pre: active_grant_and_program_match

### m25_t16_verified_1_1

M25-T16. Read E386 `grant.refused`. Record no further effect.

Pre: activation_grant_refusal_matches

### m25_t17_starting_1_1

M25-T17. Read E116 `registration.replaced` or E118 `registration.claimed` naming another session at this address. Record no further effect.

Pre: different_current_session_took_address

### m25_t17_starting_2_1

M25-T17. Read E116 `registration.replaced` or E118 `registration.claimed` naming another session at this address. Record no further effect.

Pre: different_current_session_took_address

### m25_t17_detected_1_1

M25-T17. Read E116 `registration.replaced` or E118 `registration.claimed` naming another session at this address. Record no further effect.

Pre: different_current_session_took_address

### m25_t17_detected_2_1

M25-T17. Read E116 `registration.replaced` or E118 `registration.claimed` naming another session at this address. Record no further effect.

Pre: different_current_session_took_address

### m25_t17_bound_1_1

M25-T17. Read E116 `registration.replaced` or E118 `registration.claimed` naming another session at this address. Record no further effect.

Pre: different_current_session_took_address

### m25_t17_bound_2_1

M25-T17. Read E116 `registration.replaced` or E118 `registration.claimed` naming another session at this address. Record no further effect.

Pre: different_current_session_took_address

### m25_t17_verified_1_1

M25-T17. Read E116 `registration.replaced` or E118 `registration.claimed` naming another session at this address. Record no further effect.

Pre: different_current_session_took_address

### m25_t17_verified_2_1

M25-T17. Read E116 `registration.replaced` or E118 `registration.claimed` naming another session at this address. Record no further effect.

Pre: different_current_session_took_address

### m25_t18_starting_1_1

M25-T18. Read E117 `registration.relinked`. record newly verified pane before the next proof; previous pane observations cannot activate

Pre: same_generation_relink_verified

### m25_t18_detected_1_1

M25-T18. Read E117 `registration.relinked`. record newly verified pane before the next proof; previous pane observations cannot activate

Pre: same_generation_relink_verified

### m25_t19_failed_1_1

M25-T19. Read launch-local cleanup request; E384 `session.stop_requested` (mode `cleanup`) when a native session exists. request exact M26 stop/fence for started, possibly-started or still-owned sessions; delegate seat settlement to M27 alone and registration retirement to the authenticated watcher

Pre: exact_bound_native_session_cleanup_request

### m25_t19_failed_2_1

M25-T19. Read launch-local cleanup request; E384 `session.stop_requested` (mode `cleanup`) when a native session exists. request exact M26 stop/fence for started, possibly-started or still-owned sessions; delegate seat settlement to M27 alone and registration retirement to the authenticated watcher

Pre: original_role_launch_cleanup_request

### m25_t20_cleaning_1_1

M25-T20. Read E382 `launch.cleaned`. seal original-identity owner readback, including exact M27 E387 and M16 E119 where applicable, or retain the exact transferred obligation

Pre: every_residue_disposition_verified

### m25_t21_cleaning_1_1

M25-T21. Read E381 (stage `cleanup`). write launch failure evidence for Board evaluation of `CompleteCleanup`; unresolved residue still holds

Pre: cleanup_proof_unavailable

### m25_t22_declared_1_1

M25-T22. Read authenticated launch-local cancellation, or exact E384 (mode `stop`) once native identity exists. Record no further effect.

Pre: exact_original_role_launch_cancellation

### m25_t22_prepared_1_1

M25-T22. Read authenticated launch-local cancellation, or exact E384 (mode `stop`) once native identity exists. Record no further effect.

Pre: exact_original_role_launch_cancellation

### m25_t22_validating_1_1

M25-T22. Read authenticated launch-local cancellation, or exact E384 (mode `stop`) once native identity exists. Record no further effect.

Pre: exact_original_role_launch_cancellation

### m25_t22_validating_2_1

M25-T22. Read authenticated launch-local cancellation, or exact E384 (mode `stop`) once native identity exists. Record no further effect.

Pre: exact_bound_native_generation_cancellation

### m25_t23_starting_1_1

M25-T23. Read E384 (mode `stop`). Record no further effect.

Pre: authorized_possible_start_cancellation

### m25_t23_detected_1_1

M25-T23. Read E384 (mode `stop`). Record no further effect.

Pre: authorized_possible_start_cancellation

### m25_t23_bound_1_1

M25-T23. Read E384 (mode `stop`). Record no further effect.

Pre: authorized_possible_start_cancellation

### m25_t23_verified_1_1

M25-T23. Read E384 (mode `stop`). Record no further effect.

Pre: authorized_possible_start_cancellation

### m25_t25_prepared_1_1

M25-T25. Read E381 attributed deadline, expired grants, or unverified required receipt. record unresolved evidence and custody for Board evaluation

Pre: failure_matches_phase_attempt_and_deadline

### m25_t25_validating_1_1

M25-T25. Read E381 attributed deadline, expired grants, or unverified required receipt. record unresolved evidence and custody for Board evaluation

Pre: failure_matches_phase_attempt_and_deadline

### m25_t25_detected_1_1

M25-T25. Read E381 attributed deadline, expired grants, or unverified required receipt. record unresolved evidence and custody for Board evaluation

Pre: failure_matches_phase_attempt_and_deadline

### m25_t25_verified_1_1

M25-T25. Read E381 attributed deadline, expired grants, or unverified required receipt. record unresolved evidence and custody for Board evaluation

Pre: failure_matches_phase_attempt_and_deadline

## States

| State | Description |
|---|---|
| Declared | Exact lane, program and role are owned |
| Prepared | Generated home, pins, hooks and session directory have verified launch-local readback |
| Validating | Fresh reservation or existing attachment awaits its exact authority |
| Starting | One E152-backed claim has started the named provider route |
| Detected | Genuine startup or existing native thread is read back |
| Bound | Runtime's exact current association is proven |
| Verified | Current pins, identity and registration verify |
| Active | The original or newly activated native generation is verified |
| Failed | Failure and every original residue are known or owned |
| Cleaning | Owner requests and exact residue disposition remain pending |
| Cleaned | Each original resource is settled or handed to a verified owner |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Detected | Bound | m25_t34_detected_1_1 | exact_idle_native_binding | |
| Verified | Active | m25_t35_verified_1_1 | exact_idle_activation_and_spent_start | |
| Declared | Prepared | m25_t03_declared_1_1 | generated_home_verified_without_native_session | |
| Declared | Failed | m25_t04_declared_1_1 | preparation_failure_matches | |
| Prepared | Validating | m25_t05_prepared_1_1 | prepared_hooks_pins_and_program_match | |
| Prepared | Validating | m25_t32_prepared_1_1 | verified_idle_scope_and_exact_infrastructure_authority | |
| Validating | Starting | m25_t06_validating_1_1 | e152_and_single_matching_local_start_claim | |
| Validating | Starting | m25_t06_validating_2_1 | e152_and_single_matching_hosted_start_claim | |
| Validating | Starting | m25_t33_validating_1_1 | idle_scope_and_single_matching_start_claim | |
| Validating | Starting | m25_t33_validating_2_1 | idle_scope_and_single_matching_start_claim | |
| Prepared | Validating | m25_t28_prepared_1_1 | exact_current_existing_owner_no_seat_or_start | |
| Validating | Detected | m25_t29_validating_1_1 | same_original_thread_already_running | |
| Detected | Bound | m25_t30_detected_1_1 | exact_current_original_binding | |
| Verified | Active | m25_t31_verified_1_1 | exact_original_active_authority_and_native_pins | |
| Validating | Validating | m25_t27_validating_1_1 | reserved_seat_matches_original_e141 | |
| Validating | Validating | m25_t27_validating_2_1 | allocated_native_session_and_exact_prepared_home | |
| Validating | Failed | m25_t07_validating_1_1 | grant_refusal_matches_reservation | |
| Validating | Failed | m25_t08_validating_1_1 | validation_failure_matches | |
| Starting | Detected | m25_t09_starting_1_1 | exact_start_claim_and_genuine_new_session_start | |
| Starting | Failed | m25_t10_starting_1_1 | detection_deadline_matches | |
| Detected | Bound | m25_t11_detected_1_1 | verified_session_generation_and_seat | |
| Detected | Failed | m25_t12_detected_1_1 | binding_failure_matches | |
| Bound | Verified | m25_t13_bound_1_1 | native_pins_and_registration_match | |
| Bound | Failed | m25_t14_bound_1_1 | verification_failure_matches | |
| Verified | Active | m25_t15_verified_1_1 | active_grant_and_program_match | |
| Verified | Failed | m25_t16_verified_1_1 | activation_grant_refusal_matches | |
| Starting | Failed | m25_t17_starting_1_1 | different_current_session_took_address | |
| Starting | Failed | m25_t17_starting_2_1 | different_current_session_took_address | |
| Detected | Failed | m25_t17_detected_1_1 | different_current_session_took_address | |
| Detected | Failed | m25_t17_detected_2_1 | different_current_session_took_address | |
| Bound | Failed | m25_t17_bound_1_1 | different_current_session_took_address | |
| Bound | Failed | m25_t17_bound_2_1 | different_current_session_took_address | |
| Verified | Failed | m25_t17_verified_1_1 | different_current_session_took_address | |
| Verified | Failed | m25_t17_verified_2_1 | different_current_session_took_address | |
| Starting | Starting | m25_t18_starting_1_1 | same_generation_relink_verified | |
| Detected | Detected | m25_t18_detected_1_1 | same_generation_relink_verified | |
| Failed | Cleaning | m25_t19_failed_1_1 | exact_bound_native_session_cleanup_request | |
| Failed | Cleaning | m25_t19_failed_2_1 | original_role_launch_cleanup_request | |
| Cleaning | Cleaned | m25_t20_cleaning_1_1 | every_residue_disposition_verified | |
| Cleaning | Cleaning | m25_t21_cleaning_1_1 | cleanup_proof_unavailable | |
| Declared | Failed | m25_t22_declared_1_1 | exact_original_role_launch_cancellation | |
| Prepared | Failed | m25_t22_prepared_1_1 | exact_original_role_launch_cancellation | |
| Validating | Failed | m25_t22_validating_1_1 | exact_original_role_launch_cancellation | |
| Validating | Failed | m25_t22_validating_2_1 | exact_bound_native_generation_cancellation | |
| Starting | Failed | m25_t23_starting_1_1 | authorized_possible_start_cancellation | |
| Detected | Failed | m25_t23_detected_1_1 | authorized_possible_start_cancellation | |
| Bound | Failed | m25_t23_bound_1_1 | authorized_possible_start_cancellation | |
| Verified | Failed | m25_t23_verified_1_1 | authorized_possible_start_cancellation | |
| Prepared | Failed | m25_t25_prepared_1_1 | failure_matches_phase_attempt_and_deadline | |
| Validating | Failed | m25_t25_validating_1_1 | failure_matches_phase_attempt_and_deadline | |
| Detected | Failed | m25_t25_detected_1_1 | failure_matches_phase_attempt_and_deadline | |
| Verified | Failed | m25_t25_verified_1_1 | failure_matches_phase_attempt_and_deadline | |

## Admission and replay

- E380 is admitted at the constructor into Declared. T02 refuses malformed or unauthorised admission before creating a machine instance.
- T26 returns the original receipt for canonical matching replay and rejects wrong actor, payload, pane or generation before reduction. A declined existing-process attach cannot fall back to startup.
- Keep M26/M27 and M16 sole cleanup authority. Board alone owns E084. A deadline cannot discharge original residue.

- **M25-T01** (none). E380 `launch.declared`. launcher. G25-1. Declared. record launch
- **M25-T02** (none). E380. launcher. G25-1 false. (none). E381 (stage `declare`) recorded without a launch
- **M25-T26** any nonterminal. Repeated event, stale generation, foreign pane, invalid actor or no row. controller. replay identity and canonical payload equal, otherwise named refusal. same. return the first receipt for exact replay and no write for conflict

## Authority and scope

The role and task-kind registries supply declared data. A role declaration names its stable ID and exact revision, allowed task kinds, program and lane scopes, approved native profiles and permitted hook and command grants. The installed home, probe and authorization compare those records. A new declaration can use the same machine.

Every launch records one protected scope. An assigned launch compares the assignment ID and epoch, exact role ID and revision, exact task-kind ID and revision, and immutable case ID and revision of that same kind. The case readback and applicable authorized role-to-kind binding must agree with the assignment. An idle launch selects a declared role profile and proves that assignment and case are both absent. It carries neither an assignment epoch nor a task-kind authorization. Absent or foreign role declarations, disagreement on role or kind, partial bindings, and unreadable assignment/case evidence refuse before any claim. A declared role may use an approved profile without gaining work authority.

The lane-only Runtime event `runtime_idle_admission` is owned by M26. It supplies the verified absence and exact lane/resource grant; its readback is rechecked at the protected claim and activation cuts. T32 uses neither E141 nor a fabricated case. The M26/M27 infrastructure grant and common M33 token authorize exactly one provider start. E145 establishes the native session and its idle scope. Before any case action on an active idle lane, the assignment controller must separately adopt a current role/task-kind/case tuple and Runtime must read back its authority for the exact session generation. A superseding assignment invalidates stale launch evidence.

## Guard evidence catalogue

- **G25-1**. Resolve the declared role ID and revision, program and full lane, exact profile, hook delegations and launch scope from the authoritative registries and protected assignment cut. The assignment and its case must identify the same declared task kind. For idle scope, Board must verify absence of both assignment and case. Refuse as `definition_unverified`, `assignment_scope_mismatch` or `idle_scope_unverified` as applicable.
- **G25-2**. Generated home matches the definition; an existing home either matches or is in a declared upgradeable version. launcher's own write and readback. stay Declared; E381 after K25-0
- **G25-3**. Launcher readback verifies the exact installed hook set and configured Board and Relay binary pins. For assigned T05 the protected assignment role, task kind and case of that kind must match the declared role and selected profile. Stay Prepared and record the refusal when evidence does not match.
- **G25-4**. Join exact E143 native preparation and current operation-scoped M27 E152 to this RoleLaunch and its protected scope. E152 is original grant provenance read through the exact M33 claim; M25 does not subscribe to raw E152 or invoke on its receipt. The assigned route requires the exact E141/E142 and assignment tuple. The idle route requires the current M26 idle admission and its exact lane/resource ownership, with no case authority. M26 T09 compares placement, grant, native and provider generations and fence. Local and hosted launches use the same one-use M33 T04/T07 token. The declared adapter's placement readback decides which provider can start. Keep Validating when authority is unknown. Exact replay reads back the original attempt and grants no further invocation.
- **G25-5**. Genuine SessionStart came from the exact pane, process and provider generation started by this launch. native event and Herdr pane/process readback. stay Starting until K25-1
- **G25-6**. M26 verifies the exact native session and generation, lane and current M27 resource ownership without competing identity. This is the original assigned seat or idle infrastructure grant as applicable. Stay Detected when any required binding is unreadable.
- **G25-7**. The native probe verifies both executable pins, unchanged foreground process/thread and the original M16 E113 registration with resolved home. For idle startup T13 compares and cancels the exact owning launcher clock for this native binding, generation and verification instance in the same move to Verified. Unrelated E113 cannot cancel it. A late E381 after Verified is retained as original clock readback and cannot qualify that verification expiry.
- **G25-8**. Assigned activation verifies M26 Running, the current M27 Active grant for the exact native generation and the declared role/task-kind/case tuple. The separate idle T35 verifies M26 Running under the retained lane-only binding and the original spent M27 startup claim. Stay Verified on missing or stale evidence.
- **G25-9**. The residue list in E381 names what this launch created. For an existing-process attach it can name only resources proven created by that attachment, with no ownership of the original session, seat or registration.. E381 payload. cleanup limited to what is proven its own; the rest becomes an obligation
- **G25-10**. Every original residue item has exact owner readback: M26 stop/fence/close, M27 sole E387 release of the original grant/seat revision, M16 E119 retirement of the original recipient binding, or protected receipt of named custody transfer covering the same item.. Runtime, Relay and Board custody records. stay Cleaning; alternate generation/seat proof cannot settle the original
- **G25-11**. Assigned E142 is authenticated as M26's projection from M27's owned reservation. Compare original E380/E141, exact role/lane, launch, case revision, placement scope and reserved seat revision. E141 alone cannot prove allocation or capacity. E143 requires the exact Runtime-allocated native identity/generation, generated home, pins, pane and provider preparation. Join assigned seat custody or the idle lane/resource receipt as applicable. Stay Validating and record a named mismatch.
- **G25-12**. T28–T31 verify the exact current assigned role/task-kind/case tuple and original M26 Running/Attached owner and M27 Active grant. Match caller, declared role and profile, lane, original thread/native generation and pane/process. Verify an exclusive steering channel where applicable. Idle attachment is unavailable until a separately qualified receipt preserves lane-only authority. Unknown evidence emits `existing_attach_authority_unverified` and authorizes no allocation, start or custody transfer.
- **G25-13**. The authorized readback comes from the same stock native session, original thread, pane/process and generations under the current M26/M27 ownership read, with no intervening replacement, fencing, expiry or incompatible mutation. T13 subsequently joins the exact E113 and fresh pin proof.. native adapter proof, current M26/M27 read and watcher verification. stay in the attachment phase and retain named finding; no synthetic E112/E144/E145

## Operating clocks

- **K25-0 preparation bound**. launcher. Stage policy is revision-pinned and supplied by the launcher owner. Existing generator has no separate total preparation value. A launch without a named finite bound refuses before reserving or spawning for the managed route. Expiry emits E381 (`prepare/timeout`).
- **K25-1 native-start detection bound**. launcher. 30 seconds from accepted start in the Codex launcher baseline (`scripts/codex-role-lane`). Other supported harness adapter bounds must be explicit in the pinned launch definition. Expiry emits E381 (`detect/timeout`).
- **K25-2 verification bound**. The launcher owns the verifier clock for the original launch, phase, pane/process and generation. Only its exact deadline receipt can issue an E381 verification timeout. An unrelated E113 cannot end the clock. M26/M27 own their independent clocks. Codex baseline uses 5 seconds for shell-mode readiness, 12 seconds for a fresh probe receipt, and the applicable resume-attestation retry loop checks an 8-second window with 2-second attempts. These are separate stage bounds, not an additive claim of total timeout. Expiry emits E381 (`verify/timeout`).
- **Seat, binding and activation deadlines**. Runtime M26/M27. The exact reservation/grant precondition carries its owner deadline. Missing or elapsed authority cannot activate T15. Failure is T25 with the original source deadline on the receipt.

## Decision and compatibility notes

- **D-061**. Regenerate an older home only if its recorded generator and checksums prove every managed file is intact and no live generation owns the home. A conflicting path, unknown provenance or edited file refuses with the exact name. Preserve rollout history, login data and user files.
- **D-062 and D-069 boundary**. M33 validates native launches where provider placement is needed. M26 records exact local or hosted startup proof. Dev-team consumes those receipts through M25 using registry-defined role profiles.

## Protected operating records

An existing-process resume uses the assigned T28/T29/T30/T13/T31 path. Its admission and reads identify the already Running/Attached M26 owner at the original generation, existing M27 Active authority, exact assigned case, task kind and role, registered pane/process and original thread. If this is an agent steering attach, it also needs the M26 T20 exclusive channel receipt for the authorized principal. A Held, Suspended or fenced generation cannot use this path until M26's separate verified resume/recovery completes. A launcher request to start a new provider for a previous thread follows T05/T06/T09/T11/T13/T15 with exact E152/start semantics and explicitly authorized target generation. A denied or unreadable existing attach never falls back to a start. An attachment creates no original process, seat or registration, so its failure cannot release those resources.

The Board obligation evaluator alone publishes E084 for an unresolved launch. T21/T25 supply E381 and exact original RoleLaunch, case and revision where bound, assignment epoch, original native/provider generations, residue identity and the named owner. An exact Board-protected obligation receipt is the join M30 uses for Stop. Before that receipt is readable in the current case/Stop evidence cut, pending residue remains a hold. A receipt from a successor seat, generation or another obligation cannot transfer original custody.

The time source is monotonic per launcher attempt. Only the exact T09 startup or T13 verification success for the scoped phase stops the corresponding launcher clock, based on its protected compare. Raw E112/E113 readback alone does not cancel it. Each timed arc records the configured duration, arm time and revisioned deadline identity. A clock observation cannot establish a missing provider proof. Unknown required durations fail closed on managed admission.

## Actor authority

- **authorized_launcher** Authorized launcher. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **authorized_operator** Authorized operator. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **genuine_session_start** Genuine SessionStart. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **local_watcher** Local watcher. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **m26_and_designated_hosted_adapter** M26 and designated hosted adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **m26_and_designated_local_launcher_adapter** M26 and designated local launcher adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **native_adapter** Native adapter. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **role_lane_launcher** Role-lane launcher. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **role_launcher** Role launcher. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime** Runtime. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_authority** Runtime authority. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_m26** Runtime M26. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_m26_m27** Runtime M26/M27. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_m27** Runtime M27. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_or_designated_launcher** Runtime or designated launcher. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **runtime_owner_read** Runtime owner read. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.

## Qualification and migration

- **dev-team `scripts/codex-role-lane` setup (audit 01 row 23)**. Rewrite as T01 to T04. The write-once "Role configuration differs" death becomes G25-2 with a declared upgrade path
- **`codex-role-lane` launch and resume (audit 01 row 24)**. Rewrite as T05 to T23. "Dies and leaves a running, unnamed Codex" becomes Failed with residue, then Cleaning
- **SessionStart chain (audit 01 row 25)**. Kept as the source of E112; order Herdr, Relay, Board unchanged
- **ix-runtime lead spawn, `aidlc-native-launcher` (audit 05 "Lead spawn/steer/status/stop")**. Spawn becomes this machine plus M26. Its success test (hook printed `waiting-on-coordinator`) is removed; success is Active
- **ix-runtime coordinator startup record (FR-19395)**. Becomes the E380/E145 receipts of a coordinator launch, bound to the M07 pass
- **Role enumeration in legacy launchers**. Replace role-name branching with versioned declarations, exact assignment-scope checks and delegated provider capabilities.
- **Codex**. Authenticated SessionStart or same-thread resume receipt, verified native process and pane, fresh in-session executable resolution and matching session registration.
- **Claude**. Provider's equivalent start/attach event and the verified native identity and pin readback. Unknown mapping is a refusal pending adapter qualification.
- **OpenShell hosted**. Same launch states and exact managed provider reservation, verified readiness and identity from M26/M33/M75. No projection of shell output into a native generation.
- **Local preparation completes before E141 admits and allocates a NativeSession**. T03 reaches Prepared with only the launch-local receipt. E143 without the allocated generation refuses; E143 can bind only after admission.
- **E142 and matching E143 are readable, but E152 is absent, expired, for provision, or binds another generation**. T06 remains Validating with the named failed grant/identity finding and zero start invocations.
- **Two consumers present the same exact valid E152-backed start**. The named adapter that won the single M33 claim delegated by M26 may invoke once. The other receives the existing claim result without new authority.
- **Existing original thread under current owner and Active grant, exact native readback and current registration/pins**. T28/T29/T30/T13/T31 verify the attach with zero start invocations and no additional seat, E152, E112, E144 or E145. A stale or foreign generation remains unresolved without falling back to a start.
- **Cleanup reads a valid release of a newer seat at the same lane and an E119 for another binding**. T20 refuses the join and retains original residue. Sole M27 E387 and M16 E119 must match the original resources, or an exact protected transfer names their continuation owner.

## Verification

Run FSL 0.4.0 using the [structural prove inputs](formal/prove.json) and the [authority and adverse boundary inputs](formal/launch-boundary/prove.json). They check finite reachability, possible terminal paths and the named safety conditions. The [declared-scope proof](formal/declared-scope/prove.json) checks new declarations, missing or mismatched scope and downstream capabilities. The [idle binding proof](formal/idle-binding/prove.json) checks M26/M25 startup through active, missing and stale receipts, and cancellation of the exact verification clock. Provider and native qualification require independent evidence.
