---
id: m35_binding_commit_request
title: "Exact initial worktree binding compare"
type: event
object: event
---
# [m35_binding_commit_request] Exact initial worktree binding compare

The Board worktree controller accepts this request for the original verified checkout and exact current assignment. Only its successful protected compare publishes E184. A received E184 only projects the original commit.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| authority_ref | String | 1..1 | |
| worktree_ref | String | 1..1 | |
| verified_created_receipt | String | 1..1 | |
| assignment_scope_ref | String | 1..1 | |
| child_reservation_ref | String | 1..1 | |
| child_generation_ref | String | 1..1 | |
| candidate_path_ref | String | 1..1 | |
| binding_compare_revision | String | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": [
    "occurred_at",
    "record_id",
    "subject_ref",
    "owner_revision",
    "authority_ref",
    "worktree_ref",
    "verified_created_receipt",
    "assignment_scope_ref",
    "child_reservation_ref",
    "child_generation_ref",
    "candidate_path_ref",
    "binding_compare_revision"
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
    "owner_revision": {
      "type": "string",
      "minLength": 1
    },
    "authority_ref": {
      "type": "string",
      "minLength": 1
    },
    "worktree_ref": {
      "type": "string",
      "minLength": 1
    },
    "verified_created_receipt": {
      "type": "string",
      "minLength": 1
    },
    "assignment_scope_ref": {
      "type": "string",
      "minLength": 1
    },
    "child_reservation_ref": {
      "type": "string",
      "minLength": 1
    },
    "child_generation_ref": {
      "type": "string",
      "minLength": 1
    },
    "candidate_path_ref": {
      "type": "string",
      "minLength": 1
    },
    "binding_compare_revision": {
      "type": "string",
      "minLength": 1
    }
  },
  "additionalProperties": false
}
```
