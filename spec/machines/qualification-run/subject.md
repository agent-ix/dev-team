---
id: qualification_run_subject
title: M76 qualification run subject
type: entity
object: entity
---

# [qualification_run_subject] M76 qualification run subject

The assurance suite allocates one issuer-qualified run ID for each admitted attempt. Its plan, subject, model, implementation, generator, suite and fixture identity are immutable after admission. The suite advances the run revision with each protected state change and retains the original authority, source and fixture dispositions. A compare or record operation joins the same run identity and expected revision before writing any result.

The exact suite definition includes the scope of allowed infrastructure and controlled adapters, supported capability versions, stable result store and pinned heartbeat and run deadline policy. Resolve each reference from the named issuing authority. A repository name or fixture label alone supplies no evidence of authority, isolation or tool version.

## Result-ready fact

The owning source adapter supplies `m76.result_ready` through E001. Its `fact_key` scopes the exact issuer-qualified run, frozen verdict and fixture set. Its `revision` cites the immutable original custody disposition. Its `value` identifies the authenticated cleanup or authorized transfer receipt, original fixture execution and current custody owner, frozen outcome and expected run revision, and the exact frozen limits and outcome evidence references. Its `coverage` identifies any unresolved part of those reads. A cleanup request or a missing receipt does not settle custody. The Assurance Owner verifies this fact and compares the current run revision before the T16 result/outbox commit.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| run_id | String | 1..1 | identity |
| run_revision | JsonObject | 1..1 | |
| original_admission | JsonObject | 1..1 | |
| plan | JsonObject | 1..1 | |
| plan_revision | JsonObject | 1..1 | |
| governed_subject | JsonObject | 1..1 | |
| governed_subject_revision | JsonObject | 1..1 | |
| required_method | JsonObject | 1..1 | |
| comparison_wire_profile | String | 1..1 | |
| model_revision | JsonObject | 1..1 | |
| implementation_revision | JsonObject | 1..1 | |
| generator_revision | JsonObject | 1..1 | |
| suite_definition | JsonObject | 1..1 | |
| suite_revision | JsonObject | 1..1 | |
| fixture_set | JsonObject | 1..1 | |
| clock_policy_revision | JsonObject | 1..1 | |
| supervisor_generation | JsonObject | 1..1 | |
| run_deadline | JsonObject | 1..1 | |
| heartbeat_deadline | JsonObject | 0..1 | |
| generated_manifest | JsonObject | 0..1 | |
| sealed_observation_set | JsonObject | 0..1 | |
| comparison_record | JsonObject | 0..1 | |
| supervisor_comparison_cut | JsonObject | 0..1 | |
| original_result | JsonObject | 0..1 | |
| original_result_outbox | JsonObject | 0..1 | |
| fixture_custody_disposition | JsonObject | 0..1 | |
