---
id: FR-019
title: Drive planner, coordinator, code lead, coder and reviewer turns from verified process state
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

The planner, coordinator, code lead, coder and reviewer SHALL take each turn from the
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
4. Re-read the case after the move. If the result is `terminal`, follow step 5
   without requiring another move. Otherwise continue from the new current
   state and its sole permitted next move, or enter a declared wait that has a
   verified resume for the same case and native session generation.
5. Report the case complete and end the role turn only when the controller
   returns `terminal` with the lifecycle's terminal state, all obligations
   settled, current evidence identifiers and no live resume. `waiting`,
   `blocked`, `unknown`, `ambiguous` and `no_applicable_transition` are not
   completion results.

An independent move may proceed while another obligation waits only when the
lifecycle permits it and its evidence is independent. A wait does not erase
other obligations. The role SHALL NOT infer that a wait, handoff, review,
build, merge, decision or completion succeeded from a sent request.

The code lead, coder and reviewer SHALL NOT hold a turn open solely to wait
for a build. After taking available independent moves, yield in `waiting`
only with a verified live build and an authorized resume bound to the exact
assigned ticket and native session generation. A missing registration leaves
wake evidence unknown. On wake, re-read the original build and current case
before acting on its result.

Move selection SHALL use one immutable case revision and one evidence snapshot.
From the case's `current_state`, the controller SHALL first collect transitions
whose source state equals `current_state`, whose role ownership includes the
assigned role and whose triggering event is recorded for that revision. It
SHALL evaluate every collected transition guard against that same snapshot.
For this selection, a guard is *potentially applicable* when the source state,
role and trigger match, even if evidence needed to evaluate the guard is
unavailable. Apply these outcomes in order:

| Selection condition | Result |
|---|---|
| Any potentially applicable guard is unknown. | Return `unknown` with all unknown guards and missing/stale evidence; allow no state-changing side effect, even if another guard is true. |
| No transition is potentially applicable. | If the declared terminal predicate is true and all completion evidence is current, return `terminal` only after any registered wait is withdrawn by a lifecycle-authorized move and that move is read back on a fresh case revision. If terminal is false but the current state declares a wait with a registered resume, return `waiting`; otherwise return `no_applicable_transition` with the state, event and lifecycle revision. If no authorized wait-withdrawal move exists or its result cannot be verified on a fresh revision, return `unknown`. |
| One or more transitions are potentially applicable, no guard is true, and the declared terminal predicate is true with all completion evidence current. | Return `terminal` only after any registered wait is withdrawn by a lifecycle-authorized move and that move is read back on a fresh case revision; then re-evaluate terminal on that revision. If no authorized wait-withdrawal move exists or its result cannot be verified, return `unknown`. |
| One or more transitions are potentially applicable, no guard is true, the terminal predicate is false, and a declared wait has a current registered resume. | Return `waiting` with the resume owner, event and session generation. |
| One or more transitions are potentially applicable, no guard is true, and neither terminal nor wait applies. | Return `blocked` with every false guard, its source and the owner/evidence needed to resolve it. |
| Exactly one guard is true and no potentially applicable guard is unknown. | Return that transition as the sole next move with its command or producer, owner and evidence requirements. |
| More than one guard is true and no potentially applicable guard is unknown. | Return `ambiguous`, record a state divergence and allow no state-changing side effect until the lifecycle is corrected or a recorded event disambiguates the case. |

The controller SHALL NOT break ties by table order, priority or model
judgement. `terminal` means the lifecycle's declared terminal predicate is
true, all obligations for the case are settled, and no live resume remains;
the result includes the terminal state, verified evidence identifiers and the
fresh revision on which completion was checked. Live-wake withdrawal is itself
an authorized lifecycle move, recorded before terminal evaluation. The
controller re-reads the case after that move; it does not treat withdrawal
request delivery as proof. If the lifecycle does not authorize withdrawal, or
the fresh read still shows a live resume, the result is `unknown`, not
`terminal`.
`no_applicable_transition` is an explicit nonterminal result that leaves the
case open for lifecycle correction or a new recorded event. A registered wait
does not outrank verified completion, and completion cannot be returned until
the wait's withdrawal is verified.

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
confirmed discrepancy against every supported type below and retain each
applicable classification:

