---
id: SR-070
title: Dependency review of the common operating contract
type: SpecReview
analysis: dependency
scope: "agent-ix/dev-team; FR-020 links and the illustrative M06 cross-repository reference"
review_set: subset
---

## Summary

The prerequisite links resolve. The illustrative M06 event binding needs to agree with its source transition table.

### Review selection

- Scope: large (one requirement with two explicit links and an incoming reference used by all 76 machine designs).
- Methods: base, integrity, dependency, failure-domain, scope-boundary, ears-conformance and direct object review.
- Reason: The dependency direction determines which artifact is authoritative and when machine authors can bind it.
- Skipped: full-initiative dependency graph, because this pass covers only the common contract and linked requirements.

FR-019 is the existing role-turn behavior used as a prerequisite by FR-020. FR-020 is the common enablement contract for versioned machine definitions. US-002 is the stakeholder trace, not a runtime assertion. Both typed links resolve in the dev-team specification, and neither introduces a dependency from FR-019 back to FR-020. The catalogue and Quire machine-type issues can bind FR-020 when published. Clock values, per-event payloads and provider-specific proof formats remain with their owning definitions.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | high | Align the example binding with the published catalogue intent: E164 `build.admitted` is scheduler evidence for M06-T11. Board E040 `change.started` is the event for M06-T07. Neither edge delegates authority for the other event. | FR-020-AC-7, M06-T07, M06-T11, T3 §6 E164 |
