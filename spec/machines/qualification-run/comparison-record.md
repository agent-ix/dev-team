---
id: qualification_comparison_record
title: M76 sealed qualification comparison
type: value_object
object: value_object
---

# [qualification_comparison_record] M76 sealed qualification comparison

An authorized comparator compares one sealed observation set with the exact pinned generated case manifest. Its immutable result binds the original run ID and revision, exact plan and subject revisions, generator, model and implementation pins, ordered cases, attributable differences, negative controls, and scope coverage. E318's envelope evidence references identify this exact record and its issuer. The move arrays and coverage summarize the original record in its declared order. They carry no substitute row bindings or verdict.

For every case retain its stable machine/row or trace ID, original fixture execution, expected and observed source and target state, effect set and emitted event sequence, guard or control disposition, and originating observation references. A missing or unattributable result is explicitly recorded with its reason. Every negative control retains the expected refusal or counterexample and its actual observed outcome. Verify issuer, run revision, immutable input pins and E317 observation seal before reading any classification.

`Failed` follows any attributable mismatch. When the sealed record has no attributable mismatch, incomplete coverage, a source attribution gap or a control with an unexpected result yields `Inconclusive`. `Passed` requires complete exact coverage, attributable matches, and all expected control results. If the record itself is unavailable, comparison remains pending. No conclusion follows from an unverified summary.

The assurance owner stores the original E319 outcome, scope limits and exact comparison or interruption evidence at the run's recorded revision. A qualified [Quoin E282](ix://agent-ix/quoin/E282) may cite the immutable recorded result for its exact plan, required conformance method and subject. That evidence binding retains the original model and implementation pins and run ID. A different candidate, different original plan or missing approval supplies no method credit.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| comparison | JsonObject | 1..1 | |
| run | JsonObject | 1..1 | |
| run_revision | JsonObject | 1..1 | |
| admitted_scope | JsonObject | 1..1 | |
| original_observation_seal | JsonObject | 1..1 | |
| generated_case_manifest | JsonObject | 1..1 | |
| row_results | JsonObject | 0..* ordered | |
| negative_controls | JsonObject | 0..* ordered | |
| coverage | JsonObject | 1..1 | |
| limitations | JsonObject | 0..* ordered | |
