---
id: M25
title: "M25 Role lane and launch"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/dev-team/subject_m25
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e112
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e113
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e116
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e117
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e118
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e141
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e142
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e143
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e144
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e145
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e380
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e381
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e382
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e384
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e386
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
    target: ix://agent-ix/dev-team/factory_event_e381
operating_contract:
  owner: ix://agent-ix/dev-team/FR-1577
  subject: ix://agent-ix/dev-team/subject_m25
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "cb47d0f26688218a040805a6b18180415979c130"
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
    - id: m25_t03_declared_1_1
      operation: m25_t03_declared_1_1
      event: ix://agent-ix/dev-team/m25_launch_home_prepared
      actor: role_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-1"]
      emitted_events: []
    - id: m25_t04_declared_1_1
      operation: m25_t04_declared_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t05_prepared_1_1
      operation: m25_t05_prepared_1_1
      event: ix://agent-ix/dev-team/factory_event_e141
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
      event: ix://agent-ix/dev-team/factory_event_e142
      actor: runtime_m27
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t27_validating_2_1
      operation: m25_t27_validating_2_1
      event: ix://agent-ix/dev-team/factory_event_e143
      actor: runtime_or_designated_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-2"]
      emitted_events: []
    - id: m25_t07_validating_1_1
      operation: m25_t07_validating_1_1
      event: ix://agent-ix/dev-team/factory_event_e386
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t08_validating_1_1
      operation: m25_t08_validating_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t09_starting_1_1
      operation: m25_t09_starting_1_1
      event: ix://agent-ix/dev-team/factory_event_e112
      actor: genuine_session_start
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t10_starting_1_1
      operation: m25_t10_starting_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t11_detected_1_1
      operation: m25_t11_detected_1_1
      event: ix://agent-ix/dev-team/factory_event_e144
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t12_detected_1_1
      operation: m25_t12_detected_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t13_bound_1_1
      operation: m25_t13_bound_1_1
      event: ix://agent-ix/dev-team/factory_event_e113
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t14_bound_1_1
      operation: m25_t14_bound_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t15_verified_1_1
      operation: m25_t15_verified_1_1
      event: ix://agent-ix/dev-team/factory_event_e145
      actor: runtime
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m25_t16_verified_1_1
      operation: m25_t16_verified_1_1
      event: ix://agent-ix/dev-team/factory_event_e386
      actor: runtime_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t17_starting_1_1
      operation: m25_t17_starting_1_1
      event: ix://agent-ix/dev-team/factory_event_e116
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t17_starting_2_1
      operation: m25_t17_starting_2_1
      event: ix://agent-ix/dev-team/factory_event_e118
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t17_detected_1_1
      operation: m25_t17_detected_1_1
      event: ix://agent-ix/dev-team/factory_event_e116
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t17_detected_2_1
      operation: m25_t17_detected_2_1
      event: ix://agent-ix/dev-team/factory_event_e118
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t17_bound_1_1
      operation: m25_t17_bound_1_1
      event: ix://agent-ix/dev-team/factory_event_e116
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t17_bound_2_1
      operation: m25_t17_bound_2_1
      event: ix://agent-ix/dev-team/factory_event_e118
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t17_verified_1_1
      operation: m25_t17_verified_1_1
      event: ix://agent-ix/dev-team/factory_event_e116
      actor: local_watcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t17_verified_2_1
      operation: m25_t17_verified_2_1
      event: ix://agent-ix/dev-team/factory_event_e118
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t18_starting_1_1
      operation: m25_t18_starting_1_1
      event: ix://agent-ix/dev-team/factory_event_e117
      actor: local_watcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-3"]
      emitted_events: []
    - id: m25_t18_detected_1_1
      operation: m25_t18_detected_1_1
      event: ix://agent-ix/dev-team/factory_event_e117
      actor: local_watcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-3"]
      emitted_events: []
    - id: m25_t19_failed_1_1
      operation: m25_t19_failed_1_1
      event: ix://agent-ix/dev-team/factory_event_e384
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
      event: ix://agent-ix/dev-team/factory_event_e382
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t21_cleaning_1_1
      operation: m25_t21_cleaning_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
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
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t22_prepared_1_1
      operation: m25_t22_prepared_1_1
      event: ix://agent-ix/dev-team/m25_cancellation
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t22_validating_1_1
      operation: m25_t22_validating_1_1
      event: ix://agent-ix/dev-team/m25_cancellation
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t22_validating_2_1
      operation: m25_t22_validating_2_1
      event: ix://agent-ix/dev-team/factory_event_e384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t23_starting_1_1
      operation: m25_t23_starting_1_1
      event: ix://agent-ix/dev-team/factory_event_e384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t23_detected_1_1
      operation: m25_t23_detected_1_1
      event: ix://agent-ix/dev-team/factory_event_e384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t23_bound_1_1
      operation: m25_t23_bound_1_1
      event: ix://agent-ix/dev-team/factory_event_e384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t23_verified_1_1
      operation: m25_t23_verified_1_1
      event: ix://agent-ix/dev-team/factory_event_e384
      actor: authorized_operator
      guard_mode: clause
      permitted_effects: []
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e381"]
    - id: m25_t25_prepared_1_1
      operation: m25_t25_prepared_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t25_validating_1_1
      operation: m25_t25_validating_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t25_detected_1_1
      operation: m25_t25_detected_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
    - id: m25_t25_verified_1_1
      operation: m25_t25_verified_1_1
      event: ix://agent-ix/dev-team/factory_event_e381
      actor: role_lane_launcher
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1577-AC-4"]
      emitted_events: []
  guards:
    - clause: activation_grant_refusal_matches
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e386
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: active_grant_and_program_match
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e145
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: allocated_native_session_and_exact_prepared_home
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e143
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: authorized_possible_start_cancellation
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e384
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: binding_failure_matches
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: cleanup_proof_unavailable
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: detection_deadline_matches
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: different_current_session_took_address
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e116
          authority: ix://agent-ix/dev-team/FR-1577
        - fact: ix://agent-ix/dev-team/factory_event_e118
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: e152_and_single_matching_hosted_start_claim
      evidence:
        - fact: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/dev-team/factory_event_e152
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/dev-team/factory_event_e142
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/dev-team/factory_event_e143
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: e152_and_single_matching_local_start_claim
      evidence:
        - fact: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/dev-team/factory_event_e152
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/dev-team/factory_event_e142
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/dev-team/factory_event_e143
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: every_residue_disposition_verified
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e382
          authority: ix://agent-ix/dev-team/FR-1577
        - fact: ix://agent-ix/dev-team/factory_event_e387
          authority: ix://agent-ix/ix-runtime/M27
        - fact: ix://agent-ix/dev-team/factory_event_e119
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: reconcile
    - clause: exact_bound_native_generation_cancellation
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e384
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: exact_bound_native_session_cleanup_request
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e384
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: reconcile
    - clause: exact_current_existing_owner_no_seat_or_start
      evidence:
        - fact: ix://agent-ix/dev-team/m25_existing_attach_admission
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/dev-team/factory_event_e145
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/dev-team/factory_event_e144
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: exact_current_original_binding
      evidence:
        - fact: ix://agent-ix/dev-team/m25_existing_binding_readback
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/dev-team/factory_event_e144
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: exact_original_active_authority_and_native_pins
      evidence:
        - fact: ix://agent-ix/dev-team/m25_existing_activation_readback
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/dev-team/factory_event_e145
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/dev-team/factory_event_e113
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: wait-for-evidence
    - clause: exact_original_role_launch_cancellation
      evidence:
        - fact: ix://agent-ix/dev-team/m25_cancellation
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: exact_start_claim_and_genuine_new_session_start
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e112
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: failure_matches_phase_attempt_and_deadline
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: generated_home_verified_without_native_session
      evidence:
        - fact: ix://agent-ix/dev-team/m25_launch_home_prepared
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: wait-for-evidence
    - clause: grant_refusal_matches_reservation
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e386
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: refuse
    - clause: native_pins_and_registration_match
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e113
          authority: ix://agent-ix/dev-team/FR-1577
        - fact: ix://agent-ix/dev-team/factory_event_e144
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: original_role_launch_cleanup_request
      evidence:
        - fact: ix://agent-ix/dev-team/m25_cleanup_request
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: reconcile
    - clause: preparation_failure_matches
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: prepared_hooks_pins_and_program_match
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e141
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: reserved_seat_matches_original_e141
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e142
          authority: ix://agent-ix/ix-runtime/M27
      on_unknown: refuse
    - clause: same_generation_relink_verified
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e117
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: same_original_thread_already_running
      evidence:
        - fact: ix://agent-ix/dev-team/m25_existing_attach_readback
          authority: ix://agent-ix/dev-team/FR-1577
        - fact: ix://agent-ix/dev-team/factory_event_e145
          authority: ix://agent-ix/ix-runtime/M26
      on_unknown: wait-for-evidence
    - clause: validation_failure_matches
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: verification_failure_matches
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e381
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
    - clause: verified_session_generation_and_seat
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e144
          authority: ix://agent-ix/dev-team/FR-1577
      on_unknown: refuse
  clocks:
    - id: preparation
      authority: ix://agent-ix/dev-team/FR-1577
      starts_on: ix://agent-ix/dev-team/factory_event_e380
      expires_as: ix://agent-ix/dev-team/factory_event_e381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: ["ix://agent-ix/dev-team/m25_launch_home_prepared"]
    - id: native_detection
      authority: ix://agent-ix/dev-team/FR-1577
      starts_on: ix://agent-ix/dev-team/m25_m33_t07_dispatch_claim
      expires_as: ix://agent-ix/dev-team/factory_event_e381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: ["ix://agent-ix/dev-team/factory_event_e112"]
    - id: verification
      authority: ix://agent-ix/ix-runtime/M26
      starts_on: ix://agent-ix/dev-team/factory_event_e144
      expires_as: ix://agent-ix/dev-team/factory_event_e381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: ["ix://agent-ix/dev-team/factory_event_e113"]
    - id: attach_verification
      authority: ix://agent-ix/dev-team/FR-1577
      starts_on: ix://agent-ix/dev-team/m25_existing_binding_readback
      expires_as: ix://agent-ix/dev-team/factory_event_e381
      duration_rule: ix://agent-ix/dev-team/FR-1577-AC-5
      cancel_on: ["ix://agent-ix/dev-team/factory_event_e113"]
