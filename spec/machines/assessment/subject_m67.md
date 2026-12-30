---
id: subject_m67
title: "M67 Retro and department assessment subject"
type: entity
object: entity
---
# [subject_m67] M67 Retro and department assessment subject

The exact issuer-qualified subject uses FR-020 identities. Revisions and generations are separate inputs to each authority check.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| assessment_id | String | 1..1 | identity |
| kind_policy_revision | String | 1..1 |  |
| scheduled_period | String | 1..1 |  |
| assessor_generation | String | 0..1 |  |
| evidence_cut | String | 0..1 |  |
| draft_revision | String | 0..1 |  |

## Identity evidence

- **assessment_id** Stable scheduler job-and-period subject.
- **kind_policy_revision** Exact approved assessment kind.
- **scheduled_period** Original half-open period and scheduling policy.
- **assessor_generation** Exclusive assigned assessor session generation.
- **evidence_cut** Exact sealed attributable evidence cut.
- **draft_revision** Immutable submitted assessment revision.
