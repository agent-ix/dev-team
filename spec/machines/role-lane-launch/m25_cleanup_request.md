---
id: m25_cleanup_request
title: "M25 cleanup request"
type: event
object: event
---
# [m25_cleanup_request] M25 cleanup request

Internal trigger reference into the exact authenticated owning ledger for [M25](machine_m25.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Authorized launcher. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m25_t19_failed_2_1 requires OriginalRoleLaunchCleanupRequest.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| failure_receipt_ref | String | 1..1 | |
| residue_ref | String | 1..1 | |
| launch_revision | String | 1..1 | |
| original_native_generation | String | 0..1 | |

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
    "failure_receipt_ref",
    "residue_ref",
    "launch_revision"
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
    "failure_receipt_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original failed attempt E381"
    },
    "residue_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original residue record with each owner and resource"
    },
    "launch_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Exact RoleLaunch owner revision"
    },
    "original_native_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Only when the launch actually created or owns the native resource"
    }
  },
  "additionalProperties": false
}
```