---
# [M25] M25 Role lane and launch

Normative transition model for SWM-1577. Accept generated homes only with the declared role, allowed hooks, separate sessions directory, exact provider pins and verified upgrade provenance. Prepared does not require a native session.

The [acceptance contract](FR-1577.md) binds the scoped authority and the [protected subject](subject_m25.md) defines the instance identity. FR-020 revision `cb47d0f26688218a040805a6b18180415979c130` provides the operating contract. Public E-number kinds use the SWM-1546 catalogue namespace. Final catalogue approval and owner codec verification remain prerequisites for operational qualification.

## Properties

Each guard field projects the named condition from authenticated, versioned evidence in a single eligible cut. A missing or contradictory fact is unknown under the guard binding. It cannot be supplied by role text or by default. These Boolean projections do not create independent controller authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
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

### activation_grant_refusal_matches

Verified condition for M25-T16.

```filament
self.condition_activation_grant_refusal_matches = true
```

### active_grant_and_program_match

Verified condition for M25-T15. G25-8 and a newly started provider.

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

Verified condition for M25-T06. G25-4.

```filament
self.condition_e152_and_single_matching_hosted_start_claim = true
```

### e152_and_single_matching_local_start_claim

Verified condition for M25-T06. G25-4.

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

Verified condition for M25-T11. G25-6 and a newly started provider.

