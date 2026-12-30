---
id: m25_existing_attach_readback
title: "M25 ExistingAttachReadback"
type: event
object: event
---
# [m25_existing_attach_readback] M25 ExistingAttachReadback

Internal trigger reference into the exact authenticated owning ledger for [M25](machine_m25.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Native adapter. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m25_t29_validating_1_1 requires SameOriginalThreadAlreadyRunning.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| attach_admission_ref | String | 1..1 | |
| native_session_ref | String | 1..1 | |
| native_generation | String | 1..1 | |
| thread_ref | String | 1..1 | |
| pane_process_ref | String | 1..1 | |
| source_receipt_ref | String | 1..1 | |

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
    "attach_admission_ref",
    "native_session_ref",
    "native_generation",
    "thread_ref",
    "pane_process_ref",
    "source_receipt_ref"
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
    "attach_admission_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact existing attachment admission"
    },
    "native_session_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Same already-running provider session"
    },
    "native_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Current original native session generation"
    },
    "thread_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Verified original native thread"
    },
    "pane_process_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Verified original pane and process"
    },
    "source_receipt_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Authentic native adapter readback"
    }
  },
  "additionalProperties": false
}
```
