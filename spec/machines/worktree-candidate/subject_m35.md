---
id: subject_m35
title: "M35 Worktree and candidate subject"
type: entity
object: entity
---
# [subject_m35] M35 Worktree and candidate subject

The exact issuer-qualified subject uses FR-020 identities. Revisions and generations are separate inputs to each authority check.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| worktree_id | String | 1..1 | identity |
| repository_id | String | 1..1 |  |
| binding_generation | String | 1..1 |  |
| case_revision | String | 1..1 |  |
| candidate_ref | String | 0..1 |  |
| source_revision | String | 0..1 |  |

## Identity evidence

- **worktree_id** Immutable Board worktree ID.
- **repository_id** Exact repository authority and issued ID.
- **binding_generation** Current worktree binding generation.
- **case_revision** Exact protected change case revision.
- **candidate_ref** Bound PR, base, target and frozen head.
- **source_revision** Accepted source revision for build verification.
