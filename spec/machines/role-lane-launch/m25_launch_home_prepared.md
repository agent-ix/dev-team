---
id: m25_launch_home_prepared
title: "M25 LaunchHomePrepared"
type: event
object: event
---
# [m25_launch_home_prepared] M25 LaunchHomePrepared

Internal trigger reference into the exact authenticated owning ledger for [M25](machine_m25.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: Role launcher. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m25_t03_declared_1_1 requires GeneratedHomeVerifiedWithoutNativeSession.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| role_definition_id | String | 1..1 | |
| occurred_at | Timestamp | 1..1 | |
| record_id | String | 1..1 | |
| subject_ref | String | 1..1 | |
| authority_ref | String | 1..1 | |
| owner_revision | String | 1..1 | |
| evidence_refs | String | 0..* | |
| launch_revision | String | 1..1 | |
| role_definition_revision | String | 1..1 | |
| canonical_home | String | 1..1 | |
| file_set_digest | String | 1..1 | |
| pin_set_ref | String | 1..1 | |
| approved_pane_ref | String | 1..1 | |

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
    "role_definition_revision",
    "canonical_home",
    "file_set_digest",
    "pin_set_ref",
    "approved_pane_ref",
    "role_definition_id"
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
      "description": "Revision of original RoleLaunch"
    },
    "role_definition_revision": {
      "type": "string",
      "minLength": 1,
      "description": "Declared role definition"
    },
    "canonical_home": {
      "type": "string",
      "minLength": 1,
      "description": "Verified owned home"
    },
    "file_set_digest": {
      "type": "string",
      "minLength": 1,
      "description": "Generated home, private sessions directory and allowlisted hook manifest digest"
    },
    "pin_set_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Verified native Board and Relay pin coordinates"
    },
    "approved_pane_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Declared pane and expected process scope"
    },
    "role_definition_id": {
      "type": "string",
      "minLength": 1,
      "description": "Issuer-qualified role declaration identity. Native profile resolves through the exact declared revision."
    }
  },
  "additionalProperties": false
}
```