| Type | Example | Required response |
|---|---|---|
| `state` | Provider facts imply a state different from the recorded state. | Record case revision, source event and conflicting states; apply any qualified hold to state-changing work immediately, before provider reconciliation, and keep it until reconciliation resolves the discrepancy. |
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

One observation may support several divergence types. The evaluator SHALL
retain every type supported by the observation; choosing a primary routing
label SHALL NOT erase any other supported classification. For routing only,
choose the first supported cause in this order: `authority`, `scope`,
`evidence`, `effect`, `state`, `timing`. For every retained type, keep its
required reconciliation in the action set. Before any provider reconciliation,
apply every qualified immediate control: fence each affected session generation
and place every required hold on state-changing work. Then perform every
required reconciliation; fencing and holding do not discharge or replace it.
After reconciliation, apply remaining qualified controls, including required
notifications. An unqualified type cannot independently trigger enforcement or
weaken a qualified control; unknown evidence cannot qualify a type.

## Role bindings

| Role | Lifecycle | Turn state and next move source |
|---|---|---|
| Planner | Board M01–M05 | Current governed intake, design, program, plan or grant case at its pinned revision. |
| Coordinator | `SM-CODE-FACTORY-COORDINATOR` | Pinned program and coordinator case; current inventory, emitted actions, decisions and live resume evidence. |
| Code lead | `SM-CODE-FACTORY-CHANGE` | Assigned change case; current ticket readiness, lane reservation, exact PR head, review/disposition evidence and merge authority. |
| Coder | `SM-CODE-FACTORY-CHANGE` | Assigned change case owned by the coder; current worktree, native session generation, exact pushed head and required check receipts. |
| Reviewer | `SM-CODE-FACTORY-REVIEW` | Assigned review case; exact current head, reviewer assignment, required method and attributed review artifact. |

The planner, coordinator, code lead, coder and reviewer each load the generated `references/factory.md` from their installed role skill. The launcher selects only the reference for the exact declared and verified native profile. Managed guidance uses Runtime M29 and M30, with Board and other owners supplying the protected lifecycle moves and receipts. An observed receipt grants no executable capability. Managed launch or attach refusal ends that invocation. Native managed Stop requires the exact allowing Runtime decision.

The reviewer is complete only for the assigned head and requested method after
its typed review record is read back. A later head is a separate review state
or a supersession; it does not inherit the old review's evidence.

Each configured Herdr Codex worker lane SHALL generate its Codex home from one
role definition declaring the worker role, program, full lane and hook grants.
The home SHALL supply current FR-019 guidance for that role and configure the
native worker Stop guard for the exact declared identity. The generator SHALL
reject malformed or inconsistent definitions and install only the granted hooks.
The role is declared data: a role beyond these needs no generator change. Its
home names the role skill when the checkout has one, and its Stop guard carries
a role-state declaration only for a role ix-board defines.
Setup SHALL provision an owned `sessions` directory with mode `0700` for a new
or resumed role before launch, so the native collector can verify its history.
Setup SHALL validate existing role configuration before installing a generated
role-private Bash startup file and its explicit activation marker. The startup
file sources the inherited startup file, clears inherited functions and
aliases for the pinned executables, re-exports its private `BASH_ENV`, and
prepends the role-private executable directory. The generated startup exports
`IX_BOARD_REQUEST_PROGRAM` and `IX_BOARD_REQUEST_LANE` from the exact declared
program and full lane after inherited startup. Each process supplies its own
caller identity. The `ix-board` link targets
the same configured Board binary used by the Stop hook. When setting up a
role with the `relay` grant, the launcher SHALL also pin `agent-msg` to the
configured Relay executable used by the native hooks. Launch SHALL validate
that pin, including the exact SessionStart handler reconstructed from the
protected generated setup and pinned Relay path, before starting Codex.
Launch SHALL read back both executable paths through the same native shell
probe before reporting success. For roles without the `child_dispatch` grant,
an earlier role home without a private Relay pin SHALL keep its existing
startup until it adopts the generated pin, and a legacy home SHALL retain its
inherited startup until setup enables the generated startup file.

When starting or resuming a role with the private startup activated, the
launcher SHALL pin the role PATH and Bash startup in Codex's effective shell
environment policy. The default model command shell SHALL resolve `ix-board`
through the role link even when login or snapshot state would put the host
Board first. Before reporting a successful launch, the launcher SHALL verify
the resolved executable through a native shell action in the started Codex
pane. The launcher SHALL require a fresh private readback attributable to that
pane's unchanged foreground process and native thread. When a requested or
observed native thread is available, the readback SHALL match it. If the
readback is missing or mismatched, the launcher SHALL report a failure.

