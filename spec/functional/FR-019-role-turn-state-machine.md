---
id: FR-019
title: Drive coordinator, code lead, coder and reviewer turns from verified process state
type: FR
relationships:
  - target: ix://agent-ix/dev-team/US-002
    type: satisfies
  - target: ix://agent-ix/dev-team/FR-001
    type: depends_on
  - target: ix://agent-ix/dev-team/FR-006
    type: depends_on
  - target: ix://agent-ix/dev-team/FR-017
    type: depends_on
---
# FR-019: Drive role turns from verified process state

## Description

The coordinator, code lead, coder and reviewer SHALL take each turn from the
current state of the exact assigned process case. The case lifecycle is the
source of allowed moves. A role skill SHALL expose the role's owned states,
permitted moves, required evidence and the procedure for producing the next
move. A chat declaration, command invocation, queued message, or worker status
alone does not record a process move.

The canonical lifecycles remain the source of state names and transitions.
The dev-team role specs map each role to a lifecycle, and the checked-in
factory references under `skills/code-lead/references/factory/` are generated
from that mapping. This requirement governs what a generated role reference
must make available and what the role must do with it; it does not claim that
the current native Stop hooks consume a managed process case.

## Turn protocol

For every session start, recorded move, wake or Stop refusal, the role SHALL:

1. Read the exact assignment, case identity, current revision, role ownership,
   native session generation, current state and current evidence from their
   authoritative sources.
2. Derive one next permitted move, its guard, required evidence, responsible
   owner and configured command or producer. If a source is missing, stale,
   ambiguous or contradictory, report the state as `unknown`; do not advance
   the case or execute a guarded side effect from that observation.
3. Execute only an authorized move. Record the move result and immutable
   evidence identifiers against the case revision that authorized it. A
   provider result is not a move until the controller has verified and
   recorded it.
4. Re-read the case after the move. Continue from the new current state and
   its next permitted move, or enter a declared wait that has a verified
   resume for the same case and native session generation.

An independent move may proceed while another obligation waits only when the
lifecycle permits it and its evidence is independent. A wait does not erase
other obligations. The role SHALL NOT infer that a wait, handoff, review,
build, merge, decision or completion succeeded from a sent request.

## Move failure and compensation

Each operation SHALL name a compensation policy. The case controller records
compensation against the original attempt, reserved revision and session
generation. It releases only reservations owned by that attempt. An
irreversible external effect requires provider readback before retry. The
case advances only on verified evidence.

| Outcome | Required compensation |
|---|---|
| `refusal` | Record the guard or provider refusal; retain the source state; release unused reservations; retry the same move only after missing evidence is available. |
| `timeout` | Record the timeout; reconcile the original attempt with the provider; commit a proven result, retry only when the effect is proven absent, or route unresolved evidence to an independent owner. |
| `crash` | Record the lost session generation; fence that generation before releasing its leases or allowing a replacement; reconcile the original attempt and hand the unchanged case and evidence to the replacement if the move remains open. |
| `illegal_stop` | Record the refusal and retain the owned case; give the next permitted move; after the configured stagnant refusal budget, fence the session, reconcile live effects and assign the same case to a replacement. |

The provider owns the truth of whether an external effect occurred. A role
SHALL NOT retry a non-idempotent action while its prior effect is unknown.

## Divergence

The evaluator SHALL compare provider observations with the current lifecycle,
recorded moves and evidence required by the move. It SHALL classify a
confirmed discrepancy as one of:

| Type | Example | Required response |
|---|---|---|
| `state` | Provider facts imply a state different from the recorded state. | Record case revision, source event and conflicting states; hold state-changing work pending reconciliation. |
| `authority` | The actor, assignment, lane or native session generation differs from the case owner. | Record the identity mismatch; prevent the side effect and fence or reassign only through the session owner's qualified procedure. |
| `scope` | The ticket, repository, candidate or pull-request head differs from the pinned assignment. | Record the expected and observed identities; do not use evidence from the other scope or head. |
| `evidence` | A required receipt is missing, stale, un-attributed or invalid. | Keep the guard unknown or false; name the source owner and evidence needed to resolve it. |
| `effect` | A provider effect exists without an applicable recorded move, or a move is recorded without its required effect. | Read back the provider; record the event and route an independent reconciliation before any retry. |
| `timing` | The required artifact is absent after its declared deadline. | Record the expired obligation and its owner; do not use unrelated tool activity as proof that the artifact exists. |

An unreadable source alone is not a divergence. Unknown evidence stays unknown.
Each observation names the case revision, stable event or artifact identity,
affected obligation and guidance shown. An identical observation is not a new
occurrence. Enforcement is enabled per divergence type only after that type's
producer and evidence are qualified; before then the type is observed and
reviewed while existing protected actions keep their current guards.

## Role bindings

| Role | Lifecycle | Turn state and next move source |
|---|---|---|
| Coordinator | `SM-CODE-FACTORY-COORDINATOR` | Pinned program and coordinator case; current inventory, emitted actions, decisions and live resume evidence. |
| Code lead | `SM-CODE-FACTORY-CHANGE` | Assigned change case; current ticket readiness, lane reservation, exact PR head, review/disposition evidence and merge authority. |
| Coder | `SM-CODE-FACTORY-CHANGE` | Assigned change case owned by the coder; current worktree, native session generation, exact pushed head and required check receipts. |
| Reviewer | `SM-CODE-FACTORY-REVIEW` | Assigned review case; exact current head, reviewer assignment, required method and attributed review artifact. |

The reviewer is complete only for the assigned head and requested method after
its typed review record is read back. A later head is a separate review state
or a supersession; it does not inherit the old review's evidence.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-019-AC-1 | Each of the four role references identifies its exact lifecycle, owned states, permitted moves, evidence source and the way the current state yields one next move. | Inspection of generated references against the role spec and lifecycle export |
| FR-019-AC-2 | A role with unavailable or contradictory state evidence reports `unknown` and performs no guarded side effect or state advance. | Managed case-controller integration test |
| FR-019-AC-3 | Refusal, timeout, crash and illegal-stop outcomes each produce the compensation in the table for the original attempt, revision and session generation before retry or reassignment. | Managed case-controller fault-injection test |
| FR-019-AC-4 | State, authority, scope, evidence, effect and timing divergences are recorded with stable case and artifact identities; only a qualified type can trigger its declared enforcement. | Typed divergence fixtures and live source qualification |
| FR-019-AC-5 | A reviewer record for a stale or differently assigned head cannot satisfy the current review case. | Exact-head integration test on the protected review provider |
| FR-019-AC-6 | The installed Codex and Claude role sessions receive current state and next move on start, after a recorded move and after Stop refusal; a missing managed case source is reported as a blocker and does not claim enforcement. | Native acceptance and refusal on both harnesses |

## Implementation boundary

The generated references currently expose lifecycle ownership and move
bindings. They explicitly depend on a managed process case source for active
Stop enforcement. This specification does not supply that producer, host a
case controller, qualify a divergence type, or claim native Codex/Claude
acceptance. Those are implementation and live-qualification obligations;
until their producers exist, the corresponding criteria remain open.
