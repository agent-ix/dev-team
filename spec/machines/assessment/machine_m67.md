---
id: M67
title: "M67 Retro and department assessment"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/dev-team/subject_m67
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e001
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e002
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e066
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e243
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e244
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e245
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e246
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e247
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e248
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e267
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e268
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e269
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e270
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e271
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e272
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e273
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e489
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e490
  - type: consumes
    target: ix://agent-ix/dev-team/factory_event_e491
  - type: raises
    target: ix://agent-ix/dev-team/factory_event_e267
operating_contract:
  owner: ix://agent-ix/dev-team/FR-1622
  subject: ix://agent-ix/dev-team/subject_m67
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "cb47d0f26688218a040805a6b18180415979c130"
  initial_state: Due
  terminal_states: ["Completed","Incomplete"]
  actors:
    - id: assessment_owner
      authority: ix://agent-ix/dev-team/FR-1622
    - id: assigned_assessor
      authority: ix://agent-ix/dev-team/FR-1622
    - id: assigned_assessor_through_board
      authority: ix://agent-ix/dev-team/FR-1622
    - id: authorized_owner
      authority: ix://agent-ix/dev-team/FR-1622
    - id: board_analysis
      authority: ix://agent-ix/dev-team/FR-1622
    - id: board_assessment_controller_published_approved_revision_only
      authority: ix://agent-ix/dev-team/FR-1622
    - id: coordinator
      authority: ix://agent-ix/dev-team/FR-1622
    - id: independent_reviewer_of_the_assessment
      authority: ix://agent-ix/dev-team/FR-1622
    - id: native_session_owner
      authority: ix://agent-ix/dev-team/FR-1622
    - id: scheduled_worker
      authority: ix://agent-ix/dev-team/FR-1622
    - id: scheduler
      authority: ix://agent-ix/dev-team/FR-1622
    - id: service_or_program_owner
      authority: ix://agent-ix/dev-team/FR-1622
  transitions:
    - id: m67_t02_due_1_1
      operation: m67_t02_due_1_1
      event: ix://agent-ix/dev-team/factory_event_e271
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t03_due_1_1
      operation: m67_t03_due_1_1
      event: ix://agent-ix/dev-team/factory_event_e271
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m67_t04_collecting_1_1
      operation: m67_t04_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e489
      actor: assigned_assessor_through_board
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t05_collecting_1_1
      operation: m67_t05_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e489
      actor: assigned_assessor_through_board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m67_t06_collecting_1_1
      operation: m67_t06_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e489
      actor: assigned_assessor_through_board
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m67_t07_evaluating_1_1
      operation: m67_t07_evaluating_1_1
      event: ix://agent-ix/dev-team/factory_event_e272
      actor: assigned_assessor
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t08_evaluating_1_1
      operation: m67_t08_evaluating_1_1
      event: ix://agent-ix/dev-team/factory_event_e272
      actor: assigned_assessor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m67_t09_drafted_1_1
      operation: m67_t09_drafted_1_1
      event: ix://agent-ix/dev-team/factory_event_e490
      actor: independent_reviewer_of_the_assessment
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-2"]
      emitted_events: []
    - id: m67_t10_drafted_1_1
      operation: m67_t10_drafted_1_1
      event: ix://agent-ix/dev-team/factory_event_e490
      actor: independent_reviewer_of_the_assessment
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-2"]
      emitted_events: []
    - id: m67_t12_reviewed_1_1
      operation: m67_t12_reviewed_1_1
      event: ix://agent-ix/dev-team/factory_event_e491
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t13_reviewed_1_1
      operation: m67_t13_reviewed_1_1
      event: ix://agent-ix/dev-team/factory_event_e491
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m67_t14_actionsrecorded_1_1
      operation: m67_t14_actionsrecorded_1_1
      event: ix://agent-ix/dev-team/factory_event_e273
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t15_due_1_1
      operation: m67_t15_due_1_1
      event: ix://agent-ix/dev-team/factory_event_e273
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t15_collecting_1_1
      operation: m67_t15_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e273
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t15_evaluating_1_1
      operation: m67_t15_evaluating_1_1
      event: ix://agent-ix/dev-team/factory_event_e273
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t15_drafted_1_1
      operation: m67_t15_drafted_1_1
      event: ix://agent-ix/dev-team/factory_event_e273
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t15_reviewed_1_1
      operation: m67_t15_reviewed_1_1
      event: ix://agent-ix/dev-team/factory_event_e273
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t16_actionsrecorded_1_1
      operation: m67_t16_actionsrecorded_1_1
      event: ix://agent-ix/dev-team/factory_event_e273
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m67_t17_due_1_1
      operation: m67_t17_due_1_1
      event: ix://agent-ix/dev-team/factory_event_e248
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t17_collecting_1_1
      operation: m67_t17_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e248
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t17_evaluating_1_1
      operation: m67_t17_evaluating_1_1
      event: ix://agent-ix/dev-team/factory_event_e248
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t17_drafted_1_1
      operation: m67_t17_drafted_1_1
      event: ix://agent-ix/dev-team/factory_event_e248
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t17_reviewed_1_1
      operation: m67_t17_reviewed_1_1
      event: ix://agent-ix/dev-team/factory_event_e248
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t17_actionsrecorded_1_1
      operation: m67_t17_actionsrecorded_1_1
      event: ix://agent-ix/dev-team/factory_event_e248
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t18_collecting_1_1
      operation: m67_t18_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e267
      actor: coordinator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_collecting_1_2
      operation: m67_t18_collecting_1_2
      event: ix://agent-ix/dev-team/factory_event_e267
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_collecting_2_1
      operation: m67_t18_collecting_2_1
      event: ix://agent-ix/dev-team/factory_event_e268
      actor: authorized_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_collecting_3_1
      operation: m67_t18_collecting_3_1
      event: ix://agent-ix/dev-team/factory_event_e269
      actor: board_analysis
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_collecting_4_1
      operation: m67_t18_collecting_4_1
      event: ix://agent-ix/dev-team/factory_event_e270
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_evaluating_1_1
      operation: m67_t18_evaluating_1_1
      event: ix://agent-ix/dev-team/factory_event_e267
      actor: coordinator
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_evaluating_1_2
      operation: m67_t18_evaluating_1_2
      event: ix://agent-ix/dev-team/factory_event_e267
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_evaluating_2_1
      operation: m67_t18_evaluating_2_1
      event: ix://agent-ix/dev-team/factory_event_e268
      actor: authorized_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_evaluating_3_1
      operation: m67_t18_evaluating_3_1
      event: ix://agent-ix/dev-team/factory_event_e269
      actor: board_analysis
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t18_evaluating_4_1
      operation: m67_t18_evaluating_4_1
      event: ix://agent-ix/dev-team/factory_event_e270
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_collecting_1_1
      operation: m67_t19_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e247
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_collecting_2_1
      operation: m67_t19_collecting_2_1
      event: ix://agent-ix/dev-team/factory_event_e066
      actor: native_session_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_evaluating_1_1
      operation: m67_t19_evaluating_1_1
      event: ix://agent-ix/dev-team/factory_event_e247
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_evaluating_2_1
      operation: m67_t19_evaluating_2_1
      event: ix://agent-ix/dev-team/factory_event_e066
      actor: native_session_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_drafted_1_1
      operation: m67_t19_drafted_1_1
      event: ix://agent-ix/dev-team/factory_event_e247
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_drafted_2_1
      operation: m67_t19_drafted_2_1
      event: ix://agent-ix/dev-team/factory_event_e066
      actor: native_session_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_reviewed_1_1
      operation: m67_t19_reviewed_1_1
      event: ix://agent-ix/dev-team/factory_event_e247
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_reviewed_2_1
      operation: m67_t19_reviewed_2_1
      event: ix://agent-ix/dev-team/factory_event_e066
      actor: native_session_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_actionsrecorded_1_1
      operation: m67_t19_actionsrecorded_1_1
      event: ix://agent-ix/dev-team/factory_event_e247
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t19_actionsrecorded_2_1
      operation: m67_t19_actionsrecorded_2_1
      event: ix://agent-ix/dev-team/factory_event_e066
      actor: native_session_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t20_due_1_1
      operation: m67_t20_due_1_1
      event: ix://agent-ix/dev-team/factory_event_e244
      actor: scheduler
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m67_t23_due_1_1
      operation: m67_t23_due_1_1
      event: ix://agent-ix/dev-team/factory_event_e243
      actor: service_or_program_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t23_collecting_1_1
      operation: m67_t23_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e243
      actor: service_or_program_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t23_evaluating_1_1
      operation: m67_t23_evaluating_1_1
      event: ix://agent-ix/dev-team/factory_event_e243
      actor: service_or_program_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t23_drafted_1_1
      operation: m67_t23_drafted_1_1
      event: ix://agent-ix/dev-team/factory_event_e243
      actor: service_or_program_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t23_reviewed_1_1
      operation: m67_t23_reviewed_1_1
      event: ix://agent-ix/dev-team/factory_event_e243
      actor: service_or_program_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t23_actionsrecorded_1_1
      operation: m67_t23_actionsrecorded_1_1
      event: ix://agent-ix/dev-team/factory_event_e243
      actor: service_or_program_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_due_1_1
      operation: m67_t24_due_1_1
      event: ix://agent-ix/dev-team/factory_event_e246
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_due_2_1
      operation: m67_t24_due_2_1
      event: ix://agent-ix/dev-team/factory_event_e245
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_collecting_1_1
      operation: m67_t24_collecting_1_1
      event: ix://agent-ix/dev-team/factory_event_e246
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_collecting_2_1
      operation: m67_t24_collecting_2_1
      event: ix://agent-ix/dev-team/factory_event_e245
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_evaluating_1_1
      operation: m67_t24_evaluating_1_1
      event: ix://agent-ix/dev-team/factory_event_e246
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_evaluating_2_1
      operation: m67_t24_evaluating_2_1
      event: ix://agent-ix/dev-team/factory_event_e245
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_drafted_1_1
      operation: m67_t24_drafted_1_1
      event: ix://agent-ix/dev-team/factory_event_e246
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_drafted_2_1
      operation: m67_t24_drafted_2_1
      event: ix://agent-ix/dev-team/factory_event_e245
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_reviewed_1_1
      operation: m67_t24_reviewed_1_1
      event: ix://agent-ix/dev-team/factory_event_e246
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_reviewed_2_1
      operation: m67_t24_reviewed_2_1
      event: ix://agent-ix/dev-team/factory_event_e245
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_actionsrecorded_1_1
      operation: m67_t24_actionsrecorded_1_1
      event: ix://agent-ix/dev-team/factory_event_e246
      actor: scheduled_worker
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t24_actionsrecorded_2_1
      operation: m67_t24_actionsrecorded_2_1
      event: ix://agent-ix/dev-team/factory_event_e245
      actor: scheduler
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-1"]
      emitted_events: []
    - id: m67_t25_drafted_1_1
      operation: m67_t25_drafted_1_1
      event: ix://agent-ix/dev-team/factory_event_e490
      actor: board_assessment_controller_published_approved_revision_only
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-2"]
      emitted_events: []
    - id: m67_t26_actionsrecorded_1_1
      operation: m67_t26_actionsrecorded_1_1
      event: ix://agent-ix/dev-team/factory_event_e273
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: []
    - id: m67_t12_reviewed_2_1
      operation: m67_t12_reviewed_2_1
      event: ix://agent-ix/dev-team/factory_event_e491
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: ["ix://agent-ix/dev-team/FR-1622-AC-3"]
      emitted_events: ["ix://agent-ix/dev-team/factory_event_e267"]
  guards:
    - clause: attributable_evidence_and_coverage_sufficient
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e489
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: wait-for-evidence
    - clause: complete_reference_and_reviewed_artifact
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e273
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e491
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: wait-for-evidence
    - clause: coverage_insufficient_or_unknown
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e489
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: wait-for-evidence
    - clause: every_finding_accounted_with_exact_new_improvement
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e491
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: every_finding_accounted_with_no_new_improvement
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e491
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: evidence_not_attributable
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e489
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: exact_assessor_generation_ended
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e066
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: exact_authorized_kind_exemption
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e490
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e489
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e272
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: exact_claim_failed
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e247
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: finding_evidence_or_uncertainty_missing
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e272
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: grounded_findings_and_explicit_uncertainty
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e272
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: in_scope_before_or_after_cut
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e267
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e268
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e269
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e270
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: incomplete_reason_and_retention_recorded
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e273
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: incomplete_retains_unresolved_action_owners
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e273
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: incomplete_would_discard_action_custody
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e273
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: independent_assessor_has_exclusive_period_claim
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e271
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e245
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: independent_claim_not_proved
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e271
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: independent_review_accepted_exact_draft
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e490
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e489
          authority: ix://agent-ix/dev-team/FR-1622
        - fact: ix://agent-ix/dev-team/factory_event_e272
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: independent_review_requests_changes
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e490
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: matching_run_claimed
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e245
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: matching_run_started
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e246
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: missing_finding_disposition
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e491
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: next_period_declaration_changed
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e243
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: overdue_does_not_close
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e248
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
    - clause: same_declared_period_already_held
      evidence:
        - fact: ix://agent-ix/dev-team/factory_event_e244
          authority: ix://agent-ix/dev-team/FR-1622
      on_unknown: refuse
  clocks:
    - id: assessment_period
      authority: ix://agent-ix/dev-team/FR-1622
      starts_on: ix://agent-ix/dev-team/factory_event_e244
      expires_as: ix://agent-ix/dev-team/factory_event_e248
      duration_rule: ix://agent-ix/dev-team/FR-1622-AC-4
      cancel_on: ["ix://agent-ix/dev-team/factory_event_e273"]
    - id: immutable_evidence_freshness
      authority: ix://agent-ix/dev-team/FR-1622
      starts_on: ix://agent-ix/dev-team/factory_event_e001
      expires_as: ix://agent-ix/dev-team/factory_event_e002
      duration_rule: ix://agent-ix/dev-team/FR-1622-AC-4
      cancel_on: ["ix://agent-ix/dev-team/factory_event_e489"]
