---
id: factory-event-envelope
title: Factory event envelope
type: value_object
object: value_object
---
# [factory-event-envelope] Factory event envelope

This is the immutable logical value carried by each catalogue event. The runtime occurrence receives its `event_id` from its producer under [FR-020](../functional/FR-020-factory-operating-contract.md). The envelope declaration neither issues identities nor chooses the payload schema. The catalogue binds its logical types and conditional fields to the exact event kind and schema version.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| event_id | JsonObject | 1..1 | |
| event_kind | String | 1..1 | minLength: 1 |
| schema_version | String | 1..1 | minLength: 1 |
| producer | String | 1..1 | minLength: 1 |
| producer_identity | JsonObject | 1..1 | |
| subject_kind | String | 1..1 | minLength: 1 |
| subject_id | JsonObject | 1..1 | |
| subject_revision | JsonObject | 1..1 | |
| occurred_at | JsonObject | 1..1 | |
| observed_at | Timestamp | 1..1 | |
| authority_reference | JsonObject | 1..1 | |
| model_revision | JsonObject | 1..1 | |
| correlation_id | String | 1..1 | minLength: 1 |
| causation_event_id | JsonObject | 0..1 | |
| evidence_references | JsonObject | 0..* | |
| payload | JsonObject | 1..1 | |
| program_revision | JsonObject | 0..1 | |
| case_revision | JsonObject | 0..1 | |
| assignment_epoch | JsonObject | 0..1 | |
| session_generation | JsonObject | 0..1 | |
| provider_generation | JsonObject | 0..1 | |
| effect_intent_id | JsonObject | 0..1 | |

## Field bindings

| Fields | Required meaning |
|---|---|
| `event_id`, `producer_identity`, `subject_id`, `model_revision`, `causation_event_id`, `effect_intent_id` | References to the exact typed issuer-qualified identities. The catalogue specifies which kind each reference can name. `causation_event_id` may be omitted for a declared root event only |
| `event_kind`, `schema_version`, `payload` | The exact declared catalogue identifier and wire version together select the schema of the payload object |
| `producer`, `subject_kind` | Roles and kinds declared by the catalogue for this event. The authenticated producer identity must fulfill the declared role in scope, and `subject_id` must match its declared kind |
| `subject_revision`, `program_revision`, `case_revision` | A revision of the exact named subject. The subject revision may represent an explicit unversioned marker only for a catalogue-declared unversioned subject |
| `occurred_at`, `observed_at` | Producer occurrence time and original observation time in their attributable clock domains. Only a catalogue-declared occurrence can carry an explicit unknown marker. Delivery retries leave both unchanged |
| `authority_reference`, `evidence_references` | References to immutable evidence, including each issuing authority and exact scope. The wire carries the evidence sequence even where the catalogue permits zero elements |
| `correlation_id` | Stable grouping key carrying no identity or authorization beyond correlation |
| `assignment_epoch`, `session_generation`, `provider_generation` | Exact ownership coordinates with their owning subject and issuer |

The Quire value-object schema checks normalized logical field types and multiplicities. `JsonObject` is the kernel type for the structured references, occurrence value and payload projections in this declaration. The catalogue supplies the inner schemas, event wire encoding, name resolution, version checks and conditional presence. Each event defines its payload once and references this envelope. Transport delivery and observation of replay append separate evidence, leaving these fields immutable.
