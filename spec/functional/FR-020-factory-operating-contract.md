---
id: FR-020
title: Share the operating contract across factory machines
type: FR
relationships:
  - target: ix://agent-ix/dev-team/US-002
    type: satisfies
  - target: ix://agent-ix/dev-team/FR-019
    type: depends_on
---
# FR-020: Share the operating contract across factory machines

## Description

Each factory machine SHALL use this contract for identities, events, records, selection, protected effects and clocks. The contract applies to M01–M76 and covers T3 §§4.1–4.6. [FR-019](./FR-019-role-turn-state-machine.md) supplies the role-turn selection and compensation rules specialized here for common use.

Each machine's owning repository SHALL declare its machine-specific states, actors, permitted effects, policy values, bindings and evidence in its versioned `spec/`. The knowledge base describes the process at a high level and is outside runtime configuration and validation. Compiled definitions and default settings trace to an exact approved repository specification revision. An absent, mismatched or unapproved definition leaves decisions that depend on it `unknown`.

This contract fixes the common vocabulary and ordering. Event kinds and concrete payload schemas belong to the event catalogue. Provider-specific receipt interpretation belongs to the provider's repository. A machine supplies concrete time values and effect authority under its own specification and the actual approved deployment configuration. This contract assigns neither default durations nor implied authority to an actor.

## Identity registry

An identity reference is `(kind, issuer, issued_id)` with a separate revision, epoch, round or generation coordinate where modeled. `issuer` is the exact authority instance in the approved scope, such as the queue store or repository host, not a display name. The registry names the one issuing role for each kind. A revision locates an immutable version of its own subject. An epoch or generation fences old ownership. Neither supplies the other by conversion. A consumer compares the whole typed tuple and validates applicable revision and fence coordinates against their authorities before using it to admit an effect. A reused display name or similar field spelling supplies no identity evidence.

| T3 # | Identity kind | Sole issuing role | Coordinate and interpretation |
|---:|---|---|---|
| 1 | `program` | Board program store | Program ID and revision of governing scope |
| 2 | `plan` | Board plan | Plan ID and revision of ordered work and dependencies |
| 3 | `ticket` | Linear | Tracker work item ID in the tracker authority |
| 4 | `case` | Board case controller | Case ID and revision of one lifecycle instance |
| 5 | `approval` | Board grant controller | Approval ID for named work and scope |
| 6 | `assignment` | Board assignment controller | Assignment ID and epoch of current custody |
| 7 | `lane_address` | Relay directory | Verified `server:workspace:tab` routing address |
| 8 | `native_session` | Runtime session owner | Native session ID and generation of execution |
| 9 | `role_assignment` | Runtime role authority | Role assignment ID for a case |
| 10 | `child_reservation` | Runtime child controller | Reservation ID for one delegated execution |
| 11 | `message` | Relay | Stable original communication ID |
| 12 | `delivery_attempt` | Relay | One delivery attempt ID linked to its original message |
| 13 | `handoff` | Board | Transfer request ID, distinct from recipient adoption |
| 14 | `wait` | Runtime resume authority | Registered wait ID for the exact case and session generation |
| 15 | `wake_claim` | Relay | Claim ID for one execution of a wake |
| 16 | `build_request` | ix-build | Logical verification request ID |
| 17 | `placement` | ix-build queue | Placement ID and generation of host custody |
| 18 | `admission_lease` | ix-build local scheduler | Lease ID of a local resource grant |
| 19 | `execution_attempt` | ix-build supervisor | ID of one actual execution attempt |
| 20 | `worktree` | Worktree controller | Working-copy custody ID |
| 21 | `repository_candidate` | GitHub | Exact repository, PR and head tuple |
| 22 | `review` | Board review authority | Review ID and independent assessment round |
| 23 | `finding` | Board review authority | ID of a review finding and its obligation |
| 24 | `batch` | Board | Coherent delivery unit ID |
| 25 | `landing_group` | Board | ID of one combined landing attempt |
| 26 | `effect_intent` | Board process authority | ID of permission to attempt one exact external operation |
| 27 | `provider_receipt` | Executing provider | ID issued by the exact effect authority as evidence of its outcome |
| 28 | `observation` | Board observation layer | Immutable attributable observation ID |
| 29 | `obligation` | Board case controller | ID of an outstanding responsibility |
| 30 | `action_claim` | Board action controller | Exclusive intervention claim ID |
| 31 | `escalation` | Relay | Request ID for an operator decision |
| 32 | `event` | Event producer | ID stable across every delivery of the same fact |
| 33 | `source_run` | Source layer | ID of a command and its observation budget |
| 34 | `model_revision` | Owning specification | Exact immutable revision of the definition used for the decision |