---
# [M67] M67 Retro and department assessment

Normative transition model for SWM-1622. Bind the exact scheduled period and exclusive assessor scope, qualified source evidence, coverage and gaps. Retain the same cut after restart.

The [acceptance contract](FR-1622.md) binds the scoped authority and the [protected subject](subject_m67.md) defines the instance identity. FR-020 revision `cb47d0f26688218a040805a6b18180415979c130` provides the operating contract. Public E-number kinds use the SWM-1546 catalogue namespace. Final catalogue approval and owner codec verification remain prerequisites for operational qualification.

## Properties

Each guard field projects the named condition from authenticated, versioned evidence in a single eligible cut. A missing or contradictory fact is unknown under the guard binding. It cannot be supplied by role text or by default. These Boolean projections do not create independent controller authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| condition_attributable_evidence_and_coverage_sufficient | Boolean | 0..1 | |
| condition_complete_reference_and_reviewed_artifact | Boolean | 0..1 | |
| condition_coverage_insufficient_or_unknown | Boolean | 0..1 | |
| condition_every_finding_accounted_with_exact_new_improvement | Boolean | 0..1 | |
| condition_every_finding_accounted_with_no_new_improvement | Boolean | 0..1 | |
| condition_evidence_not_attributable | Boolean | 0..1 | |
| condition_exact_assessor_generation_ended | Boolean | 0..1 | |
| condition_exact_authorized_kind_exemption | Boolean | 0..1 | |
| condition_exact_claim_failed | Boolean | 0..1 | |
| condition_finding_evidence_or_uncertainty_missing | Boolean | 0..1 | |
| condition_grounded_findings_and_explicit_uncertainty | Boolean | 0..1 | |
| condition_in_scope_before_or_after_cut | Boolean | 0..1 | |
| condition_incomplete_reason_and_retention_recorded | Boolean | 0..1 | |
| condition_incomplete_retains_unresolved_action_owners | Boolean | 0..1 | |
| condition_incomplete_would_discard_action_custody | Boolean | 0..1 | |
| condition_independent_assessor_has_exclusive_period_claim | Boolean | 0..1 | |
| condition_independent_claim_not_proved | Boolean | 0..1 | |
| condition_independent_review_accepted_exact_draft | Boolean | 0..1 | |
| condition_independent_review_requests_changes | Boolean | 0..1 | |
| condition_matching_run_claimed | Boolean | 0..1 | |
| condition_matching_run_started | Boolean | 0..1 | |
| condition_missing_finding_disposition | Boolean | 0..1 | |
| condition_next_period_declaration_changed | Boolean | 0..1 | |
| condition_overdue_does_not_close | Boolean | 0..1 | |
| condition_same_declared_period_already_held | Boolean | 0..1 | |

