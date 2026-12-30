---
id: SR-154612
title: "Factory event catalogue dependency assessment"
type: SpecReview
analysis: dependency
scope: "FR-1546 and the dev-team-owned typed event artifacts"
review_set: subset
---

# Factory event catalogue dependency assessment

## Summary

FR-020 and the event envelope pin `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. Quire 0.62.1 with engine 0.75.0 loads SWM-1545 business types from `e8dc67c2fc852e5a40e6972e90e30474cb48d043`. This lane has published 117 of 453 typed event artifacts across three repositories. The shared contract contributes the nine common events. The scoped corpus excludes 327 peer declarations. Its strict graph reports absent peer links and inherited bundle requirements.

### Review selection

- Scope: large, covering one shared requirement, 453 event rows, one envelope and 61 dev-team event documents.
- Methods: base, integrity, dependency, failure-domain and scope-boundary, with direct object and criterion-strength checks.
- Reason: the draft defines a shared interface and its cross-repository evidence and custody responsibilities.
- Skipped: other lenses are outside the selected boundaries. The module catalog contains a skeleton and no applicable active AssuranceProfile was found.

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-003 | high | Resolve each peer SemanticId against its owning repository and pin the full consumer graph during SWM-1547. | SWM-1545, SWM-1547 |