The provider's issuing role remains the authority for a provider receipt even when an independent witness records readback. Independent evidence cites the provider receipt and its own observation. A receipt may only attest facts within the provider's declared scope. A lane address, native session, assignment, approval and adoption have distinct issuers and lifecycle evidence. Landing a candidate supplies one input to closure, which needs its own case decision and delivery evidence.

## Event envelope

Every event kind composes the [Quire envelope](../contracts/factory-event-envelope.md) with its separately declared payload schema through one `uses_envelope` relationship. A schema version identifies the wire shape for that event kind. A model revision identifies the decision rule set. The consumer resolves both independently. The wire encoding, including concrete ID formats and timestamp representation, follows the owning event declaration under this contract. An authority reference attests an event at its origin. Permission to consume it or act on it is a separate decision.

Each catalogue entry declares which additional context is required: program revision, case revision, assignment epoch, session generation, provider generation and effect intent ID. These coordinates bind to their corresponding identities. Inapplicable fields can be absent. An absent required coordinate is a failed binding. A missing optional observation remains unknown wherever a guard depends on it. A per-delivery attempt ID or timestamp belongs to delivery evidence, leaving the original envelope unchanged.

The consumer SHALL key deduplication on the exact issuer-qualified event identity within its durable consumer scope. An exact replay returns the recorded outcome or continues the recorded reconciliation, with the same original intent. A changed envelope under the same event identity is a conflict with no new effect. A consumer keeps the spent/processed marker and authoritative result or unresolved intent together through restart and replay. Publication uses stable event IDs and may be retried from committed records. A redelivery alone can neither consume a grant again nor authorize another effect.

## Record kinds

The record stores one explicit kind, an immutable ID, exact scope and provenance, and references to its authoritative inputs. Corrections refer to the original record and produce separate attributed records. Record kinds have separate authority and cannot be substituted for each other.

| Kind | Author and minimum contents | What the record establishes |
|---|---|---|
| `observation` | Board observation layer, with attributable source evidence. Source identity, subject, value or named gap, scope, observation time and source revision or freshness limit where applicable | A reading and its provenance. Verification determines whether a guard can use it |
| `decision` | Case controller or declared selector. Exact actor, event, source case revision, model revision, evidence snapshot, applicable guard outcomes and selected answer | Evaluation at that revision, with missing, stale or contradictory evidence named |
| `intent` | Declared process authority. Exact decision, reserved case revision, intended effect, original idempotency key, actor, generation, provider binding and status | A conditional reservation for the exact attempt while the binding remains current |
| `receipt` | Exact provider for a `provider_receipt`. Original intent and attempt, provider, subject and relevant generations, exact operation and verified outcome or unresolved status | An attributable confirmation or refusal of that effect within the provider's authority. Independent observers register their own witness evidence and cite the original provider receipt when provider proof is required |
| `process_move` | Owning case controller. Original event, selected transition, exact source and committed target revisions, actor binding, intent where applicable and required receipts | The durable lifecycle transition and traceable evidence for its resulting state |

A successful command is observed output until the required authority verifies its meaning. A no-effect transition still needs a decision, revision-guarded commit and the evidence its specification declares. It needs no external effect intent or provider receipt unless the machine specifically requires evidence of an external fact.

## Guard selection

The controller SHALL bind selection to one immutable case revision, actor and recorded event and evaluate every applicable guard against one immutable evidence snapshot. Source state, actor role and recorded event kind identify potentially applicable transitions. Source readiness of a guard is evidence to evaluate after applicability. A failed or absent fact does not remove its row from consideration.

| Value | Evidence judgement |
|---|---|
| `true` | Current evidence from the declared authority establishes the condition |
| `false` | Current evidence from the declared authority establishes the condition is unsatisfied |
| `unknown` | Required evidence is missing, stale, inaccessible, contradictory or from the wrong scope or authority |

An unconditional guard is explicit. A composed guard declares its operands and combination. A missing required operand denies a guessed result. Unknown values retain the exact cause and evidence owner. Table order, priority and inference from unrelated facts supply no tie-break.