## Invariants

### attributable_evidence_and_coverage_sufficient

Verified condition for M67-T04. G67-4, G67-5.

```filament
self.condition_attributable_evidence_and_coverage_sufficient = true
```

### complete_reference_and_reviewed_artifact

Verified condition for M67-T14. G67-9.

```filament
self.condition_complete_reference_and_reviewed_artifact = true
```

### coverage_insufficient_or_unknown

Verified condition for M67-T06. G67-5 false or unknown.

```filament
self.condition_coverage_insufficient_or_unknown = true
```

### every_finding_accounted_with_exact_new_improvement

Verified condition for M67-T12. G67-8.

```filament
self.condition_every_finding_accounted_with_exact_new_improvement = true
```

### every_finding_accounted_with_no_new_improvement

Verified condition for M67-T12. G67-8.

```filament
self.condition_every_finding_accounted_with_no_new_improvement = true
```

### evidence_not_attributable

Verified condition for M67-T05. G67-4 false (evidence not attributable).

```filament
self.condition_evidence_not_attributable = true
```

### exact_assessor_generation_ended

Verified condition for M67-T19. claim/assessment/session join.

```filament
self.condition_exact_assessor_generation_ended = true
```

### exact_authorized_kind_exemption

Verified condition for M67-T25. G67-11.

