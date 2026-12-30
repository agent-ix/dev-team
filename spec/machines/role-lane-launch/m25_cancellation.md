---
id: m25_cancellation
title: "M25 cancellation"
type: event
object: event
---
# [m25_cancellation] M25 cancellation

Internal trigger reference into the exact authenticated owning ledger for [M25](machine_m25.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Authorized operator. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m25_t22_declared_1_1 requires ExactOriginalRoleLaunchCancellation.
- m25_t22_prepared_1_1 requires ExactOriginalRoleLaunchCancellation.
- m25_t22_validating_1_1 requires ExactOriginalRoleLaunchCancellation.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| launch_revision | String | 1..1 | |
| cancellation_authority | String | 1..1 | |
| native_generation | String | 0..1 | |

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
    "launch_revision",
    "cancellation_authority"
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
    "launch_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Current original RoleLaunch revision"
    },
    "cancellation_authority": {
      "type": "string",
      "minLength": 1,
      "description": "Exact authenticated operator authorization"
    },
    "native_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Only if already allocated and in cancellation scope"
    }
  },
  "additionalProperties": false
}
```
