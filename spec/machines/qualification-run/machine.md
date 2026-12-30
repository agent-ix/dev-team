---
id: M76
title: M76 qualification and conformance run
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/dev-team/qualification_run_subject
  - type: references
    target: ix://agent-ix/dev-team/qualification_comparison_record
  - type: consumes
    target: ix://agent-ix/dev-team/E316
  - type: consumes
    target: ix://agent-ix/dev-team/E511
  - type: consumes
    target: ix://agent-ix/ix-runtime/E305
  - type: consumes
    target: ix://agent-ix/ix-runtime/E306
  - type: consumes
    target: ix://agent-ix/ix-runtime/E307
  - type: consumes
    target: ix://agent-ix/ix-runtime/E308
  - type: consumes
    target: ix://agent-ix/ix-runtime/E309
  - type: consumes
    target: ix://agent-ix/ix-runtime/E310
  - type: consumes
    target: ix://agent-ix/ix-runtime/E311
  - type: consumes
    target: ix://agent-ix/ix-runtime/E312
  - type: consumes
    target: ix://agent-ix/ix-runtime/E313
  - type: consumes
    target: ix://agent-ix/ix-runtime/E314
  - type: consumes
    target: ix://agent-ix/ix-runtime/E315
  - type: consumes
    target: ix://agent-ix/dev-team/E317
  - type: consumes
    target: ix://agent-ix/dev-team/E318
  - type: consumes
    target: ix://agent-ix/quoin/E283
  - type: consumes
    target: ix://agent-ix/dev-team/E001
  - type: consumes
    target: ix://agent-ix/dev-team/E512
  - type: consumes
    target: ix://agent-ix/dev-team/E319
  - type: raises
    target: ix://agent-ix/dev-team/E319
  - type: consumes
    target: ix://agent-ix/quoin/E281