```filament
self.condition_exact_authorized_kind_exemption = true
```

### exact_claim_failed

Verified condition for M67-T19. claim/assessment/session join.

```filament
self.condition_exact_claim_failed = true
```

### finding_evidence_or_uncertainty_missing

Verified condition for M67-T08. G67-6 false.

```filament
self.condition_finding_evidence_or_uncertainty_missing = true
```

### grounded_findings_and_explicit_uncertainty

Verified condition for M67-T07. G67-6.

```filament
self.condition_grounded_findings_and_explicit_uncertainty = true
```

### in_scope_before_or_after_cut

Verified condition for M67-T18.

```filament
self.condition_in_scope_before_or_after_cut = true
```

### incomplete_reason_and_retention_recorded

Verified condition for M67-T15. G67-10.

```filament
self.condition_incomplete_reason_and_retention_recorded = true
```

### incomplete_retains_unresolved_action_owners

Verified condition for M67-T26. G67-10 and exact missing-action references or retention owner recorded.

```filament
self.condition_incomplete_retains_unresolved_action_owners = true
```

### incomplete_would_discard_action_custody

Verified condition for M67-T16. G67-10 is false or unknown, or undisposed proposed actions would be discarded.

```filament
self.condition_incomplete_would_discard_action_custody = true
```

### independent_assessor_has_exclusive_period_claim

Verified condition for M67-T02. G67-2, G67-3.

```filament
self.condition_independent_assessor_has_exclusive_period_claim = true
```

### independent_claim_not_proved

Verified condition for M67-T03. G67-2 or G67-3 false.

```filament
self.condition_independent_claim_not_proved = true
```

### independent_review_accepted_exact_draft

Verified condition for M67-T09. G67-7 and review policy requires independent review.

```filament
self.condition_independent_review_accepted_exact_draft = true
```

### independent_review_requests_changes

Verified condition for M67-T10. G67-7.

```filament
self.condition_independent_review_requests_changes = true
```

### matching_run_claimed

Verified condition for M67-T24.

```filament
self.condition_matching_run_claimed = true
```

### matching_run_started

Verified condition for M67-T24.

```filament
self.condition_matching_run_started = true
```

### missing_finding_disposition

Verified condition for M67-T13. G67-8 false.

```filament
self.condition_missing_finding_disposition = true
```

### next_period_declaration_changed

Verified condition for M67-T23.

```filament
self.condition_next_period_declaration_changed = true
```

### overdue_does_not_close

Verified condition for M67-T17.

```filament
self.condition_overdue_does_not_close = true
```

### same_declared_period_already_held

Verified condition for M67-T20.

```filament
self.condition_same_declared_period_already_held = true
```

## Operations

### m67_t02_due_1_1

M67-T02. Read E271 `assessment.opened`. Bind the assessor session and the scope and period

Pre: independent_assessor_has_exclusive_period_claim

### m67_t03_due_1_1

M67-T03. Read E271. Refuse (wrong assessor, for example the coordinator assessing itself, or a second claim)

Pre: independent_claim_not_proved

### m67_t04_collecting_1_1

M67-T04. Read E489 `assessment.evidence_sealed`. Fix the evidence cut (journal interval, M64 periods, tracker and review records) with its stated gaps

Pre: attributable_evidence_and_coverage_sufficient

### m67_t05_collecting_1_1

M67-T05. Read E489. Refuse; name the unattributed items

Pre: evidence_not_attributable

### m67_t06_collecting_1_1

