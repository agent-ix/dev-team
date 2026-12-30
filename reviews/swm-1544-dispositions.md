---
id: SR-074
title: Final disposition of the common operating contract design review
type: SpecReview
analysis: base
scope: "agent-ix/dev-team; SWM-1544 FR-020, event envelope and finite FSL models"
review_set: subset
---

## Summary

The independent review accepts the corrected design. The published model evidence remains bounded to the declared input domains and a single protected intent.

This closes the ticket-local initial design review and repository assessments SR-068 through SR-073.

### Review selection

- Scope: large (follow-up of the changed common design rules, 22-field typed envelope and two FSL models).
- Methods: base, integrity, dependency, failure-domain, scope-boundary, ears-conformance and direct object review, applied to the fix and its evidence.
- Reason: Confirm every finding and the newly exercised pre-dispatch divergence boundary.
- Skipped: external compliance clauses, with no selected source profile.

Exact examined Git blobs: FR-020 `2028f044e628e89c189802c990c26800c89a07e6`, event envelope `ce7d3876b60b9b6e14e8587198141c2e0d6fe8c7`, selection FSL `b1fce93c037866117a656a8c15aac480bf04e77e`, and effect FSL `ad4d007bb2cd41297f4c36b6c581be16b884b978`.

The revised selection combines the terminal predicate with verified settlement and checks the absence of a live resume on a fresh revision. A separate observable diagnostic can record a refusal without moving protected state. The M06 example now separates E164 scheduler evidence from Board E040. The envelope uses a typed Quire value object, and semantic extraction returned all 22 fields with lossless field availability and no semantic diagnostics. The evidence sequence's wire presence, conditional context and inner schemas are catalogue obligations explicitly named in the artifact.

The effect order now binds the provider lookup and idempotency keys durably before a qualified claimant can invoke the owning adapter. A retry or release requires final non-execution that rules out late application. Multi-effect success requires the whole declared receipt set. An authorized witness may produce its own evidence within scope, while the original provider alone issues `provider_receipt`. Before-dispatch conflicts enter `HeldBeforeInvoke`. A local refusal enters `RefusedBeforeInvoke`, and only the exact unused reservation can be released. Neither can satisfy the post-dispatch receipt/commit path.

Independent FSL runs used the local Filament toolchain v0.4.1 with network disabled and read-only spec mounts. Both returned `true` at `S6a`, with exit zero and zero diagnostics. Selection covers 768 candidate/completion/wait combinations, 24 applicability combinations, 27 terminal combinations and explicit empty/singleton boundary cases. Effects cover 24,960 phase/signal/evidence combinations plus original-intent, final-absence, concurrent-claim, before-dispatch divergence, bound-key and clock traces. These runs do not prove arbitrary machine reachability, production adapter correctness or unbounded cross-machine recovery.

| Initial finding | Disposition |
| --- | --- |
| FND-001 | Fixed. The exclusive pre-dispatch claim, original lookup key, final non-execution and full receipt barrier are explicit. |
| FND-002 | Fixed. Effective terminal eligibility, wait fall-through and live-resume readback are defined and checked. |
| FND-003 | Fixed. E164 is evidence. Board E040 triggers the illustrative transition. |
| FND-004 | Fixed. Provider receipt, independent witness and diagnostic records keep distinct boundaries. |
| FND-005 | Fixed. The installed Quire archetype extracts the shared 22-field envelope, and catalogue ownership is explicit. |
| Formal before-dispatch counterpath | Fixed. Only the post-dispatch path accepts a qualified original readback for progression to commit. |

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No design findings remain open on the exact examined revision. | - |
