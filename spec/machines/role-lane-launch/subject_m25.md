---
id: subject_m25
title: "M25 Role lane and launch subject"
type: entity
object: entity
---
# [subject_m25] M25 Role lane and launch subject

The exact issuer-qualified subject uses FR-020 identities. Revisions and generations are separate inputs to each authority check.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| launch_id | String | 1..1 | identity |
| lane_address | String | 1..1 |  |
| program_revision | String | 1..1 |  |
| role_definition_revision | String | 1..1 |  |
| home_ref | String | 1..1 |  |
| pane_ref | String | 1..1 |  |
| native_generation | String | 0..1 |  |

## Identity evidence

- **launch_id** RoleLaunch issuer-qualified attempt.
- **lane_address** Full program lane.
- **program_revision** Pinned Board program revision.
- **role_definition_revision** Approved role contract.
- **home_ref** Canonical role home and generated-file readback.
- **pane_ref** Exact native pane and process generation.
- **native_generation** Original or newly allocated session generation.