M67-T06. Read E489. Refuse. The assessor either waits for the source or ends the assessment Incomplete (T15)

Pre: coverage_insufficient_or_unknown

### m67_t07_evaluating_1_1

M67-T07. Read E272 `assessment.submitted`. Store the draft with findings, each tied to evidence

Pre: grounded_findings_and_explicit_uncertainty

### m67_t08_evaluating_1_1

M67-T08. Read E272. Refuse: a finding has no evidence, or uncertainty is not stated

Pre: finding_evidence_or_uncertainty_missing

### m67_t09_drafted_1_1

M67-T09. Read E490 `assessment.reviewed`, accepted. Record exact review against the pinned draft and evidence snapshot

Pre: independent_review_accepted_exact_draft

### m67_t10_drafted_1_1

M67-T10. Read E490, changes requested. Record the requested changes

Pre: independent_review_requests_changes

### m67_t12_reviewed_1_1

M67-T12. Record each finding disposition when there is no authorised new improvement to submit. Existing action references retain their own owners.

Pre: every_finding_accounted_with_no_new_improvement

### m67_t13_reviewed_1_1

M67-T13. Read E491. Refuse: a finding has no entry

Pre: missing_finding_disposition

### m67_t14_actionsrecorded_1_1

M67-T14. Read E273 `assessment.completed`, completed. Publish the result and action references. Present exact artifact to M68; the authorized receiving controller independently issues E275 if the duty accepts it.

Pre: complete_reference_and_reviewed_artifact

### m67_t15_due_1_1

M67-T15. Read E273, incomplete. Record reached phase, reason, coverage and owner of any open follow-up. Duration never certifies a complete assessment.

Pre: incomplete_reason_and_retention_recorded

### m67_t15_collecting_1_1

M67-T15. Read E273, incomplete. Record reached phase, reason, coverage and owner of any open follow-up. Duration never certifies a complete assessment.

Pre: incomplete_reason_and_retention_recorded

### m67_t15_evaluating_1_1

M67-T15. Read E273, incomplete. Record reached phase, reason, coverage and owner of any open follow-up. Duration never certifies a complete assessment.

Pre: incomplete_reason_and_retention_recorded

### m67_t15_drafted_1_1

M67-T15. Read E273, incomplete. Record reached phase, reason, coverage and owner of any open follow-up. Duration never certifies a complete assessment.

Pre: incomplete_reason_and_retention_recorded

### m67_t15_reviewed_1_1

M67-T15. Read E273, incomplete. Record reached phase, reason, coverage and owner of any open follow-up. Duration never certifies a complete assessment.

Pre: incomplete_reason_and_retention_recorded

### m67_t16_actionsrecorded_1_1

M67-T16. Read E273, incomplete. Refuse with named missing disposition.

Pre: incomplete_would_discard_action_custody

### m67_t17_due_1_1

M67-T17. Read E248 `schedule.overdue`. No move. M14 opens the intervention for the assessment owner

Pre: overdue_does_not_close

### m67_t17_collecting_1_1

M67-T17. Read E248 `schedule.overdue`. No move. M14 opens the intervention for the assessment owner

Pre: overdue_does_not_close

### m67_t17_evaluating_1_1

M67-T17. Read E248 `schedule.overdue`. No move. M14 opens the intervention for the assessment owner

Pre: overdue_does_not_close

### m67_t17_drafted_1_1

M67-T17. Read E248 `schedule.overdue`. No move. M14 opens the intervention for the assessment owner

Pre: overdue_does_not_close

### m67_t17_reviewed_1_1

M67-T17. Read E248 `schedule.overdue`. No move. M14 opens the intervention for the assessment owner

Pre: overdue_does_not_close

### m67_t17_actionsrecorded_1_1

M67-T17. Read E248 `schedule.overdue`. No move. M14 opens the intervention for the assessment owner

Pre: overdue_does_not_close

### m67_t18_collecting_1_1

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_collecting_1_2

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_collecting_2_1

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_collecting_3_1

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_collecting_4_1

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_evaluating_1_1

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_evaluating_1_2

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_evaluating_2_1

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_evaluating_3_1

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t18_evaluating_4_1

M67-T18. Read E267, E268, E269, E270 for an improvement in scope. Add to the evidence if before the cut; otherwise note as after the cut

Pre: in_scope_before_or_after_cut

### m67_t19_collecting_1_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_claim_failed

### m67_t19_collecting_2_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_assessor_generation_ended

### m67_t19_evaluating_1_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_claim_failed

### m67_t19_evaluating_2_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_assessor_generation_ended

### m67_t19_drafted_1_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_claim_failed

### m67_t19_drafted_2_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_assessor_generation_ended

### m67_t19_reviewed_1_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_claim_failed

### m67_t19_reviewed_2_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_assessor_generation_ended

### m67_t19_actionsrecorded_1_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_claim_failed

### m67_t19_actionsrecorded_2_1

M67-T19. Read E247 `schedule.finished` failed, or exact assessor E066. Preserve sealed cut, findings and assigned owners. Retry authenticates a new E245 claim, and resumes the stored assessment ID.

Pre: exact_assessor_generation_ended

### m67_t20_due_1_1

M67-T20. Read E244 again for the same period. No change

Pre: same_declared_period_already_held

### m67_t23_due_1_1

M67-T23. Read E243 `schedule.declared` changed (job removed or period changed). The open assessment keeps its declared period; the change applies from the next one

Pre: next_period_declaration_changed

### m67_t23_collecting_1_1

