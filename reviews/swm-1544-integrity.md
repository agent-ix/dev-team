---
id: SR-069
title: Integrity review of the common operating contract
type: SpecReview
analysis: integrity
scope: "agent-ix/dev-team; FR-020 with FR-019 and T3 §§4.1–4.6"
review_set: subset
---

## Summary

The selection table needs a total definition for the point between verified terminal shape and unsettled obligations.

### Review selection

- Scope: large (one common requirement defines seven cross-repository acceptance criteria).
- Methods: base, integrity, dependency, failure-domain, scope-boundary, ears-conformance and direct object review.
- Reason: Selection, authority and error classes must have a consistent interpretation across all machine owners.
- Skipped: external security standards mapping, because this scope selects no source profile.

US-002 → FR-019 and FR-020 associates role rules with the new shared contract. FR-020 declares verification for each criterion: AC-1, AC-2, AC-3 and AC-7 by inspection, AC-4, AC-5 and AC-6 by model tests. No new StR, NFR, external CLI call, paging rule or runtime API is assigned by this change. T3 §4.4 specifies decision classes, and FR-019 supplies the exact role-side readback rule. Four alternate scenarios were examined: a true candidate beside unknown, two true candidates, a terminal-shaped state with an outstanding obligation, and a terminal state with an unverified wake withdrawal. The first two agree. The latter two require the normative details below.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | high | Guard rows 4–7 use the raw terminal predicate inconsistently. A verified terminal state shape can be true while obligation settlement is false. Define terminal eligibility as a separate three-valued condition and use it in all completion, waiting and fall-through rows. Distinguish an absent declared wait from unknown resume evidence. | FR-020-AC-4, FR-019 |
| FND-002 | medium | If diagnostic or refusal rows in draft tables are read as alternative transition rows, a reader could bypass priority-one unknown or make the original move ambiguous. Say that a guard's unknown/false diagnostic is recorded as evidence of the selection outcome without changing the protected state. A subsequent independently recorded refusal may have its own declared event and applicable transition. | FR-020-AC-4, machine format §3 |