When explicitly resuming an activated code lead with the `child_dispatch`,
`board_stop`, `herdr_session` and `relay` grants, the launcher SHALL accept an
exact stock Codex attachment or, if the pane has no native attachment, use a
Board-prepared command in the same native shell probe. Board SHALL verify the
receipt against the original thread and current pane, process generation and
native ownership. The launcher SHALL verify the exact stock attachment or
read back the verified Board receipt before reporting success. A conflicting
stock identity or unavailable proof SHALL cause launch to fail. The launcher
SHALL perform no native association write, synthetic lifecycle event or model
request to obtain this proof. A controlled build-restart acceptance check
SHALL also verify the fresh Relay work binding and the original scoped wait.

The optional `child_dispatch` grant SHALL be accepted only for `code_lead`
with `board_stop`, `herdr_session` and `relay`. It SHALL install exact native
`spawn_agent`, `multi_agent_v1close_agent`, and
`multi_agent_v1resume_agent` PreToolUse and PostToolUse matchers using the
same pinned Board binary and exact program and lane as Stop.
`multi_agent_v1send_input` SHALL have a Board PreToolUse matcher only.
PostToolUse SHALL preserve the Relay catch-all.

The wrapper and tool hooks forward Board's decisions. The send input handler
has no PostToolUse match. Board's
[FR-057-AC-30](https://github.com/agent-ix/ix-board/blob/main/spec/functional/FR-057-lead-stop.md#acceptance-criteria)
and the [KB declared child inventory policy](https://github.com/agent-ix/kb/blob/main/company/enterprise/processes/Change%20lifecycle.md#declared-child-inventory)
govern PreToolUse refusal and unexpected-success invalidation.

For that grant, the existing single SessionStart wrapper SHALL send the exact
native event to the Herdr association helper, then to the pinned Relay, then
to the pinned Board child hook. Each preceding command SHALL succeed before
the next runs. Relay SHALL remain the source of native hook stdout. The wrapper
SHALL discard Herdr association and Board stdout while retaining their failure
status and stderr. Board SHALL return a named refusal on stderr with a failure
status when authority is unavailable. Board owns native event
authentication and startup or resume journal effects under FR-057-AC-30 and
the KB declared child inventory policy. Before starting or resuming
a granted lead, launch SHALL require both executable pins and validate the
exact generated tool and SessionStart handlers. A granted home without either
pin SHALL fail before Codex starts. Roles without this grant keep the existing
SessionStart wrapper and have no Board child lifecycle handlers.

When generating a `code_lead` Codex home, the generator SHALL disable the
native question tools through the role's Codex configuration. When launching
or resuming the configured lead, the launcher SHALL enforce the same setting
over project configuration. The lead SHALL route questions that require a
coordinator decision through the configured relay and continue eligible work.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-019-AC-1 | Each of the five generated role references identifies its lifecycle, owned states, executable moves, observed receipts and evidence sources. The renderer verifies each binding against an immutable governing owner revision, exact lifecycle row, role capability and command or event producer. Missing command authority leaves that binding unavailable. Installed references reproduce byte for byte from the same inputs. For one immutable case revision and evidence snapshot, selection returns `unknown` with no side effect for any unknown potentially applicable guard; the sole move for exactly one true guard; and `ambiguous` with no side effect for multiple true guards. A verified terminal predicate with all obligations settled and no unknown guard yields `terminal` after any live resume is withdrawn by an authorized move, read back and re-evaluated on a fresh revision. A nonterminal registered resume yields `waiting`. No matching transition with neither terminal nor wait yields `no_applicable_transition`; matching transitions with only false guards and neither terminal nor wait yield `blocked`. | Inspection plus transition-selection tests |
| FR-019-AC-2 | A role with unavailable or contradictory state evidence reports `unknown` and performs no guarded side effect or state advance. | Managed case-controller integration test |
| FR-019-AC-3 | Refusal, timeout, crash and illegal-stop outcomes each produce the compensation in the table for the original attempt, revision and session generation before retry or reassignment. | Managed case-controller fault-injection test |
| FR-019-AC-4 | State, authority, scope, evidence, effect and timing divergences are recorded with stable case and artifact identities. One observation retains every supported type; routing uses the stated precedence without erasing classifications; required reconciliation for every type runs even when a stronger qualified control also applies. Enforcement is evaluated independently per qualified type and applies the strongest qualified control. | Typed overlapping-divergence fixtures and live source qualification |
| FR-019-AC-5 | A reviewer record for a stale or differently assigned head cannot satisfy the current review case. | Exact-head integration test on the protected review provider |
| FR-019-AC-6 | The installed Codex and Claude role sessions receive current state and either one permitted next move or an explicit terminal/nonterminal result on start, after a recorded move and after Stop refusal. They report completion only from a terminal result with settled obligations, verified evidence, a fresh revision and no live resume. A missing managed case source is reported as a blocker and does not claim enforcement. | Native acceptance, refusal and terminal-result checks on both harnesses |
| FR-019-AC-7 | A declared Herdr Codex worker role generates current role guidance and a native Stop guard bound to the exact lane and program, and to the role where ix-board defines it. Only the optional code-lead `child_dispatch` grant installs paired native `spawn_agent`, `multi_agent_v1close_agent`, and `multi_agent_v1resume_agent` hooks and a PreToolUse-only `multi_agent_v1send_input` hook on the pinned Board. Relay retains its PostToolUse catch-all. For the granted lead, the single SessionStart handler replays the same native event to Herdr, Relay and Board in that order, surfaces failure and preserves Relay stdout. Launcher validation rejects a mismatched lifecycle handler. Unlisted hooks are absent and an invalid definition produces no home. | Generator and ordered replay checks, plus a focused native hook check |
| FR-019-AC-8 | A build wait yields only after native Stop verifies the live build and wake for the exact assignment and session, with no other assigned move pending. The role re-reads the build and case after the wake. A queued build, an unregistered wake or a pending move cannot justify yielding in `waiting`. | e2e-testing |
| FR-019-AC-9 | A generated `code_lead` Codex home disables both `request_user_input` and `request_user_input_async`, independent of the `child_dispatch` grant. A configured lead's start and resume keep the tools disabled when trusted project configuration enables them. Generated coder and reviewer homes and launches omit this role setting. | e2e-testing |
| FR-019-AC-10 | With private startup activated, a stock Codex tool and nested Bash resolve the exact role-private link to the Stop executable on start and resume even when inherited Bash startup puts a different Board first. Generated shells export the exact declared request program and full lane and leave caller attribution to each process. When the private Relay pin is activated, tools and their subprocesses resolve the exact role-private `agent-msg` link to the Relay hook executable. A SessionStart command with a different Relay argument prevents launch. Launch succeeds only after its native pane and thread return a fresh matching readback for each active pin. | e2e-testing |
| FR-019-AC-11 | An explicitly resumed declared lead verifies its exact stock attachment or a Board receipt before launch succeeds, including an ordinary resume without a scoped build wait. The Board-prepared command uses the one native shell probe to verify the exact thread, Board, pane and process generation. A competing stock identity, replaced process or failed proof cannot verify a receipt or change the stock attachment. The native probe makes no model request. The controlled build-restart check verifies the exact fresh Relay binding and original scoped wait. | e2e-testing |

For FR-019-AC-8, drive an admitted build through the native Stop and wake
path. Retain the running attempt, active registration, accepted Stop, and
the same session's continuation and readback. Exercise each refusal case
through native Stop and retain its decision.

For FR-019-AC-9, read back the native tool list from the configured lead and
verify that neither question tool is registered.

## Implementation boundary

The generated references currently expose lifecycle ownership and move
bindings. They explicitly depend on a managed process case source for active
Stop enforcement. This specification does not supply that producer, host a
case controller, qualify a divergence type, or claim native Codex/Claude
acceptance. Those are implementation and live-qualification obligations;
until their producers exist, the corresponding criteria remain open.

## Dependencies

- [FR-001](FR-001-evidence-contract.md), for source identity, attribution,
  freshness and explicit unavailable evidence.
- [FR-006](FR-006-role-spec-format.md), for role-to-lifecycle mapping and
  skill/role-spec version traceability.
- [FR-017](FR-017-role-evaluation-records.md), for durable role and review
  records and transcript terms.
- The canonical change, review and coordinator lifecycle definitions and
  factory event/compensation contract in the KB process pack.
- The protected process-case source and native session adapters that will
  supply the case revision, current state, exact assignment, events and
  verified provider results. These producers are not present in this slice.
