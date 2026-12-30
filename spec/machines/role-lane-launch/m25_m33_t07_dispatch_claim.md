---
id: m25_m33_t07_dispatch_claim
title: "M25 M33 T07 dispatch claim"
type: event
object: event
---
# [m25_m33_t07_dispatch_claim] M25 M33 T07 dispatch claim

Internal trigger reference into the exact authenticated owning ledger for [M25](machine_m25.md). The reference supplies original source revision and evidence. It creates no public factory event kind and confers no provider invocation by itself.

Origin of record: M26 and designated local launcher adapter, M26 and designated hosted adapter. The underlying record, not this reference, carries the typed case, generation, provider or deadline details required by its owning transition.

- m25_t06_validating_1_1 requires E152AndSingleMatchingLocalStartClaim.
- m25_t06_validating_2_1 requires E152AndSingleMatchingHostedStartClaim.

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
| seat_reservation_ref | String | 0..1 | |
| preparation_ref | String | 1..1 | |
| start_grant_ref | String | 1..1 | |
| claim_ref | String | 1..1 | |
| designated_adapter | String | 1..1 | |
| native_generation | String | 1..1 | |
| provider_generation | String | 1..1 | |
| claim_deadline_ref | String | 1..1 | |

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
    "preparation_ref",
    "start_grant_ref",
    "claim_ref",
    "designated_adapter",
    "native_generation",
    "provider_generation",
    "claim_deadline_ref",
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
      "description": "Exact original RoleLaunch"
    },
    "seat_reservation_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact E142 original assigned reservation. Required in assigned scope and absent in idle scope."
    },
    "preparation_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact E143 prepared provider binding"
    },
    "start_grant_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Exact unexpired start E152"
    },
    "claim_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Single-use M33 T07 claim"
    },
    "designated_adapter": {
      "type": "string",
      "minLength": 1,
      "description": "Authenticated winning adapter"
    },
    "native_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Allocated native session generation"
    },
    "provider_generation": {
      "type": "string",
      "minLength": 1,
      "description": "Exact prepared provider placement generation"
    },
    "claim_deadline_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Original scoped expiry record"
    },
    "launch_scope_ref": {
      "type": "string",
      "minLength": 1,
      "description": "Protected assignment tuple or exact Runtime idle admission with original lane resource grant."
    }
  },
  "additionalProperties": false
}
```
