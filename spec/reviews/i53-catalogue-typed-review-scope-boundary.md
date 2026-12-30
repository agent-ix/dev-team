---
id: SR-154614
title: "Factory event catalogue scope and authority assessment"
type: SpecReview
analysis: scope-boundary
scope: "FR-1546 and the dev-team-owned typed event artifacts"
review_set: subset
---

# Factory event catalogue scope and authority assessment

## Summary

Schema publication assigns the vocabulary. The producer registry and feature owners still determine who issues each occurrence and who can authorize a case transition. Shared M57 cadence and Relay-attested E105 keep separate actors and facts.

### Review selection

- Scope: large, covering one shared requirement, 453 event rows, one envelope and 61 dev-team event documents.
- Methods: base, integrity, dependency, failure-domain and scope-boundary, with direct object and criterion-strength checks.
- Reason: the draft defines a shared interface and its cross-repository evidence and custody responsibilities.
- Skipped: other lenses are outside the selected boundaries. The module catalog contains a skeleton and no applicable active AssuranceProfile was found.

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-005 | medium | Owner sign-off is needed on the listed consumer edges and unnamed triggers or outputs in the catalogue appendices. | SWM-1547, FR-1546-AC-4 |
