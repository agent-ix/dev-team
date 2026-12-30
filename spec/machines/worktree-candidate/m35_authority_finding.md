---
id: m35_authority_finding
title: "M35 authority finding"
type: event
object: event
---
# [m35_authority_finding] M35 authority finding

Internal trigger reference into the exact authenticated owning ledger for [M35](machine_m35.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Board delivery controller. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m35_t22_mergeobserved_1_1 requires BoundActualMergeAndProtectedAuthorityFails.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| candidate_ref | String | 1..1 | |
| merge_readback_ref | String | 1..1 | |
| case_revision | String | 1..1 | |
| binding_generation | String | 1..1 | |
| finding_ref | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "record_id",
    "subject_ref",
    "authority_ref",
    "owner_revision",
    "candidate_ref",
    "merge_readback_ref",
    "case_revision",
    "binding_generation",
    "finding_ref"
  ],
  "properties": {
    "occurred_at": {
      "type": "string",
      "format": "date-time"
    },
    "record_id": {
      "type": "string",
      "minLength": 1
    },
    "subject_ref": {
      "type": "string",
      "minLength": 1
    },
    "authority_ref": {
      "type": "string",
      "minLength": 1
    },
    "owner_revision": {
      "type": "string",
      "minLength": 1
    },
    "evidence_refs": {
      "type": "array",
      "items": {
        "type": "string",
        "minLength": 1
      },
      "uniqueItems": true
    },
    "candidate_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact verified affected PR and repository"
    },
    "merge_readback_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original GitHub E201"
    },
    "case_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Protected case revision of checked authority"
    },
    "binding_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Worktree custody generation"
    },
    "finding_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact proven mismatch or authoritative disposition failure"
    }
  },
  "additionalProperties": false
}
```