```filament
self.condition_verified_session_generation_and_seat = true
```

## Operations

### m25_t03_declared_1_1

M25-T03. Read local `LaunchHomePrepared` readback. record generated home, hooks, pins and sessions directory under RoleLaunch only; no NativeSession or generation exists by implication

Pre: generated_home_verified_without_native_session

### m25_t04_declared_1_1

M25-T04. Read E381 `launch.failed` (stage `prepare`). Record no further effect.

Pre: preparation_failure_matches

### m25_t05_prepared_1_1

M25-T05. Read E141 `seat.requested`. ask M26 to admit the session request and M27 to reserve a seat

Pre: prepared_hooks_pins_and_program_match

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
| Declared | Prepared | m25_t03_declared_1_1 | generated_home_verified_without_native_session | |
| Declared | Failed | m25_t04_declared_1_1 | preparation_failure_matches | |
| Prepared | Validating | m25_t05_prepared_1_1 | prepared_hooks_pins_and_program_match | |
| Validating | Starting | m25_t06_validating_1_1 | e152_and_single_matching_local_start_claim | |
| Validating | Starting | m25_t06_validating_2_1 | e152_and_single_matching_hosted_start_claim | |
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



## Guard evidence catalogue

- **G25-1**. Role is one of planner, coordinator, code lead, coder, reviewer; program and full lane address resolve; hook grants are a permitted set for the role. role definition (dev-team); program roster (Board M03). no launch; E381 `definition_unverified`
- **G25-2**. Generated home matches the definition; an existing home either matches or is in a declared upgradeable version. launcher's own write and readback. stay Declared; E381 after K25-0
- **G25-3**. Exact hook set installed; Board and Relay executable pins resolve to the configured binaries. launcher readback of files. stay Prepared; E381
- **G25-4**. E142 exact seat and E143 exact native preparation are joined to the original E141/RoleLaunch and an unexpired operation-scoped M27 E152. M26 T09 admits the exact placement, grant, native and provider generations and current fence. Under D-069 both hosted and local native start consume that grant through one M33 T04/T07 dispatch token. For local Codex/Claude the approved pane/process is the placement and the launcher is the provider adapter. M26 records the same claim and cannot issue a separate invocation. An existing-thread attach consumes the exact M26 admission and never starts a provider.. M26, M27 and M33 protected claim/readback. stay Validating with named missing authority; exact claimed replay reports the original attempt and gives no second call
- **G25-5**. Genuine SessionStart came from the exact pane, process and provider generation started by this launch. native event and Herdr pane/process readback. stay Starting until K25-1
- **G25-6**. Native session id and generation bound to this lane and seat; no competing identity. Runtime (M26). stay Detected
- **G25-7**. Native shell probe in that pane read back both executable paths; foreground process and native thread unchanged; registration verified with resolved home. probe readback; Relay registration (M16 Verified). stay Bound until K25-2
- **G25-8**. Execution grant Active for this generation; program binding is the declared one. Runtime (M27). stay Verified
- **G25-9**. The residue list in E381 names what this launch created. For an existing-process attach it can name only resources proven created by that attachment, with no ownership of the original session, seat or registration.. E381 payload. cleanup limited to what is proven its own; the rest becomes an obligation
- **G25-10**. Every original residue item has exact owner readback: M26 stop/fence/close, M27 sole E387 release of the original grant/seat revision, M16 E119 retirement of the original recipient binding, or protected receipt of named custody transfer covering the same item.. Runtime, Relay and Board custody records. stay Cleaning; alternate generation/seat proof cannot settle the original
- **G25-11**. E142 compares the E141 request, authority, launch and reserved seat revision; E143 requires the M26-allocated native identity/generation and exact same generated home, pins, pane, seat and provider scope (or verified original thread on resume).. M26 allocation and M27 reservation; exact provider preparation. stay Validating; retain the expected identity and named mismatch
- **G25-12**. Exact current original M26 Running/Attached owner on the identified thread/native session generation and M27 Active grant match caller, role, lane, assignment/epoch, pane/process, launch profile and requested attachment scope. An exclusive steering channel must be verified where applicable.. M26 owner record and attach authorization, M27 current grant and exact native process readback. named `existing_attach_authority_unverified`; no allocation, new start or custody transfer
- **G25-13**. The authorized readback comes from the same stock native session, original thread, pane/process and generations under the current M26/M27 ownership read, with no intervening replacement, fencing, expiry or incompatible mutation. T13 subsequently joins the exact E113 and fresh pin proof.. native adapter proof, current M26/M27 read and watcher verification. stay in the attachment phase and retain named finding; no synthetic E112/E144/E145