operating_contract:
  owner: ix://agent-ix/dev-team/FR-1630
  subject: ix://agent-ix/dev-team/qualification_run_subject
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Defined
  terminal_states: [Recorded]
  actors:
    - id: suite_harness
      authority: ix://agent-ix/dev-team/FR-1630
    - id: sandbox_observer
      authority: ix://agent-ix/ix-runtime/M75
    - id: suite_comparator
      authority: ix://agent-ix/dev-team/FR-1630
    - id: assessment_owner
      authority: ix://agent-ix/quoin/E283
    - id: owning_source_adapter
      authority: ix://agent-ix/dev-team/E001
    - id: suite_supervisor
      authority: ix://agent-ix/dev-team/FR-1630
    - id: assurance_owner
      authority: ix://agent-ix/dev-team/FR-1630
  transitions:
    - id: M76-T03-bind-preparation
      operation: bind_preparation
      event: ix://agent-ix/dev-team/E316
      actor: suite_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T06-bind-execution-start
      operation: bind_execution_start
      event: ix://agent-ix/dev-team/E511
      actor: suite_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T07-retain-e305
      operation: retain_e305
      event: ix://agent-ix/ix-runtime/E305
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T07-retain-e306
      operation: retain_e306
      event: ix://agent-ix/ix-runtime/E306
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T07-retain-e307
      operation: retain_e307
      event: ix://agent-ix/ix-runtime/E307
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T07-retain-e308
      operation: retain_e308
      event: ix://agent-ix/ix-runtime/E308
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T07-retain-e309
      operation: retain_e309
      event: ix://agent-ix/ix-runtime/E309
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T07-retain-e310
      operation: retain_e310
      event: ix://agent-ix/ix-runtime/E310
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T08-retain-e311
      operation: retain_e311
      event: ix://agent-ix/ix-runtime/E311
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T08-retain-e312
      operation: retain_e312
      event: ix://agent-ix/ix-runtime/E312
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T08-retain-e313
      operation: retain_e313
      event: ix://agent-ix/ix-runtime/E313
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T08-retain-e314
      operation: retain_e314
      event: ix://agent-ix/ix-runtime/E314
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T08-retain-e315
      operation: retain_e315
      event: ix://agent-ix/ix-runtime/E315
      actor: sandbox_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T09-seal-original-observations
      operation: seal_original_observations
      event: ix://agent-ix/dev-team/E317
      actor: suite_harness
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T10-record-matching-comparison
      operation: record_matching_comparison
      event: ix://agent-ix/dev-team/E318
      actor: suite_comparator
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T11-record-attributable-mismatch
      operation: record_attributable_mismatch
      event: ix://agent-ix/dev-team/E318
      actor: suite_comparator
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T12-record-incomplete-comparison
      operation: record_incomplete_comparison
      event: ix://agent-ix/dev-team/E318
      actor: suite_comparator
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T13-supersede-defined
      operation: supersede_defined
      event: ix://agent-ix/quoin/E283
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T13-supersede-prepared
      operation: supersede_prepared
      event: ix://agent-ix/quoin/E283
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T13-supersede-executing
      operation: supersede_executing
      event: ix://agent-ix/quoin/E283
      actor: assessment_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T14-pin-changed-prepared
      operation: pin_changed_prepared
      event: ix://agent-ix/dev-team/E001
      actor: owning_source_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T14-pin-changed-executing
      operation: pin_changed_executing
      event: ix://agent-ix/dev-team/E001
      actor: owning_source_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T15-abandon-defined
      operation: abandon_defined
      event: ix://agent-ix/dev-team/E512
      actor: suite_supervisor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T15-abandon-prepared
      operation: abandon_prepared
      event: ix://agent-ix/dev-team/E512
      actor: suite_supervisor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T15-abandon-executing
      operation: abandon_executing
      event: ix://agent-ix/dev-team/E512
      actor: suite_supervisor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T15-abandon-comparing
      operation: abandon_comparing
      event: ix://agent-ix/dev-team/E512
      actor: suite_supervisor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: M76-T16-record-passed
      operation: record_passed
      event: ix://agent-ix/dev-team/E001
      actor: assurance_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/dev-team/E319]
    - id: M76-T16-record-failed
      operation: record_failed
      event: ix://agent-ix/dev-team/E001
      actor: assurance_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/dev-team/E319]
    - id: M76-T16-record-inconclusive
      operation: record_inconclusive
      event: ix://agent-ix/dev-team/E001
      actor: assurance_owner
      guard_mode: clause
      permitted_effects: []
      emitted_events: [ix://agent-ix/dev-team/E319]
  clocks:
    - id: conformance_run_deadline
      authority: ix://agent-ix/dev-team/FR-1630
      starts_on: ix://agent-ix/quoin/E281
      expires_as: ix://agent-ix/dev-team/E512
      duration_rule: ix://agent-ix/dev-team/FR-1630
      cancel_on: [ix://agent-ix/dev-team/E318, ix://agent-ix/quoin/E283, ix://agent-ix/dev-team/E001, ix://agent-ix/dev-team/E512]
    - id: supervisor_heartbeat
      authority: ix://agent-ix/dev-team/FR-1630
      starts_on: ix://agent-ix/dev-team/E511
      expires_as: ix://agent-ix/dev-team/E512
      duration_rule: ix://agent-ix/dev-team/FR-1630
      cancel_on: [ix://agent-ix/dev-team/E317, ix://agent-ix/quoin/E283, ix://agent-ix/dev-team/E001, ix://agent-ix/dev-team/E512]
  guards:
    - clause: PreparationMatchesRun
      evidence:
        - fact: ix://agent-ix/dev-team/E316
          authority: ix://agent-ix/dev-team/E316
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/qualification_run_subject
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: NativeStartFitsFixture
      evidence:
        - fact: ix://agent-ix/dev-team/E511
          authority: ix://agent-ix/dev-team/E511
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/qualification_run_subject
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: OriginalObservationFitsCase
      evidence:
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/qualification_run_subject
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: ObservationManifestCanSeal
      evidence:
        - fact: ix://agent-ix/dev-team/E317
          authority: ix://agent-ix/dev-team/E317
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/qualification_run_subject
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: CompleteComparisonMatches
      evidence:
        - fact: ix://agent-ix/dev-team/E318
          authority: ix://agent-ix/dev-team/E318
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_comparison_record
          authority: ix://agent-ix/dev-team/qualification_comparison_record
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/FR-1630
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: ComparisonHasAttributedMismatch
      evidence:
        - fact: ix://agent-ix/dev-team/E318
          authority: ix://agent-ix/dev-team/E318
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_comparison_record
          authority: ix://agent-ix/dev-team/qualification_comparison_record
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/FR-1630
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: SealedComparisonIncomplete
      evidence:
        - fact: ix://agent-ix/dev-team/E318
          authority: ix://agent-ix/dev-team/E318
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_comparison_record
          authority: ix://agent-ix/dev-team/qualification_comparison_record
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/FR-1630
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: OriginalPlanSuperseded
      evidence:
        - fact: ix://agent-ix/quoin/E283
          authority: ix://agent-ix/quoin/E283
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/qualification_run_subject
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: OriginalPinProvedChanged
      evidence:
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/dev-team/E001
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/qualification_run_subject
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: OriginalInterruptionOrExpiry
      evidence:
        - fact: ix://agent-ix/dev-team/E512
          authority: ix://agent-ix/dev-team/E512
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/qualification_run_subject
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
    - clause: OriginalResultCanRecord
      evidence:
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/dev-team/FR-1630
          freshness_rule: ix://agent-ix/dev-team/FR-020
        - fact: ix://agent-ix/dev-team/qualification_run_subject
          authority: ix://agent-ix/dev-team/qualification_run_subject
          freshness_rule: ix://agent-ix/dev-team/FR-020
      on_unknown: wait-for-evidence
---

# [M76] M76 qualification and conformance run

[FR-1630](FR-1630-qualification-run.md) defines E281 admission, refusal, observation and result qualification. An applicable immutable evidence fact materializes each guard field. An unresolved fact remains unknown. For a sealed comparison, false records a verified lack of the corresponding coverage, attribution or control result. It never represents an unreadable original comparison. An attributable mismatch takes precedence independently of the other flags.

Materialize `comparison_wire_profile_verified` only after the selected original run profile matches the incoming E318 codec and the original comparison cut qualifies under it. Materialize `original_comparison_verified` from that exact cut. For v2, verify the expected and observed decision or refusal, or proved absence, through the authenticated comparator record and exact row evidence. Keep an unreadable comparison unresolved and preserve independently proved differences. V1 retains the original summary and readback.

The supervisor's protected clock and comparison journal determine `comparison_sealed_before_deadline` and `supervisor_stop_can_commit`. Seal admission and independent interruption admission compare the same protected journal revision. A winning interruption commits the fence before E512 delivery. T15 projects that original admission. An earlier reported observation time cannot displace a qualified seal already committed. For run expiry, require authoritative absence of an eligible on-time seal under the compare that commits the fence. A seal strictly before the deadline survives late delivery even if expiry arrives first. An unavailable or conflicting original cut holds with `qualification_deadline_unresolved`.

For T03, T06 and T09, materialize `qualification_fence_absence_verified` only from the current authoritative supervisor journal for the exact run and generation. Compare that read and the expected run revision in the same protected admission. A stale, unavailable or conflicting journal read holds with `qualification_fence_unresolved`. A committed fence blocks with `qualification_fenced` even before E512 changes the projected phase. Exact original observation readback and separately authorized cleanup and transfer preserve the current fence and custody.

The `m76.result_ready` fact is scoped E001 readback from the owning source adapter. The Assurance Owner independently compares the current frozen result, limits, evidence and settled fixture custody, then commits one original E319 outbox with Recorded. Exact E319 readback returns the committed result without another effect or method credit. Apply clock cancellation only after the qualified transition records its result. E001 cancels a clock only through a qualified T14 on the original pinned run. Routine observations retain the clock and its original deadline.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| exact_run_input | Boolean | 0..1 | |
| exact_pins | Boolean | 0..1 | |
| declared_case_coverage | Boolean | 0..1 | |
| controlled_isolation | Boolean | 0..1 | |
| original_clock_binding | Boolean | 0..1 | |
| unelapsed_original_deadline | Boolean | 0..1 | |
| current_run_revision_verified | Boolean | 0..1 | |
| qualification_fence_absence_verified | Boolean | 0..1 | |
| original_case_attribution | Boolean | 0..1 | |
| case_dispositions_complete | Boolean | 0..1 | |
| original_comparison_verified | Boolean | 0..1 | |
| comparison_sealed_before_deadline | Boolean | 0..1 | |
| comparison_wire_profile_verified | Boolean | 0..1 | |
| attributable_mismatch | Boolean | 0..1 | |
| coverage_complete | Boolean | 0..1 | |
| attribution_complete | Boolean | 0..1 | |
| expected_negative_controls | Boolean | 0..1 | |
| plan_supersession_verified | Boolean | 0..1 | |
| original_pin_change_verified | Boolean | 0..1 | |
| supervisor_cause_verified | Boolean | 0..1 | |
| supervisor_stop_can_commit | Boolean | 0..1 | |
| original_result_ready_fact_verified | Boolean | 0..1 | |
| original_frozen_verdict_verified | Boolean | 0..1 | |
| original_result_evidence_verified | Boolean | 0..1 | |
| stated_limits_verified | Boolean | 0..1 | |
| fixture_custody_settled | Boolean | 0..1 | |

## Invariants

### PreparationMatchesRun

```filament
self.exact_run_input = true
  and self.exact_pins = true
  and self.declared_case_coverage = true
  and self.controlled_isolation = true
  and self.current_run_revision_verified = true
  and self.qualification_fence_absence_verified = true
```

### NativeStartFitsFixture

```filament
self.exact_run_input = true
  and self.exact_pins = true
  and self.controlled_isolation = true
  and self.original_clock_binding = true
  and self.unelapsed_original_deadline = true
  and self.current_run_revision_verified = true
  and self.qualification_fence_absence_verified = true
```

### OriginalObservationFitsCase

```filament
self.exact_run_input = true
  and self.original_case_attribution = true
```

### ObservationManifestCanSeal

```filament
self.exact_run_input = true
  and self.case_dispositions_complete = true
  and self.current_run_revision_verified = true
  and self.qualification_fence_absence_verified = true
```

### CompleteComparisonMatches

```filament
self.exact_run_input = true
  and self.original_comparison_verified = true
  and self.comparison_sealed_before_deadline = true
  and self.comparison_wire_profile_verified = true
  and self.attributable_mismatch = false
  and self.coverage_complete = true
  and self.attribution_complete = true
  and self.expected_negative_controls = true
```

### ComparisonHasAttributedMismatch

```filament
self.exact_run_input = true
  and self.original_comparison_verified = true
  and self.comparison_sealed_before_deadline = true
  and self.comparison_wire_profile_verified = true
  and self.attributable_mismatch = true
```

### SealedComparisonIncomplete

```filament
self.exact_run_input = true
  and self.original_comparison_verified = true
  and self.comparison_sealed_before_deadline = true
  and self.comparison_wire_profile_verified = true
  and self.attributable_mismatch = false
  and (self.coverage_complete = false or self.attribution_complete = false or self.expected_negative_controls = false)
```

### OriginalPlanSuperseded

```filament
self.exact_run_input = true
  and self.plan_supersession_verified = true
```

### OriginalPinProvedChanged

```filament
self.exact_run_input = true
  and self.original_pin_change_verified = true
```

### OriginalInterruptionOrExpiry

```filament
self.exact_run_input = true
  and self.original_clock_binding = true
  and self.supervisor_cause_verified = true
  and self.supervisor_stop_can_commit = true
```

### OriginalResultCanRecord

```filament
self.exact_run_input = true
  and self.current_run_revision_verified = true
  and self.original_result_ready_fact_verified = true
  and self.original_frozen_verdict_verified = true
  and self.original_result_evidence_verified = true
  and self.stated_limits_verified = true
  and self.fixture_custody_settled = true
```

## Operations

### bind_preparation

Source M76-T03. Read the exact generated case manifest, suite capabilities, immutable pins and isolated fixture proof. Bind preparation under the original run by comparing the current revision and authoritative unfenced journal together.

Pre: PreparationMatchesRun

### bind_execution_start

Source M76-T06. Verify the prepared run and current isolated fixture authority. Before admitting execution, compare the current run revision and authoritative unfenced journal in the same decision as the original deadline and proved current supervisor time. Record the exact start and immutable deadline references.

Pre: NativeStartFitsFixture

### retain_e305

Source M76-T07. Record the exact independently attributed fixture observation in the original case.

Pre: OriginalObservationFitsCase

### retain_e306

Source M76-T07. Record the exact independently attributed fixture observation in the original case.

Pre: OriginalObservationFitsCase

### retain_e307

Source M76-T07. Record the exact independently attributed fixture observation in the original case.

Pre: OriginalObservationFitsCase

### retain_e308

Source M76-T07. Record the exact independently attributed fixture observation in the original case.

Pre: OriginalObservationFitsCase

### retain_e309

Source M76-T07. Record the exact independently attributed fixture observation in the original case.

Pre: OriginalObservationFitsCase

### retain_e310

Source M76-T07. Record the exact independently attributed fixture observation in the original case.

Pre: OriginalObservationFitsCase

### retain_e311

Source M76-T08. Record the original fault and its effect on coverage without advancing any unrelated case.

Pre: OriginalObservationFitsCase

### retain_e312

Source M76-T08. Record the original fault and its effect on coverage without advancing any unrelated case.

Pre: OriginalObservationFitsCase

### retain_e313

Source M76-T08. Record the original fault and its effect on coverage without advancing any unrelated case.

Pre: OriginalObservationFitsCase

### retain_e314

Source M76-T08. Record the original fault and its effect on coverage without advancing any unrelated case.

Pre: OriginalObservationFitsCase

### retain_e315

Source M76-T08. Record the original fault and its effect on coverage without advancing any unrelated case.

Pre: OriginalObservationFitsCase

### seal_original_observations

Source M76-T09. Compare the current revision and authoritative unfenced journal before sealing the original case results, not-run reasons and evidence references. Preserve coverage and original source sequences.

Pre: ObservationManifestCanSeal

### record_matching_comparison

Source M76-T10. Record the exact on-time verdict after verifying complete attributable matching coverage and the expected result for every negative control.

Pre: CompleteComparisonMatches

### record_attributable_mismatch

Source M76-T11. Record every attributable mismatch from the exact on-time seal. Missing attribution on another case and unexpected control results cannot override the failure.

Pre: ComparisonHasAttributedMismatch

### record_incomplete_comparison

Source M76-T12. Record verified missing coverage, provenance or control results in an exact on-time sealed comparison with no attributable mismatch.

Pre: SealedComparisonIncomplete

### supersede_defined

Source M76-T13. Record the authoritative supersession of the exact admitted plan revision. Retain original run pins, observations and fixture custody.

Pre: OriginalPlanSuperseded

### supersede_prepared

Source M76-T13. Record the authoritative supersession of the exact admitted plan revision. Retain original run pins, observations and fixture custody.

Pre: OriginalPlanSuperseded

### supersede_executing

Source M76-T13. Record the authoritative supersession of the exact admitted plan revision. Retain original run pins, observations and fixture custody.

Pre: OriginalPlanSuperseded

### pin_changed_prepared

Source M76-T14. Bind the authoritative source comparison of the admitted revision and its exact replacement. Retain the original run and its fixture disposition.

Pre: OriginalPinProvedChanged

### pin_changed_executing

Source M76-T14. Bind the authoritative source comparison of the admitted revision and its exact replacement. Retain the original run and its fixture disposition.

Pre: OriginalPinProvedChanged

### abandon_defined

Source M76-T15. Project the original winning interruption and its existing fence, or commit the qualified expiry and its fence once. Retain unresolved fixture custody.

Pre: OriginalInterruptionOrExpiry

### abandon_prepared

Source M76-T15. Project the original winning interruption and its existing fence, or commit the qualified expiry and its fence once. Retain unresolved fixture custody.

Pre: OriginalInterruptionOrExpiry

### abandon_executing

Source M76-T15. Project the original winning interruption and its existing fence, or commit the qualified expiry and its fence once. Retain unresolved fixture custody.

Pre: OriginalInterruptionOrExpiry

### abandon_comparing

Source M76-T15. Reread the protected journal. Project an originally committed winning interruption and its existing fence. A qualified on-time seal keeps Comparing for original E318 readback. A run expiry commits its fence only after the same compare proves no eligible seal. Retain unresolved fixture custody.

Pre: OriginalInterruptionOrExpiry

### record_passed

Source M76-T16. Qualify the owning source adapter's original result-ready readback. The Assurance Owner compares the frozen verdict, evidence, limits, exact settled custody and current run revision. Commit Recorded and the single original E319 outbox together.

Pre: OriginalResultCanRecord

### record_failed

Source M76-T16. Qualify the owning source adapter's original result-ready readback. The Assurance Owner compares the frozen verdict, evidence, limits, exact settled custody and current run revision. Commit Recorded and the single original E319 outbox together.

Pre: OriginalResultCanRecord

### record_inconclusive

Source M76-T16. Qualify the owning source adapter's original result-ready readback. The Assurance Owner compares the frozen verdict, evidence, limits, exact settled custody and current run revision. Commit Recorded and the single original E319 outbox together.

Pre: OriginalResultCanRecord

## States

| State | Description |
|---|---|
| Defined | Exact admitted plan and pinned run. |
| Prepared | Declared cases and isolation verified. |
| Executing | Original qualification attempt and custody active. |
| Comparing | Original observations sealed for the exact run. |
| Passed | Frozen complete and matching result. |
| Failed | Frozen attributable mismatch. |
| Inconclusive | Frozen incomplete or interrupted result with its limits. |
| Recorded | Original result and fixture disposition are durable. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Defined | Prepared | bind_preparation | PreparationMatchesRun | |
| Prepared | Executing | bind_execution_start | NativeStartFitsFixture | |
| Executing | Executing | retain_e305 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e306 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e307 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e308 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e309 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e310 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e311 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e312 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e313 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e314 | OriginalObservationFitsCase | |
| Executing | Executing | retain_e315 | OriginalObservationFitsCase | |
| Executing | Comparing | seal_original_observations | ObservationManifestCanSeal | |
| Comparing | Passed | record_matching_comparison | CompleteComparisonMatches | |
| Comparing | Failed | record_attributable_mismatch | ComparisonHasAttributedMismatch | |
| Comparing | Inconclusive | record_incomplete_comparison | SealedComparisonIncomplete | |
| Defined | Inconclusive | supersede_defined | OriginalPlanSuperseded | |
| Prepared | Inconclusive | supersede_prepared | OriginalPlanSuperseded | |
| Executing | Inconclusive | supersede_executing | OriginalPlanSuperseded | |
| Prepared | Inconclusive | pin_changed_prepared | OriginalPinProvedChanged | |
| Executing | Inconclusive | pin_changed_executing | OriginalPinProvedChanged | |
| Defined | Inconclusive | abandon_defined | OriginalInterruptionOrExpiry | |
| Prepared | Inconclusive | abandon_prepared | OriginalInterruptionOrExpiry | |
| Executing | Inconclusive | abandon_executing | OriginalInterruptionOrExpiry | |
| Comparing | Inconclusive | abandon_comparing | OriginalInterruptionOrExpiry | |
| Passed | Recorded | record_passed | OriginalResultCanRecord | ix://agent-ix/dev-team/E319 |
| Failed | Recorded | record_failed | OriginalResultCanRecord | ix://agent-ix/dev-team/E319 |
| Inconclusive | Recorded | record_inconclusive | OriginalResultCanRecord | ix://agent-ix/dev-team/E319 |

## Reachability

```mermaid
stateDiagram-v2
    [*] --> Defined: E281
    Defined --> Prepared: E316
    Prepared --> Executing: E511
    Executing --> Comparing: E317
    Comparing --> Passed: complete match
    Comparing --> Failed: attributable mismatch
    Comparing --> Inconclusive: verified gaps
    Defined --> Inconclusive: superseded or abandoned
    Prepared --> Inconclusive: original pin or run disposition
    Executing --> Inconclusive: original pin or run disposition
    Passed --> Recorded: result-ready E001 / E319 outbox
    Failed --> Recorded: result-ready E001 / E319 outbox
    Inconclusive --> Recorded: result-ready E001 / E319 outbox
    Recorded --> [*]
```

The bounded [FSL model](formal/model.fsl) and [run request](formal/run.json) cover all eight phases, their progress and interruption paths, the independent D-123 mismatch and the exact-record replay rules. The verdict claims begin with an already admitted, authenticated comparison. The typed guard and owner codec govern wire-profile admission.
