---
id: SR-072
title: Scope boundary review of the common operating contract
type: SpecReview
analysis: scope-boundary
scope: "agent-ix/dev-team; FR-020, T3 repository authority correction and provider observation boundary"
review_set: subset
---

## Summary

The draft correctly assigns policy to repository specs. Its witness and provider authority boundary needs clarification.

### Review selection

- Scope: large (common contracts and operating ownership across Board, Runtime, Relay, ix-build and provider authorities).
- Methods: base, integrity, dependency, failure-domain, scope-boundary, ears-conformance and direct object review.
- Reason: A receipt, role observation, repository model and deadline can authorize different decisions, so their responsibilities must remain explicit.
- Skipped: external compliance clauses without a selected source profile. The actual producer, consumer and readback trust boundaries were reviewed directly.

| Responsibility | Owner | Class and assertion boundary |
| --- | --- | --- |
| Common definitions and selection order | dev-team FR-020 and role protocol FR-019 | Cross-cutting specification, verified by the common model and reference example |
| Machine-specific policy, timings and transitions | Each machine's owning repository | Core, verified by that declaration and its conformance evidence |
| Case reservation and commit | Owning case controller | Core; durable exact revision and effect binding must be verified |
| Resource/lease/timing source and execution outcome | Authoritative tool or provider | Infrastructure; adapter checks exact original operation and provider evidence. Availability is external and yields unknown when unavailable |
| Independent observation | Declared observer | Cross-cutting; independently attributable evidence under the contract for the fact |
| Knowledge base | High-level human description | No normative runtime dependency |

The requested T3 M06, M07, M36, M43–M45, M63, M66, §9.1, §11.1 and B02 corrections consistently allocate normative policy to repository specifications. Historical examples in numbered machine drafts remain design inputs. Acceptance of this common contract does not certify unreviewed machine-specific draft values.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | medium | The record table lets an observation authority author a `receipt`, while the identity table reserves `provider_receipt` for its provider. Distinguish provider-issued receipt from separately identified witness evidence. An explicitly delegated independent observer may establish a fact within its declared scope and cannot substitute for a required provider-issued receipt. | FR-020-AC-1, FR-020-AC-3, FR-020-AC-5 |