## Operating clocks

- **K25-0 preparation bound**. launcher. Stage policy is revision-pinned and supplied by the launcher owner. Existing generator has no separate total preparation value. A launch without a named finite bound refuses before reserving or spawning for the managed route. Expiry emits E381 (`prepare/timeout`).
- **K25-1 native-start detection bound**. launcher. 30 seconds from accepted start in the Codex launcher baseline (`scripts/codex-role-lane`). Other supported harness adapter bounds must be explicit in the pinned launch definition. Expiry emits E381 (`detect/timeout`).
- **K25-2 verification bound**. launcher. Codex baseline uses 5 seconds for shell-mode readiness, 12 seconds for a fresh probe receipt, and the applicable resume-attestation retry loop checks an 8-second window with 2-second attempts. These are separate stage bounds, not an additive claim of total timeout. Expiry emits E381 (`verify/timeout`).
- **Seat, binding and activation deadlines**. Runtime M26/M27. The exact reservation/grant precondition carries its owner deadline. Missing or elapsed authority cannot activate T15. Failure is T25 with the original source deadline on the receipt.

## Decision and compatibility notes

- **D-061**. Regenerate an older home only if its recorded generator and checksums prove every managed file is intact and no live generation owns the home. A conflicting path, unknown provenance or edited file refuses with the exact name. Preserve rollout history, login data and user files.
- **D-062 and D-069 boundary**. M33 validates native launches where provider placement is needed. M26 records whether the exact local/hosted provider provided startup proof. Dev-team consumes those receipts through M25, retaining all five role definitions in M29.