M67-T23. Read E243 `schedule.declared` changed (job removed or period changed). The open assessment keeps its declared period; the change applies from the next one

Pre: next_period_declaration_changed

### m67_t23_evaluating_1_1

M67-T23. Read E243 `schedule.declared` changed (job removed or period changed). The open assessment keeps its declared period; the change applies from the next one

Pre: next_period_declaration_changed

### m67_t23_drafted_1_1

M67-T23. Read E243 `schedule.declared` changed (job removed or period changed). The open assessment keeps its declared period; the change applies from the next one

Pre: next_period_declaration_changed

### m67_t23_reviewed_1_1

M67-T23. Read E243 `schedule.declared` changed (job removed or period changed). The open assessment keeps its declared period; the change applies from the next one

Pre: next_period_declaration_changed

### m67_t23_actionsrecorded_1_1

M67-T23. Read E243 `schedule.declared` changed (job removed or period changed). The open assessment keeps its declared period; the change applies from the next one

Pre: next_period_declaration_changed

### m67_t24_due_1_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_started

### m67_t24_due_2_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_claimed

### m67_t24_collecting_1_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_started

### m67_t24_collecting_2_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_claimed

### m67_t24_evaluating_1_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_started

### m67_t24_evaluating_2_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_claimed

### m67_t24_drafted_1_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_started

### m67_t24_drafted_2_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_claimed

### m67_t24_reviewed_1_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_started

### m67_t24_reviewed_2_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_claimed

### m67_t24_actionsrecorded_1_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_started

### m67_t24_actionsrecorded_2_1

M67-T24. Read E246 `schedule.started`, E245 `schedule.claimed`. These move M57. Here they only bind the run id

Pre: matching_run_claimed

### m67_t25_drafted_1_1

M67-T25. Approved published E490 catalogue/codec and this controller's exact kind, draft and sealed cut are mandatory.

Pre: exact_authorized_kind_exemption

### m67_t26_actionsrecorded_1_1

M67-T26. Read E273 incomplete with unresolved action dispositions retained. Preserve every recorded or unresolved action and publish partial result. The M68 obligation remains subject to its own acceptance rule.

Pre: incomplete_retains_unresolved_action_owners

### m67_t12_reviewed_2_1

M67-T12. Record each finding disposition and publish E267 only for an explicit newly authorised improvement request with exact scope and immutable evidence. A work proposal for M01 is a delegated request.

Pre: every_finding_accounted_with_exact_new_improvement

## States

