---
id: m25_existing_binding_readback
title: "M25 existing-binding readback"
type: event
object: event
---
# [m25_existing_binding_readback] M25 existing-binding readback

Internal trigger reference into the exact authenticated owning ledger for [M25](machine_m25.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Runtime M26. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m25_t30_detected_1_1 requires ExactCurrentOriginalBinding.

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
| current_binding_ref | String | 1..1 | |
| prior_binding_event_ref | String | 1..1 | |
| native_generation | String | 1..1 | |
| recipient_binding_ref | String | 1..1 | |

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
    "current_binding_ref",
    "prior_binding_event_ref",
    "native_generation",
    "recipient_binding_ref"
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
      "description": "Original attachment admission"
    },
    "current_binding_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Current M26 binding revision"
    },
    "prior_binding_event_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original E144 preserved without a second publication"
    },
    "native_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Original native generation"
    },
    "recipient_binding_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact watcher registration scope"
    }
  },
  "additionalProperties": false
}
```
