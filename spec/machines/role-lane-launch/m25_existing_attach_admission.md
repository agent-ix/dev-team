---
id: m25_existing_attach_admission
title: "M25 ExistingAttachAdmission"
type: event
object: event
---
# [m25_existing_attach_admission] M25 ExistingAttachAdmission

Internal trigger reference into the exact authenticated owning ledger for [M25](machine_m25.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Runtime owner read. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m25_t28_prepared_1_1 requires ExactCurrentExistingOwnerNoSeatOrStart.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| launch_scope_ref | String | 1..1 | |
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| role_launch_ref | String | 1..1 | |
| native_session_ref | String | 1..1 | |
| native_generation | String | 1..1 | |
| provider_generation | String | 1..1 | |
| thread_ref | String | 1..1 | |
| pane_process_ref | String | 1..1 | |
| current_grant_ref | String | 1..1 | |
| steering_claim_ref | String | 0..1 | |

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
    "role_launch_ref",
    "native_session_ref",
    "native_generation",
    "provider_generation",
    "thread_ref",
    "pane_process_ref",
    "current_grant_ref",
    "launch_scope_ref"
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
    "role_launch_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original attachment request"
    },
    "native_session_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Already-running current M26-owned session"
    },
    "native_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Original native generation"
    },
    "provider_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Original live provider instance generation"
    },
    "thread_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact original thread"
    },
    "pane_process_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Registered pane and process identity"
    },
    "current_grant_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Current M27 Active execution authority"
    },
    "steering_claim_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact M26 steering authorization if required"
    },
    "launch_scope_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact current role/task-kind/case assignment tuple or original idle scope with verified absence."
    }
  },
  "additionalProperties": false
}
```