| State | Description |
|---|---|
| Due | One pinned period awaits its exact exclusive claimant |
| Collecting | The independent assessor gathers exact attributable evidence |
| Evaluating | The evidence cut is sealed and coverage decisions are pinned |
| Drafted | Findings, uncertainty and their immutable cut are recorded |
| Reviewed | A qualified independent review or exact approved exemption is recorded |
| ActionsRecorded | Every finding has an owner and disposition |
| Completed | One verified artifact and its complete action accounting are published |
| Incomplete | Named gaps and remaining custody are preserved |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Due | Collecting | m67_t02_due_1_1 | independent_assessor_has_exclusive_period_claim | |
| Due | Due | m67_t03_due_1_1 | independent_claim_not_proved | |
| Collecting | Evaluating | m67_t04_collecting_1_1 | attributable_evidence_and_coverage_sufficient | |
| Collecting | Collecting | m67_t05_collecting_1_1 | evidence_not_attributable | |
| Collecting | Collecting | m67_t06_collecting_1_1 | coverage_insufficient_or_unknown | |
| Evaluating | Drafted | m67_t07_evaluating_1_1 | grounded_findings_and_explicit_uncertainty | |
| Evaluating | Evaluating | m67_t08_evaluating_1_1 | finding_evidence_or_uncertainty_missing | |
| Drafted | Reviewed | m67_t09_drafted_1_1 | independent_review_accepted_exact_draft | |
| Drafted | Evaluating | m67_t10_drafted_1_1 | independent_review_requests_changes | |
| Reviewed | ActionsRecorded | m67_t12_reviewed_1_1 | every_finding_accounted_with_no_new_improvement | |
| Reviewed | Reviewed | m67_t13_reviewed_1_1 | missing_finding_disposition | |
| ActionsRecorded | Completed | m67_t14_actionsrecorded_1_1 | complete_reference_and_reviewed_artifact | |
| Due | Incomplete | m67_t15_due_1_1 | incomplete_reason_and_retention_recorded | |
| Collecting | Incomplete | m67_t15_collecting_1_1 | incomplete_reason_and_retention_recorded | |
| Evaluating | Incomplete | m67_t15_evaluating_1_1 | incomplete_reason_and_retention_recorded | |
| Drafted | Incomplete | m67_t15_drafted_1_1 | incomplete_reason_and_retention_recorded | |
| Reviewed | Incomplete | m67_t15_reviewed_1_1 | incomplete_reason_and_retention_recorded | |
| ActionsRecorded | ActionsRecorded | m67_t16_actionsrecorded_1_1 | incomplete_would_discard_action_custody | |
| Due | Due | m67_t17_due_1_1 | overdue_does_not_close | |
| Collecting | Collecting | m67_t17_collecting_1_1 | overdue_does_not_close | |
| Evaluating | Evaluating | m67_t17_evaluating_1_1 | overdue_does_not_close | |
| Drafted | Drafted | m67_t17_drafted_1_1 | overdue_does_not_close | |
| Reviewed | Reviewed | m67_t17_reviewed_1_1 | overdue_does_not_close | |
| ActionsRecorded | ActionsRecorded | m67_t17_actionsrecorded_1_1 | overdue_does_not_close | |
| Collecting | Collecting | m67_t18_collecting_1_1 | in_scope_before_or_after_cut | |
| Collecting | Collecting | m67_t18_collecting_1_2 | in_scope_before_or_after_cut | |
| Collecting | Collecting | m67_t18_collecting_2_1 | in_scope_before_or_after_cut | |
| Collecting | Collecting | m67_t18_collecting_3_1 | in_scope_before_or_after_cut | |
| Collecting | Collecting | m67_t18_collecting_4_1 | in_scope_before_or_after_cut | |
| Evaluating | Evaluating | m67_t18_evaluating_1_1 | in_scope_before_or_after_cut | |
| Evaluating | Evaluating | m67_t18_evaluating_1_2 | in_scope_before_or_after_cut | |
| Evaluating | Evaluating | m67_t18_evaluating_2_1 | in_scope_before_or_after_cut | |
| Evaluating | Evaluating | m67_t18_evaluating_3_1 | in_scope_before_or_after_cut | |
| Evaluating | Evaluating | m67_t18_evaluating_4_1 | in_scope_before_or_after_cut | |
| Collecting | Collecting | m67_t19_collecting_1_1 | exact_claim_failed | |
| Collecting | Collecting | m67_t19_collecting_2_1 | exact_assessor_generation_ended | |
| Evaluating | Evaluating | m67_t19_evaluating_1_1 | exact_claim_failed | |
| Evaluating | Evaluating | m67_t19_evaluating_2_1 | exact_assessor_generation_ended | |
| Drafted | Drafted | m67_t19_drafted_1_1 | exact_claim_failed | |
| Drafted | Drafted | m67_t19_drafted_2_1 | exact_assessor_generation_ended | |
| Reviewed | Reviewed | m67_t19_reviewed_1_1 | exact_claim_failed | |
| Reviewed | Reviewed | m67_t19_reviewed_2_1 | exact_assessor_generation_ended | |
| ActionsRecorded | ActionsRecorded | m67_t19_actionsrecorded_1_1 | exact_claim_failed | |
| ActionsRecorded | ActionsRecorded | m67_t19_actionsrecorded_2_1 | exact_assessor_generation_ended | |
| Due | Due | m67_t20_due_1_1 | same_declared_period_already_held | |
| Due | Due | m67_t23_due_1_1 | next_period_declaration_changed | |
| Collecting | Collecting | m67_t23_collecting_1_1 | next_period_declaration_changed | |
| Evaluating | Evaluating | m67_t23_evaluating_1_1 | next_period_declaration_changed | |
| Drafted | Drafted | m67_t23_drafted_1_1 | next_period_declaration_changed | |
| Reviewed | Reviewed | m67_t23_reviewed_1_1 | next_period_declaration_changed | |
| ActionsRecorded | ActionsRecorded | m67_t23_actionsrecorded_1_1 | next_period_declaration_changed | |
| Due | Due | m67_t24_due_1_1 | matching_run_started | |
| Due | Due | m67_t24_due_2_1 | matching_run_claimed | |
| Collecting | Collecting | m67_t24_collecting_1_1 | matching_run_started | |
| Collecting | Collecting | m67_t24_collecting_2_1 | matching_run_claimed | |
| Evaluating | Evaluating | m67_t24_evaluating_1_1 | matching_run_started | |
| Evaluating | Evaluating | m67_t24_evaluating_2_1 | matching_run_claimed | |
| Drafted | Drafted | m67_t24_drafted_1_1 | matching_run_started | |
| Drafted | Drafted | m67_t24_drafted_2_1 | matching_run_claimed | |
| Reviewed | Reviewed | m67_t24_reviewed_1_1 | matching_run_started | |
| Reviewed | Reviewed | m67_t24_reviewed_2_1 | matching_run_claimed | |
| ActionsRecorded | ActionsRecorded | m67_t24_actionsrecorded_1_1 | matching_run_started | |
| ActionsRecorded | ActionsRecorded | m67_t24_actionsrecorded_2_1 | matching_run_claimed | |
| Drafted | Reviewed | m67_t25_drafted_1_1 | exact_authorized_kind_exemption | |
| ActionsRecorded | Incomplete | m67_t26_actionsrecorded_1_1 | incomplete_retains_unresolved_action_owners | |
| Reviewed | ActionsRecorded | m67_t12_reviewed_2_1 | every_finding_accounted_with_exact_new_improvement | |

## Admission and replay

- A valid original E244 starts Due. T11 refuses unsupported schema, wrong issuer, incorrect kind policy or wrong exact draft/cut during ingress before reduction. T21 reads prior receipt; T22 records permitted historical information after terminal state.
- E490 denotes the same catalogue kind across versions. Only the published approved version with the controller issuer and exact authorized kind-policy scope selects T25. The previous codec can admit qualified independent review but cannot accept an exemption.

- **M67-T01** (none). E244 `schedule.due` for an assessment job. Scheduler. G67-1. Due. Create the assessment for the period
- **M67-T11** Drafted. E490 with invalid version, issuer, assessment kind, draft, cut or exemption authorization. Board validation of authenticated ingress. G67-7 or G67-11 false or unknown as applicable. Drafted. refuse with exact compatibility/authority finding; preserve draft and outstanding review
- **M67-T21** any. any event already processed. any. duplicate. same. None
- **M67-T22** Completed, Incomplete. any. any. same. Refuse. A follow-up is a new assessment