| Priority | Condition | Result and permitted response |
|---:|---|---|
| 1 | Any potentially applicable guard is unknown | `unknown`, with each missing or invalid evidence reference and owner. No selected move |
| 2 | More than one applicable guard is true | `ambiguous`, with all competing transitions and a divergence record. No selected move |
| 3 | Exactly one applicable guard is true | `move`, with the transition, responsible actor, producer and evidence obligations. Effect admission still requires a current reservation |
| 4 | No true guard and terminal eligibility is true | `terminal` only after the controller verifies there is no live resume on a fresh case revision. If withdrawal is required, use a separately authorized lifecycle move, then reread and re-evaluate. Unverified or unauthorized withdrawal yields `unknown` |
| 5 | No true guard, terminal eligibility is false and the exact declared wait has a current registered resume | `waiting`, with event, resume owner, case and session generation |
| 6 | No true guard, terminal eligibility is false, no current declared wait applies and applicable transitions exist | `blocked`, with each false guard, its authority and resolving evidence |
| 7 | Terminal eligibility is false, no current declared wait applies and no transitions are applicable | `no_applicable_transition`, with state, actor, recorded event and model revision |

Terminal eligibility combines the declared terminal predicate with proof that every required obligation is settled. It is true only when both are established. A verified false predicate or a known unsettled obligation makes it false. If neither is known false and either is unknown, eligibility is unknown. An unknown eligibility or an unverified applicable wait leaves the result `unknown` when no move is selected. A wait never settles other obligations. Work on a separate obligation can advance only under an independently selected and authorized move.

A diagnostic row can record the reason and evidence for an unknown or false guard without selecting a protected move. A later, separately recorded refusal event can trigger its own declared transition when its guard and actor authority are verified at the current revision.

## Protected effect sequence

The controller and provider SHALL preserve the following order for every protected effect. For a transition with several effects, each has a separately named intent and verified receipt, and the machine declares dependencies, partial outcomes and compensation. Timeouts and recoverable process failures enter reconciliation of the original intent.

| Step | Responsible authority | Durable binding and result |
|---:|---|---|
| 1 | Case selector | Select a legal move for the exact recorded event, actor, evidence snapshot and revision |
| 2 | Process authority | Compare the current case revision and reserve the exact operation exclusively against competing attempts. Durably bind the event, original idempotency key and a provider-supported exact lookup key before dispatch |
| 3 | Process authority and owning adapter | Verify current grant, actor, assignment, session and relevant provider generation for this attempt. Refuse stale or mismatched bindings |
| 4 | Effect provider through its owning adapter | Execute using the original intent and exact provider request. Correlate any provider-issued identity with the pre-bound lookup key. An ID available only in the reply cannot be the sole recovery key |
| 5 | Effect or observation authority | Read back the original operation and verify exact identity, generation, condition and result. Lost transport, timeout or silence leaves the original unresolved |
| 6 | Case controller | Compare the reserved revision, allowed actor and full declared applicable receipt set, then commit the move exactly once. A changed revision or partial multi-effect outcome enters declared reconciliation with already proved effects preserved |
| 7 | Reservation owner | Release only this attempt's reservation after settled commit or after an authoritative final refusal or non-execution disposition that rules out late application |
| 8 | Evidence publisher | Publish the committed transition and receipt references with stable event IDs. Recover an unpublished committed record through the same IDs |

A retry before the authority proves final non-execution is restricted to readback or a provider operation explicitly guaranteed to replay the original outcome under the same key without executing again. A current absence, a timeout or a lost reply cannot rule out late application. The adapter SHALL leave an unresolved irreversible operation reserved or explicitly accounted for in reconciliation. A replacement session first fences the old generation and consumes the original attempt evidence. Partial reconciliation may complete the remaining authorized work without redispatching proved effects. A duplicate receipt, repeated publication, competing claimant or restart supplies no additional effect authority. A separately authorized compensation names the original attempt, receives its own reservation and proof, and preserves already established facts.

## Clock authority

Every clock declaration SHALL name the owning machine and specification revision, scope, the clock source and domain, the event that starts it, the configured value and unit, the expiry event and the cancellation or replacement rule. The owner's repository definition or its approved binding supplies the authority for the value. A business deadline belongs to the repository whose machine applies that policy. A resource, lease or observation timer belongs to the tool that measures that resource or evidence. Each expiry event binds the original deadline instance, case or resource revision, time source and generation where applicable. Duplicate and superseded expiry events follow the same event deduplication and current-binding rules.

Elapsed deadlines can produce the declared expiry or intervention request. The machine must separately verify delivery, abandonment, failure, closure, fencing or permission for a replacement through the authority for that fact. Time comparisons use the declared clock domain and authoritative freshness. A missing clock, invalid observation or unverified relationship between domains makes a time-dependent guard unknown. A monotonic timer may measure elapsed time within its own clock instance. Durable recovery must reconcile the deadline against its declared authority before issuing an expiry after restart.

