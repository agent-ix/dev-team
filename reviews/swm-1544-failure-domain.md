---
id: SR-071
title: Failure-domain review of the common operating contract
type: SpecReview
analysis: failure-domain
scope: "agent-ix/dev-team; FR-020 exact identity, deduplication, protected effects and clock authority"
review_set: subset
---

## Summary

The original operation needs a durable pre-dispatch lookup key and an authoritative final disposition after ambiguity.

### Review selection

- Scope: large (controller-to-provider effects, producer-to-consumer replay and independent readback are shared boundaries).
- Methods: base, integrity, dependency, failure-domain, scope-boundary, ears-conformance and direct object review.
- Reason: The common rule must preserve original operation identity across lost replies, ambiguous outcomes and concurrent claimants.
- Skipped: topology algorithms and rate limits, because no search, deployment or concrete provider capacity operation is introduced by the shared design.

Examined lost replies before and after application, parallel claimants, an exact duplicate after commit, same-ID envelope conflict, stale revision/generation, a current unrelated observation, and deadline-only expiry. Checked guard purity against the immutable evidence snapshot and the absence of an authorized move on unknown. Clock expiry remains evidence for only its own declared domain.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | high | Reserve an exclusive durable claim and a provider-resolvable lookup or idempotency key before dispatch. A provider-generated operation ID returned only in a lost response cannot be the sole recovery key. Conflicting claimants must recover the same original or refuse before dispatch. | FR-020-AC-2, FR-020-AC-5 |
| FND-002 | high | A negative read only establishes absence at that read point. Retry and release require authoritative final non-execution with proof that the original can no longer apply, or the original remains in reconciliation. For multi-effect moves, specify the final receipt barrier and leave all proved effect identities intact across partial failure. | FR-020-AC-5, FR-019 |