## Authority and scope

- Owner: dev-team assessment protocol (team-retro and department-health skills); Board supplies the evidence. The assessor is a separate session from the coordinator it assesses.
- Subject: one scheduled assessment for one scope and period. Identity: assessment id from the Board schedule controller (job id plus period).
- Initial state: Due.
- Terminal states: Completed, Incomplete.

## Guard evidence catalogue

- **G67-1 correct period**. The job is declared, and no assessment exists for this job and period. Board schedule controller. Refuse
- **G67-2 exclusive claim**. This run holds M57's claim. M57 record. Refuse
- **G67-3 assessor independent**. The assessor session is not the role being assessed. Runtime role assignment (identity 9). Refuse
- **G67-4 attributable evidence**. Every item in the cut names its source record. Journal, M64, tracker. Refuse
- **G67-5 coverage**. The cut covers the scope and period to the declared minimum, with every gap stated. T1 coverage on each reading. Treated as false
- **G67-6 findings grounded**. Every finding cites evidence in the cut and states its uncertainty. The draft. Refuse
- **G67-7 reviewer independent**. Named reviewer session and generation differ from both the assessor and assessed assignment and hold the correct review grant for the exact draft and cut. Runtime M27 and M29 role binding. Refuse
- **G67-8 every finding accounted**. Each finding has an action with an owner, or a recorded "no action". Action list. Refuse
- **G67-9 actions exist**. Each referenced action exists (ticket, improvement, decision request) and the publication snapshot joins the exact reviewed draft with its complete owner and disposition table. M01, M66, M23 records. Stay ActionsRecorded
- **G67-10 reason given**. The owner states why it cannot complete. Payload. Refuse
- **G67-11 declared exemption**. Exact approved assessment-kind revision explicitly exempts review; the approved catalogue and installed codec support the controller-issued E490 `not_required` variant; authenticated Board assessment controller binds the exact assessment/draft, approved kind policy revision, sealed evidence cut and stated exemption reason.. dev-team kind declaration; SWM-1546 approved catalogue and installed Board schema/issuer readback. stay Drafted with named version/kind/issuer/receipt finding until independent review or compatible authorized exemption

## Operating clocks

- **Assessment due date**. M57 scheduler. Exact `period.start`, `period.end` and `due_at` from the approved job declaration. Light/full/department assessment kinds can pin different schedule rules. No default schedule or coverage value. E244 opens Due and E248 records an unresolved duty.
- **Source coverage and freshness**. M64 and provider owners. Declare finite freshness per source/series, minimum sampling/period coverage and measurement window in the pinned assessment kind. Missing values cause G67-5 refusal. An elapsed source deadline creates a named gap or Incomplete, never a complete fact.

## Decision and compatibility notes



## Protected operating records

`Assessment` carries the stable job/period key and Board assessment revision. The evidence cut includes precise UTC instant boundaries with fixed offset, governing source revisions and record IDs, coverage numerator/denominator with per-source units, and the reason for each excluded or uncertain source. Draft findings bind finding ID, exact draft and cut, supporting EvidenceRefs and uncertainty. Each `FindingAction` is `action(action_ref, accountable_principal)` or `no_action(reason)`. The versioned `ReviewExemption` binds the approved kind and kind-policy revision, exact draft and evidence cut, and exemption reason. Old wire shapes and unapproved issuer/kind combinations cannot satisfy it.

## Actor authority

- **assessment_owner** Assessment owner. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **assigned_assessor** Assigned assessor. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **assigned_assessor_through_board** Assigned assessor through Board. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **authorized_owner** Authorized owner. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_analysis** Board analysis. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **board_assessment_controller_published_approved_revision_only** Board assessment controller (published approved revision only). The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **coordinator** Coordinator. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **independent_reviewer_of_the_assessment** Independent reviewer of the assessment. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **native_session_owner** Native session owner. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **scheduled_worker** Scheduled worker. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **scheduler** Scheduler. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.
- **service_or_program_owner** Service or program owner. The referenced contract identifies the accountable authority; use the exact authenticated issuer, bound subject, deployment scope and revision on each operation.

## Qualification and migration

- **dev-team team-retro skill (light tick, full retro, loops)**. Kept as method. Audit 01 row 6: no requirement or process of its own; this table is that process
- **dev-team department-health skill and `department-monitoring.md`**. Kept as measures (M64) and as an assessment kind here
- **Old E490 schema plus controller `not_required`**. Stay Drafted; report incompatible version.
- **Compatible E490 draft schema and matching exemption, catalogue approval absent**. Stay Drafted; report unapproved catalogue scope.
- **Approved new schema, matching independently authorised controller, exact approved exempt kind policy, draft and sealed cut**. T25 records explicit exemption and enters Reviewed.
- **Approved schema with reviewer asserting exemption, controller asserting acceptance, or another kind/draft/cut**. Stay Drafted; report issuer or scope mismatch.
- **Old compatible E490 independent reviewer accepts exact review-required draft**. T09 records review; no dependence on exemption support.
- **Self-review, stale reviewed head or absent disposition**. Do not advance to Reviewed. An owner may bind independent session evidence.

## Verification

Run FSL 0.4.0 using the [structural prove inputs](formal/prove.json) and the [authority and adverse boundary inputs](formal/e490-boundary/prove.json). They check finite reachability, possible terminal paths and the named safety conditions. Provider and native qualification require independent evidence.
