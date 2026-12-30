---
id: qualification_comparison_record
title: M76 sealed qualification comparison
type: value_object
object: value_object
---

# [qualification_comparison_record] M76 sealed qualification comparison

An authorized comparator compares one sealed observation set with the exact pinned generated case manifest. Its immutable result binds the original run ID and revision, exact plan and subject revisions, generator, model and implementation pins, ordered cases, attributable differences, negative controls, and scope coverage. E318 v1 identifies this exact record and its issuer through the envelope evidence references while its move arrays retain their original summary. E318 v2 identifies it through `comparator_cut.record` and the same verified sealed E317 and expected manifest. Its attributable row evidence resolves the original declared and observed outcome, including any named refusal, under the existing `EvidenceRef` binding. The original version and evidence survive replay unchanged.

For every case retain its stable machine/row or trace ID, original fixture execution, expected and observed decision and named refusal where applicable, source and target state, effect set and emitted event sequence, guard or control disposition, and originating observation references. A missing or unattributable result is explicitly recorded with its reason. Every negative control retains the expected refusal or counterexample and its actual observed outcome. Verify issuer, run revision, immutable input pins and E317 observation seal before reading any classification.

The original cut binds the comparator seal tick to the run's supervisor, monotonic domain, generation, and original deadline. The protected journal admits a seal strictly before that deadline and compares the same revision as the independent interruption admission and fence. A winning interruption bars the seal even when its delivery is delayed. A qualifying seal already committed keeps its precedence when an observation of an earlier interruption arrives without an original winning admission. Run-deadline expiry reads the same journal and preserves an original on-time seal on delayed delivery. Missing or conflicting clock or journal evidence holds with `qualification_deadline_unresolved`.

On an admissible comparison cut, `Failed` follows any attributable mismatch. E318 v2 uses the authenticated comparator cut and original row evidence references to verify expected and actual decision or refusal. A changed named refusal or authoritative proof of absence is decisive even when state, effects and events agree. Missing or unreadable evidence leaves that comparison unresolved and preserves any independently proved mismatch. V1 keeps its original summary and evidence readback. With no attributable mismatch in an admissible sealed record, incomplete coverage, a source attribution gap or an unexpected control yields `Inconclusive`. `Passed` requires complete exact coverage, attributable matches, and all expected control results. An unavailable sealed record holds the comparison.

The assurance owner stores the original E319 outcome, scope limits and exact comparison or interruption evidence at the run's recorded revision. A qualified [Quoin E282](ix://agent-ix/quoin/E282) may cite the immutable recorded result for its exact plan, required conformance method and subject. That evidence binding retains the original model and implementation pins and run ID. Quoin establishes v2 method fit by joining the original mismatch to the required pinned case manifest. A different candidate, different original plan or missing approval supplies no method credit.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| comparison | JsonObject | 1..1 | |
| run | JsonObject | 1..1 | |
| run_revision | JsonObject | 1..1 | |
| admitted_scope | JsonObject | 1..1 | |
| original_observation_seal | JsonObject | 1..1 | |
| original_supervisor_deadline | JsonObject | 1..1 | |
| original_seal_tick | JsonObject | 1..1 | |
| generated_case_manifest | JsonObject | 1..1 | |
| row_results | JsonObject | 0..* ordered | |
| negative_controls | JsonObject | 0..* ordered | |
| coverage | JsonObject | 1..1 | |
| limitations | JsonObject | 0..* ordered | |