## Referencing this contract

An owning machine artifact SHALL declare exactly one binding to this common contract using `operating_contract.common_contract` and `operating_contract.common_revision`. The first field names `ix://agent-ix/dev-team/FR-020`. The second carries a nonempty identifier for the exact published immutable specification revision containing the approved contract. The owning machine reader resolves the pair against the approved source and verifies approval for that exact revision before selection. An absent, unresolved, mutable, mismatched or unapproved binding leaves dependent decisions `unknown`.

The pair is the machine's sole binding to FR-020. A generic `depends_on` edge is neither required alongside it nor a substitute for it. Keep other requirement dependencies that express a separate dependency. The owning machine names relevant identity kinds, catalogue event kinds, provider bindings, evidence sources and clocks by reference. It declares its local transition and evidence while using the common selection, effect and timer rules.

For example, the M06 managed build route uses provider readback of the exact original accepted submission in queued, admitted or running status. It binds that receipt to the reserved operation and exact case revision, assignment epoch and native worktree before Board records `E040` (`change.started`) and advances `Assigned` to `Building`. The scheduler's `E164` (`build.admitted`) records a distinct provider fact. An ordinary start separately follows its declared worktree binding. M06 references `case`, `assignment`, `build_request` and `provider_receipt` from this registry. [Board FR-057-AC-29](ix://agent-ix/ix-board/FR-057) supplies the managed route's exact qualifications. This contract supplies the shared selection, revision binding and replay semantics.

The following excerpt shows the two machine fields. Supply the approved immutable revision for the machine using this excerpt.

```yaml
operating_contract:
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "<approved immutable dev-team specification revision>"
```

The common event declarations cover evidence, authority and effect facts E001–E009. Non-common event repository and codec ownership must be established by the event catalogue and the corresponding owning specifications. This contract supplies no ownership assignment or numeric allocation for those events.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-020-AC-1 | The common registry defines exactly the 34 T3 identities with one issuing role each, and preserves separate equality and freshness rules for scope, revision and generation. | Inspection |
| FR-020-AC-2 | An event declaration composes all required envelope fields, declares conditional bindings, and distinguishes exact replay from a changed envelope under the same identity. | Inspection |
| FR-020-AC-3 | The five named record kinds carry distinct authority, non-interchangeable contents and explicit references from a committed move to its evidence. | Inspection |
| FR-020-AC-4 | Selection returns unknown for a matching unknown guard even alongside a true guard, returns ambiguous for concurrent true guards, and distinguishes move, verified terminal, waiting, blocked and no applicable transition. | Test |
| FR-020-AC-5 | A protected attempt reserves before execution, commits only with matching verified readback on the reserved revision, and retains or reconciles the same attempt after loss. | Test |
| FR-020-AC-6 | A declared clock expiry produces only its scoped event and never supplies authority for an unrelated result, release or replacement. | Test |
| FR-020-AC-7 | The machine declares one FR-020 binding using `operating_contract.common_contract` and `operating_contract.common_revision`. Its reader requires an approved immutable revision and treats dependent decisions as unknown when the binding is absent or invalid. | Inspection |

## Formal checks

The [guard selection model](../formal/factory-guard-selection.fsl) exercises three guard candidates, including applicability, multiple true guards and unset or live refreshable resume states. The [effect protocol model](../formal/factory-effect-protocol.fsl) exercises one protected intent through loss, readback, reconciliation, release and publication. The adjacent FSL 0.4.1 requests enumerate 24 applicability, 27 terminal eligibility and 768 selection cases, and 24,960 effect phase, signal and evidence combinations with additional traces. Both requests must complete with `true`.

```text
fsl check factory-guard-selection.fsl
fsl run factory-guard-selection.run.json
fsl check factory-effect-protocol.fsl
fsl run factory-effect-protocol.run.json
```

Run these commands from `spec/formal/`. The effect model assumes serialized comparison at the owning authority and a qualified provider readback input. It checks that an unqualified result, stale binding or expiry cannot authorize a protected effect. Actual provider evidence, multi-effect adapters and concurrency guarantees are verified in the owning machine specifications. The finite checks supply evidence for FR-020-AC-4 through FR-020-AC-6.

## Dependencies

[FR-019](./FR-019-role-turn-state-machine.md) defines the role-turn selection and compensation semantics. The event catalogue, provider contracts and owning machine specifications supply the specific event payloads, evidence and policy values through the bindings defined here.