## Protected operating records

An existing-process resume uses T28/T29/T30/T13/T31. Its admission and reads identify the already Running/Attached M26 owner at the original generation, existing M27 Active authority, current registered pane/process and exact original thread. If this is an agent steering attach, it also needs the M26 T20 exclusive channel receipt for the authorized principal. A Held, Suspended or fenced generation cannot use this path; M26's separate verified resume/recovery authority must proceed first. A launcher request to start a new provider for a previous thread follows T05/T06/T09/T11/T13/T15 with exact E152/start semantics and explicitly authorized target generation. A denied or unreadable existing attach never falls back to a start. An attachment created no original process, seat or registration, so its failure cannot release those resources.

The Board obligation evaluator alone publishes E084 for an unresolved launch. T21/T25 supply E381 and exact original RoleLaunch, case and revision where bound, assignment epoch, original native/provider generations, residue identity and the named owner. An exact Board-protected obligation receipt is the join M30 uses for Stop. Before that receipt is readable in the current case/Stop evidence cut, pending residue remains a hold. A receipt from a successor seat, generation or another obligation cannot transfer original custody.

The time source is monotonic per launcher attempt. Each timed arc records the configured duration, arm time and revisioned deadline identity. A clock observation cannot establish a missing provider proof. Unknown required durations fail closed on managed admission.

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
- **Role accepts only `code_lead/coder/reviewer`**. Changed: all five roles
- **Codex**. Authenticated SessionStart or same-thread resume receipt, verified native process and pane, fresh in-session executable resolution and matching session registration.
- **Claude**. Provider's equivalent start/attach event and the verified native identity and pin readback. Unknown mapping is a refusal pending adapter qualification.
- **OpenShell hosted**. Same launch states and exact managed provider reservation, verified readiness and identity from M26/M33/M75. No projection of shell output into a native generation.
- **Local preparation completes before E141 admits and allocates a NativeSession**. T03 reaches Prepared with only the launch-local receipt. E143 without the allocated generation refuses; E143 can bind only after admission.
- **E142 and matching E143 are readable, but E152 is absent, expired, for provision, or binds another generation**. T06 remains Validating with the named failed grant/identity finding and zero start invocations.
- **Two consumers present the same exact valid E152-backed start**. The named adapter that won the single M33 claim delegated by M26 may invoke once. The other receives the existing claim result without new authority.
- **Existing original thread under current owner and Active grant, exact native readback and current registration/pins**. T28/T29/T30/T13/T31 verify the attach with zero start invocations and no additional seat, E152, E112, E144 or E145. A stale or foreign generation remains unresolved without falling back to a start.
- **Cleanup reads a valid release of a newer seat at the same lane and an E119 for another binding**. T20 refuses the join and retains original residue. Sole M27 E387 and M16 E119 must match the original resources, or an exact protected transfer names their continuation owner.

## Verification

Run FSL 0.4.0 using the [structural prove inputs](formal/prove.json) and the [authority and adverse boundary inputs](formal/launch-boundary/prove.json). They check finite reachability, possible terminal paths and the named safety conditions. Provider and native qualification require independent evidence.
