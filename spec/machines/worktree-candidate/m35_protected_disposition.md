---
id: m35_protected_disposition
title: "M35 protected disposition"
type: event
object: event
---
# [m35_protected_disposition] M35 protected disposition

Internal trigger reference into the exact authenticated owning ledger for [M35](machine_m35.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Board delivery controller. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m35_t21_mergeobserved_1_1 requires ExactProtectedCommittedMergeAndCandidateBinding. `merge_readback_ref` resolves to the original GitHub E201. `case_commit_ref` resolves to the original owning Board commit with the E161 outbox from M31-T19, projected by the M29 Board decision adapter. The controller reads both under the same merge intent, candidate, current case and custody compare. An E161 delivered on its own cannot trigger this local operation.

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
| case_revision | String | 1..1 | |
| binding_generation | String | 1..1 | |
| assignment_epoch | String | 1..1 | |
| merge_intent_ref | String | 1..1 | |
| merge_readback_ref | String | 1..1 | |
| case_commit_ref | String | 1..1 | |
| custody_ref | String | 1..1 | |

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
    "case_revision",
    "binding_generation",
    "assignment_epoch",
    "merge_intent_ref",
    "merge_readback_ref",
    "case_commit_ref",
    "custody_ref"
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
      "description": "Exact immutable repository, PR, base/target and frozen head"
    },
    "case_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Protected Board authorized case revision"
    },
    "binding_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Exact worktree generation"
    },
    "assignment_epoch": {
      "type": "string",
      "minLength": 1,
      "description": "Authorized ownership epoch"
    },
    "merge_intent_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original M31 merge intent and claim"
    },
    "merge_readback_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original GitHub E201"
    },
    "case_commit_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original owning Board commit and exact E161 outbox for that merge"
    },
    "custody_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact current worktree custody"
    }
  },
  "additionalProperties": false
}
```
