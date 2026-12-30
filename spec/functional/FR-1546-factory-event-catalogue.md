---
id: FR-1546
title: Factory event catalogue and payload bindings
type: FR
org: agent-ix
relationships:
  - target: ix://agent-ix/dev-team/FR-020
    type: depends_on
---

# FR-1546 · Factory event catalogue and payload bindings

## Description

The factory event boundary shall resolve each event kind and payload schema version through this catalogue. The catalogue constitutes the shared vocabulary for M01–M76. Repositories own their event producers, machine transitions, policies, evidence sources and clock values.

This catalogue accounts for all 319 T3 events and all 134 numbered machine proposals. Its artifact ID is `FR-1546`. It binds to the SWM-1544 contract on dev-team `main` at `aba3ce767b18eb268c1bbbb18876d9297d0da7a9` and the Quire business types on spec-objects-business `main` at `e8dc67c2fc852e5a40e6972e90e30474cb48d043`. The owner and SemanticId columns supply the cross-repository index for drafting. The production issuer and consumer graph, inner owner codecs and independent catalogue review remain open. [SWM-1544](https://linear.app/agent-ix/issue/SWM-1544), [SWM-1546](https://linear.app/agent-ix/issue/SWM-1546).

## Behavior

- The event reader shall resolve the exact kind and wire version before applying any payload or machine rules.
- When a provider protocol supplies an event, its owning adapter shall authenticate the source and bind the original event identity, provider scope and causal evidence before translation.
- When an event lacks a required field, uses an undeclared version or issuer, or presents changed content under an existing event identity, the reader shall retain a typed ingestion finding without admitting a move or effect.
- When a recorded event is replayed, the consumer shall use the original issuer-qualified identity and its durable disposition. Journal append, retry, redelivery, projection and readback preserve the original event envelope.
- An event producer shall record any derived fact with its own event identity and the exact causal event or evidence. Re-emitting an unchanged input to a projection keeps the original identity.
- A machine shall consume only the events authorized in its own pinned specification. An observation, proposal, accepted delivery, terminal build or closed tracker ticket supplies the exact fact named by its producer.
- When an authorized timer expires, the producer shall bind the original deadline instance and clock domain. A timer alone supplies no proof of delivery, execution, shutdown, vacancy, terminal failure or replacement authority.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1546-AC-1 | Every ID in E001–E319 resolves once. The 134 numbered proposals resolve once to a retained event or an explicitly documented disposition. Unused reserved IDs have no event kind. | Analysis |
| FR-1546-AC-2 | Each retained record names the producer, consumer scope, exact subject kind, logical field names, types, requiredness and applicable envelope coordinates. | Inspection |
| FR-1546-AC-3 | Replay of the same issuer-qualified event identity preserves its original fact and result. Wrong issuer, incompatible schema, missing required fields and conflicting payload under an existing identity each have a named refusal. | Test |
| FR-1546-AC-4 | Every numbered consumer or emitter use found in the draft tables traces to a catalogue entry. Every extra edge, unnumbered trigger and legacy translation needing owner acceptance has an explicit disposition. | Analysis |
| FR-1546-AC-5 | A build submission, queue acceptance, admission and case move are independently identifiable. Relay submission, delivery, consumption and settlement and the two wake authorities remain independently identifiable. | Test |
| FR-1546-AC-6 | A catalogue revision declares its schema version, production issuer bindings and machine references against the same approved FR-020 revision. Independent review pins the catalogue and closure evidence for all unresolved findings. | Inspection |

### Verification fixtures

| Criterion | Input cases | Expected record disposition |
|---|---|---|
| FR-1546-AC-1 | E319, E320, E332, E512, E513 and a duplicate E320 name | T3/first proposal/last proposal resolve distinctly. E332 stays reserved. E513 has no declaration. The duplicate is refused. |
| FR-1546-AC-3 | Repeat an identical issuer and event ID, then substitute a different payload, issuer or schema version | The first replay uses the recorded result. Changed content is a conflict. An unapproved issuer or unresolved version cannot supply a move. |
| FR-1546-AC-3 | E134 with verified uniqueness, ambiguous binding, missing coverage and a lease from a different clock instance | Only verified uniqueness includes a chosen binding. Ambiguity and missing coverage retain their source truth. The wrong clock fails binding. |
| FR-1546-AC-5 | E403, E163, E164 and E169, each with the same build request, followed by a forged E040 or an observed terminal result with unknown previous execution | The provider facts remain separately attributable. Only Board issues a verified E040. A Lost E165 requires verified ended custody and carries unknown prior execution when it cannot be proved. |
| FR-1546-AC-5 | E098 without E101, E101 with the wrong epoch, and E376 without E126 | Delivery alone supplies a transport fact. Wrong epoch cannot verify current consumption. The delivered wake does not prove a resumed native turn. |
| FR-1546-AC-5 | A P19 expiry with E376, followed by a proven same-epoch E377 | Keep the original E125 claim, key and E376 receipt. The successor can reconcile that custody through exact original-key readback or approved no-new-effect replay. Final no-effect is settlement evidence. Only exact Runtime E127 `failed` supplies failure, and accepted or terminal custody grants no fresh attempt. |
| FR-1546-AC-2 | E490 from the assessment controller for a declared exempt kind, then the same result for a review-required kind | Accept `not_required` for the exempt kind with exact policy evidence. Refuse the second event. Review-required acceptance or changes requested still needs the independent reviewer. |
| FR-1546-AC-5 | An E210 decision with Continue for an actionable ticket, and a CannotDecide decision with no current assignment proof | Continue names the permitted move and ticket. CannotDecide names the unavailable binding and its evidence owner, and neither disposition releases the turn. |

## Dependencies

The upstream contract is [FR-020](ix://agent-ix/dev-team/FR-020) and its [factory event envelope](ix://agent-ix/dev-team/factory-event-envelope). The contract and Quire type revisions above are the binding baseline for this catalogue.

The I-53 machine specifications supply their producer, consumer and owner codec declarations. The event cross-check verifies the complete producer and consumer graph. The watcher-cycle process supplies E378/E379 runtime bindings. [SWM-1547](https://linear.app/agent-ix/issue/SWM-1547), [SWM-1708](https://linear.app/agent-ix/issue/SWM-1708).

## Envelope and identity

An assignment refers to declared role and task-kind definitions by immutable revision and binds a case of the declared task kind. Role and task-kind identifiers are open declaration references throughout the catalogue. Adding a role or task kind requires its definition and the appropriate grant. The shared payload format and transition rules keep the same types.

The envelope is [factory-event-envelope](ix://agent-ix/dev-team/factory-event-envelope). A number such as E101 identifies a catalogue kind. An occurrence is keyed by FR-020's `event` identity `(kind, issuer, issued_id)`; schema version resolves codecs and model revision resolves decision rules. Repeated transport attempts may carry the same event. At the event boundary the authenticated issuer and its allowed scope are verified together, including for clock and provider facts.

This revision assigns the normalized payload schema version `1` (the string) to all 453 declared kinds. The pair `(canonical E-number, "1")` selects the exact logical payload row and its typed event artifact, whose inner owner values are pinned by the same model release. Every unlisted version or E-number is unsupported. Legacy protocol labels select an explicit decoder whose output is version `1` only on a complete, authenticated translation. Future changes to wire fields, types, requiredness or issuer semantics require a separate declared version and explicit compatibility disposition.

The **Subject** column is the logical envelope subject, independent of optional payload references. An FR-020 identity uses its declared issuer. A lower-level resource or provider subject uses the owning machine's named identity contract. A request before resource creation uses an issuer-attributed request identity. E121 uses a wait request identity until E122 provides a registered wait. E127 carries the E121 request reference even when registration failed before a wait existed.

### Coordinate notation

Each row shows its required context. A plain symbol is required. A symbol ending in `?` is required when its declared condition applies. All are issuer-bound coordinates, and inapplicable coordinates are omitted.

| Symbol | Envelope field | Conditional presence |
|---|---|---|
| P | `program_revision` | The subject or operation belongs to a governed program. Read the governing revision from Board. |
| C | `case_revision` | A process case is the event subject or the effect or observation claims to apply to a specific case. |
| A | `assignment_epoch` | The event claims current assignment ownership, transfers or releases it, or alters an existing assignment-bound operation. Proposed ownership precedes the current epoch. |
| S | `session_generation` | The event acts for or makes a claim about an exact native session. Retirement and replacement bind the prior generation and any replacement as declared. |
| V | `provider_generation` | A replaceable provider, resource lease, directory publication, execution seat, agent or placement supplies current authority for the fact. |
| I | `effect_intent_id` | The event concerns an authorized external effect or its receipt, reconciliation or verified refusal. A move with no effect has no intent. |

A coordinate in the payload and a matching envelope coordinate use the same issuer and value. When both prior and new coordinates appear, the envelope binds the subject at the revision observed by the authorized producer. The payload binds each side explicitly. Disagreement or a missing required binding leaves dependent guards unknown. External effect actors continue under the authority of FR-020 and their local machine. This table grants readers no permission to execute a move.

### Causal roots

The following kinds may be roots only at the authenticated external boundary named in the producer column. They retain provider scope, source identity and an original source observation. When the producer has a catalogue predecessor, it cites that predecessor even for a root-eligible kind.

| Boundary | Draft root candidates |
|---|---|
| Authorized request or creation from outside a machine | E010, E015, E021, E050, E056, E071, E079, E093, E112, E121, E132, E141, E189, E197, E209, E222, E243, E263, E267, E271, E284, E294, E380, E400, E403, E445, E463, E468, E473, E485, E508 |
| Independently observed provider, native or source fact | E001, E065, E066, E067, E068, E069, E070, E080, E128, E129, E130, E131, E151, E185, E186, E187, E188, E201, E205, E215, E231, E260, E305, E365, E406, E426, E444, E464 |

All other kinds require a recorded cause. A timer uses the event that declared or armed its deadline. A terminal outcome uses its original request or attempt. A projection or replay preserves the original causation. An unrecognized boundary yields a diagnostic record with its raw source reference. Treating a draft root candidate as authoritative requires acceptance from its owning I-53 SPEC.

### Logical payload types and presence

- `field:Type` is required. `Type[]` is an ordered collection whose empty form means a verified empty result wherever emptiness affects a predicate. An absent collection stays unknown. `Type?` is conditional under the table below. Null is not a substitute for an omitted conditional property or a missing observation.
- `enum(a,b)` is closed for this draft shape. `Choice(tag:Type,...)` is a tagged product with exactly one declared arm. `Unit` has no fields. `Truth` has the FR-020 three values. `Bool` has only true or false. `Count`, `Ordinal` and `Bytes` are nonnegative integers, interpreted in their declared units. Durations include unit and clock domain. `Instant` includes a declared epoch and clock domain. `TimeWindow` has ordered start and end with a named clock domain.
- Domain IDs or references resolve by declared kind and issuer to an immutable record at an exact revision, generation or round when that subject has one. `GitRef` and `GitCommit` distinguish a branch or tag name from a repository-qualified commit. `Reason` carries a typed owner-defined code and optional explanatory text. `AuthorityRef` cites the scoped origin proof. `EvidenceRef` identifies the immutable record, its issuer, original subject and applicable revision. Receipt references preserve the exact executing provider, and observations cannot substitute for them.
- Owner-defined data below is by reference to one versioned producer-owned spec, with concrete fields in that spec. The draft does not choose private provider payload layouts, resource thresholds or clock values. `CommandRef`, `GateTokenRef`, `DispatchTokenRef`, `HomeRef` and credential-adjacent references contain no secret or raw token material. Where the required owner schema is unregistered, unresolved or incompatible, validation fails. The logical aliases here are provisional until the owning spec is pinned.

| Conditional fields | Presence rule |
|---|---|
| E012 `ticket` | Present only when the planned intake acceptance includes a verified ticket readback. A decision to create or bind a ticket may precede the readback and emits no ticket reference. |
| E014 `duplicate_of` | Required exactly for `duplicate`. Name the original request, or the independently resolved target with its verification evidence. A declined request has no duplicate target. |
| E060 `duration` | Required exactly for `pause=timed`. Only the timed arm has an expiry. `manual_only` persists until an independently authorized control revision changes it. |
| E081 `available_capacity` | Required when the source supplies verified measured capacity. Preserve zero as a value. Unmeasured or expired evidence cannot supply a quantity. Administrative states may carry an independently current measurement. |
| E083 `disposition` | `complete` requires full campaign coverage. A deadline with incomplete coverage uses `incomplete` with its exact clock or completion evidence and preserves all accepted observations. |
| E008 `last_known_result` | Required when an attributable result was observed before the failure boundary. Its absence claims no result. |
| E118 `previous_owner`, E374 `prior_custodian` | Present when prior ownership was established. M16/M22 still distinguish a proven vacancy from unavailable ownership evidence. |
| E127 `wait` | Required for any admitted or registered wait. A failed request before creation cites the E121 request and names no registered wait. |
| E124 `triggering_event` | Required exact issuer-qualified E165 from the bound build provider or the authenticated expiry fact from the timer declared for this wait. Only Runtime publishes E124, in the same protected outbox commit as Due, once per `(wait, declared trigger)`. |
| E126 `custody` | Required when acknowledging a Relay transport wake. Compare the preserved claim, delivery key and accepted E376 receipt, then verify the exact Runtime observation in the current registration generation. |
| E132 `expected_revision`, E133 `last_publication` | Present when the request is revision-guarded or prior publication exists respectively. A lookup without a prior publication retains its coverage verdict. |
| E134 `binding` | Required exactly when the result is a verified unique registration. Ambiguity leaves no chosen binding. |
| E159 `transition`, E160 `intent`, E210 `next_move` | Required for a selected move, an external effect attempt, or a Stop decision that contains an authorized continuation respectively. |
| E163 and E403 `case_binding` | Required for managed requests. The exact requester, case revision, owner epoch and request bind the evidence. Unmanaged requests make no managed case claim. |
| E165 `placement`, `execution_attempt`, `exit`, `reason` | Include exact placement and attempt coordinates when established and the exit only when verified. `ran=false` requires authoritative refusal or nonexecution, and `ran=unknown` is limited to a Lost result with proved ended custody but no proof of prior execution. A nonsuccess outcome names its reason. A placement may still be present when the command never ran. |
| E187 `prior_head`, `current_head` | A create has current head. A deletion has prior head. An update has both. Both absent is invalid. |
| E200 `current_head` | Present when a provider readback established the exact head. An absent head does not prove a moved ref or final nonexecution. |
| E206 `resources`, `exclusions` | Required ordered lists of exact owner-qualified resources. Preserve each item's position and attribution. Empty records an explicitly empty list. A request cannot override an exclusion or replace resource custody proof. |
| E207 `resource_dispositions` | Required ordered list of scoped resource-owner evidence. Empty, partial or mixed evidence alone cannot settle a cleanup duty or release capacity. |
| E220 `combined_test` | Present when a test request exists for the pinned members and base. Group formation alone supplies no tested result. |
| E225 `continuation` | Required for a nonfinal page. The adapter declares whether a complete page is final. |
| E229, E233, E460 `retry_at` | Present when the owner has established the next permitted scheduled retry. An indefinite hold carries its reason. |
| E231 `reset_at` | Present for a quota dimension with a verified provider reset. No reset time grants replenishment. |
| E330 `plan_item` | Required exactly for `origin=plan`, with the matching item under the immutable E026 plan revision. The `origin=intake` arm points to E012 and requires a verified ticket before case creation. |
| E342 `message` | Present if Relay issued a message ID. A failure before enqueue preserves the assignment and the original correlated attempt. |
| E370 `assignment_scope`, `scope_issue` | Managed `current` requires the exact immutable assignment scope. `authority_uncertain` requires a named unresolved scope issue and holds dispatch. A verified mismatch yields `assignment_scope_mismatch` and refuses new dispatch. Reconcile historical custody under the original scope. |
| E371 `assignment_scope` | Required. Match the original checked scope at the protected reservation and before submission. A reservation does not grant a role or task-kind definition. |
| E373 `offer_revision`, `deadline`, `last_receipt` | Match the exact open durable offer and its P20 clock. The deadline's defining event is the E073, E074 or E076 that created that offer. Include `last_receipt` when a verified handoff receipt exists. A dead-letter receipt cannot issue E373. |
| E383 `wait` | Required on a wait-driven resume. An independently authorized resume uses its actual cause and native generation. |
| E138 `scope` wake arms | `wake_claim` binds P1 to E125, the original claim/key and target generation. `wake` binds P19 to E376 and preserves the original provider receipt. Clock expiry does not prove non-submission or final no-effect. T14 also requires exact E368; T16 uses the separately verified provider classification. T17 projects only exact Runtime E127 `failed` for that custody. |
| E377 `custody` | The `unclaimed` arm requires evidence of no committed claim. The `committed` arm carries the exact prior claim and delivery key and cites the original receipt if accepted. The new registration generation changes the reconciliation binding only. An old receipt retains its observed generation. |
| E399 `stop_request` | Required. Match the exact issuer-qualified E209 occurrence and native turn in the current session generation. Consume authorization at most once with the recorded Stop disposition. A stale, mismatched or spent override supplies no release. |
| E490 `exemption` | Required exactly for `not_required`. The assessment controller supplies the assessment kind, exact policy rule and immutable policy revision that declares exemption, bound to this draft revision. For `accepted` and `changes_requested`, only the independent reviewer can issue the event. |
| E491 `finding_actions` | Required ordered list. Each indexed finding has one attributable action with an owner or a recorded no-action reason. Empty qualifies only for a verified empty finding set. |
| E408 `reason`, E464 `cause` | Required for held, refused, degraded, unreachable or failed outcomes as applicable. |
| E411 `last_process_identity` | Present when a process identity was observed. Loss of the supervisor alone does not permit replacement. |

Additional context values in producer payloads bind by reference rather than copying the contract's five record kinds. A compound payload describes a causal record, not a new reducer or authority.

## Reconciliation decisions

| Boundary | Draft disposition | Required evidence and consumers |
|---|---|---|
| Work proposal, acceptance and case creation | Keep E010, E012 and E330 separate. | M01 owns the proposal and intake acceptance. Only the Board case controller creates the case under M06. |
| Program control versus completion | Keep E024 as the authenticated control request or control revision and E324 as the completion fact after final inventory. | M03 verifies inventory. M07/M09 can read control provenance without inferring terminal custody. |
| Design retirement and withdrawal | Keep E020 for successor or withdrawal of the approved revision and E331 for a withdrawn proposal before approval. | M02 chooses the disposition from the revision history. |
| Assignment, handoff and adoption | Keep E073, E105 and E075 separate. | Board commit, recipient acted proof and Board adoption are issued by different authorities. Adoption binds the exact recipient/session generation and epoch. |
| Cadence across repository-owned jobs | E243–E248 and E460–E462 are shared dev-team events. | M57 is specified in Board, while each service's authorized owner and worker supplies its own declaration, scheduler outcome and execution receipt. Board activity projection preserves the original occurrence. |
| Relay submit, settle and act | Keep E364, E098, E101, E102 and E105 separate. | Native provider acceptance and independently verified consumption can arrive in different orders. Relay settles original/attempt custody, and only a verified recipient can attest handoff action. E105 is its authenticated Relay Acted fact. Board M21 reads E105 and separately issues E075 on adoption. |
| Wake delivery and resume | Keep E376 transport receipt and E126 verified resume as separate kinds. Fold the T3 E127 `rebound` draft value into E377 when both generations and the same wait are verified. | M24 log retains exact wait/claim/session/causation. E127 includes the draft's `resumed` completion outcome from M24-T15, with E126 as cause. A late delivery cannot silently resume. |
| Wake timeout and successor custody | T16 keeps E376 accepted custody at P19 timeout for original-key readback or verified no-new-effect replay. Final no-effect supplies Runtime settlement evidence. T19 projects one original Runtime E377 across a proven same-epoch successor and fences unused prior-generation authority. | E125/E376/E377 join by exact wait, claim and key. E138 names the receipt and clock instance. A subsequent claim requires a live nonterminal Runtime registration, exact settled pre-submission E368 proof and distinct one-use Runtime T34 authority at claim and submit. E377 neither reconstructs receipt identity nor proves native resume. |
| Exempt assessment review | D-108 adds the explicit E490 `not_required` outcome within the existing assessment lifecycle. | M67 accepts this outcome from its assessment controller only when the exact assessment-kind policy declares exemption. Preserve the reason and policy revision in the assessment record. |
| Build submission, queue, admission and case work | Keep E403, E163, E164, E169 and E040 separate. | The requester submits, the queue accepts, the local scheduler admits, the supervisor proves execution and Board records the guarded case move. M06 may observe E164 without selecting E040. |
| Release of Runtime placement and build return | Keep E398 under Runtime operation/reservation scope and E173 under ix-build queue placement custody. | Both use their own identity and issuing authority. Similar release language establishes no equivalence. |
| Build custody and artifact result | Keep E172, E175, E180, E165 and E182 separate. | No-start, fence, exit verification, terminal request and artifact publication establish distinct claims. A timeout keeps custody indeterminate. |
| Review and provider merge | Keep E196, E420, E195, E200 and E201 separate. | A superseded head does not dispose of findings. Intent refusal and an actual repository merge are different provider outcomes. |
| Cancel, close and reopen | Keep E048, E205 and E426 separate. | Cancellation ends its own case path and does not establish delivery. Linear issues E205/E426. M48 may read provider receipts or trigger a verified projection without claiming it issued a tracker fact. |
| Append and replay | M55 issues E240/E241. Treat M63, M64 and M66 draft E240 outputs as append requests that receive the journal's actual event. | Cite the original appended fact and journal sequence. An append receipt does not cause its own append. A replay derives no new event from redelivery. |
| Scheduled duty lapse and closure | Keep E495 as proved supersession and E494 as the closure result with `lapsed`. | M68-T22 preserves the old miss and the exact replacement. If the transition reads E495 already recorded, its E495 output is projection of the same occurrence. |
| Watcher step outcomes | Keep E378 and E379. They are produced by the watcher process rather than an Mxx transition row. | The watcher logs per-step outcome and duration, and M57/M58 read cycle and fault observations. Link I-53 SWM-1708 and the 5.3 watcher table. |
| Intake classification | Keep E500 as advisory classification with a bounded search trace. | M69 owns tooling intake. M01 addition remains conditional on the shared intake design. |
| Native protocol compatibility | Preserve original facts in versioned decoders. Legacy aliases must declare source format/version and the exact target fields. | Use the legacy translation table. Undeclared, inadequate or ambiguous adapters emit a located ingestion finding, with no authoritative normalized effect fact. |

### Legacy protocol translations

| Source protocol | Proposed target | Boundary retained |
|---|---|---|
| Board factory journal plan, assignment, handoff, moves and takeback | E026–E049, E071–E078, E105 and E158–E162 by exact source variant | Retain historic decoder, record ownership, source revision and binding. |
| GitHub opened, draft, push, conflict/check, closed, merged | E185, E186, E187, E188 and E201 | A closed, unmerged PR uses status change. A merge requires the read-back merge commit and head, and is not inferred from closed status. |
| Linear issue transitions and blocker links | E205, E426, E028 or E001 by source kind | Preserve exact tracker revision, edge identities and origin. A generic tracker move does not declare a case lifecycle move. |
| Relay Queued, AttemptStarted, Delivered, Acknowledged, Acted, timeout, Requeued, Redelivered, DeadLettered, Removed | E094, E096, E098, E102, E105, E103, E100, E100, E104, E140 | Acted differs from E101 consumption. Timeout maps only to the scope the cause attests. Redelivered keeps the original ID and has its own attempt. |
| Relay native PreTool, PostTool, Prompt, Blocked, Idle, Stop, SessionStart/End | E128, E129, E067, E069, E070, E209, E065/E066, with E112 only when its registration conditions hold | Each adapter binds the exact native thread, turn and generation. Native idle evidence is not proof of terminal disposition. |
| ix-build Queued, Admitted, Started, Ended and capacity sample | E163, E164, E169, E165 and E080 | A request ID persists across placement, while placement, lease and execution attempts remain separately attributable. |
| Forecast issuance/outcomes, intervention and rounds | E257–E259, E267–E270 and E271–E273 | A forecast result is not an access or execution grant. Retain forecast/population and observed period. |
| Source gap, resumed and conflict | E238, E239 and E003 | A guessed cursor or expired cache does not manufacture source coverage. |
| ix-flow run, phase, gate, interview and item event kinds | E284–E293 | Preserve declared IDs and attach required host or policy evidence to auto acknowledgement or system seeding. |

## Coverage and open decisions

Source pointers labelled `T3` and `5.1` through `5.10` identify the numbered draft source and line from the SWM-1546 audit. The tracker holds the source evidence bundle. [SWM-1546 source audit](https://linear.app/agent-ix/issue/SWM-1546#comment-46ce2303).

The source audit read the numbered rows of T3 §6 and all ten machine drafts. It extracted 1,819 identified transition and provider rows. Some drafts also express decisions in guard tables or prose. In the catalogue, **Listed** is the current source consumer set, **Rows** are candidate uses explicitly numbered in machine event cells, and **Review additions** names rows outside the listed set. A row may cite an event as a causal input. Those references therefore require classification and owner confirmation before expanding authority.

The audit found 451 numbered kinds in transition or provider rows and the other two in the watcher procedure. It recorded 173 additional candidate consumer edges across 97 kinds and 440 listed edges without a numbered row across 244 kinds. A listed edge without a numbered transition may be a guard read or projection. It remains listed until the owning machine dispositions it. The 224 rows without a numbered trigger and the nine nonempty unnumbered output cells are indexed in the appendices. The 339 rows echoing an incoming event as output require replay or projection treatment unless a different fact was committed.

Of the 193 numeric positions E320–E512, 134 are occupied. Each of the 59 unused slots stays reserved. Source ranges larger than E512 allocate nothing beyond this catalogue. The tables preserve every input event row with a rationale or direct source. Further cross-reference checking belongs to SWM-1547. The machine-specific FSL obligations in T3 §12.6 consume the audited vocabulary. The finite catalogue checks distinguish declared and unallocated IDs, conflicting occurrence identity and the E490 exempt-kind outcome. They establish these properties within the model bounds.

## Catalogue

The canonical SemanticId is `ix://agent-ix/<owner-repo>/E###`. The E-number retains its exact case. Each repository publishes its own typed event artifacts under `spec/events/E###.md`. `dev-team` publishes the common E001–E009 and the events genuinely emitted by authorities in several repositories. Use the index ID when linking across repositories. The emitting column identifies the authority's machine or process. Echoing an input ID, requesting another controller's effect or projecting an existing fact leaves the original issuing authority and repository intact. Source consumer columns distinguish listed use from evidence requiring owner sign-off.

All 40 proposals in E360–E379 and E380–E399 retain their numbers. E399 is Runtime's verified-operator Stop exception input, distinct from E209 Stop requested and E210 Stop decided. E376 carries Relay's accepted transport receipt. E377 is Runtime's same-wait successor binding. E378 and E379 are Relay watcher process outputs. E398 is Runtime placement release or settlement. E173 is ix-build placement return. Unnumbered trigger and output rows remain owner actions in the appendices.


Each row specifies logical version 1 in this draft. The final wire codec and enum names are pinned beside the owning declaration. Unless the disposition says otherwise, a proposed event is retained provisionally as a distinct fact. Producer roles below are the source authority descriptions and must bind to a concrete authenticated issuer; multiple rows may observe the same fact under a single issuer.


### T3 evidence, authority and effects

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E001 `evidence.observed` | Owning source adapter | `fact_key` | — | `fact_key:FactKey`, `value:FactValue`, `revision:Revision`, `coverage:Coverage` | M08, M10, M11, M29, M31, M32, M50, M51, M52, M53, M54, M55, M56 | M04, M06, M47, M48, M55, M73, M76 | M04, M06, M47, M48, M73, M76 | Carry T3 · `T3:1482` | `dev-team` | `ix://agent-ix/dev-team/E001` | Shared FR-020, M01–M76 |
| E002 `evidence.expired` | Source clock | `fact_key` | — | `fact_key:FactKey`, `original_at:Instant`, `expires_at:Instant`, `deadline:DeadlineRef` | M08, M10, M11, M29, M30, M31, M32, M51 | M13, M14, M32, M51, M52, M55 | M13, M14, M52, M55 | Carry T3 · `T3:1483` | `dev-team` | `ix://agent-ix/dev-team/E002` | Shared FR-020, M01–M76 |
| E003 `evidence.conflicted` | Controller | `fact_key` | — | `fact_keys:FactKey[]`, `competing_values:FactValue[]`, `source_identities:SourceIdentity[]` | M11, M29, M30, M31, M32, M55 | M14, M32, M55 | M14 | Carry T3 · `T3:1484` | `dev-team` | `ix://agent-ix/dev-team/E003` | Shared FR-020, M01–M76 |
| E004 `effect.authorized` | Board case controller | `effect_intent` | C A? I | `intent:EffectIntent`, `move:TransitionId`, `actor:Principal`, `revision:CaseRevision`, `expires_at:Instant` | M31, M47, M48 | M31, M32, M47, M55 | M32, M55 | Carry T3 · `T3:1485` | `dev-team` | `ix://agent-ix/dev-team/E004` | Shared FR-020, M01–M76 |
| E005 `effect.dispatched` | Provider adapter | `effect_intent` | C? A? I | `intent:EffectIntent`, `operation:OperationRef`, `attempt:AttemptRef` | M31, M47, M48 | M31, M32, M45, M47, M48, M55, M74 | M32, M45, M55, M74 | Retain provider fact; foreign table outputs are provider routing/readback · `T3:1486` | `dev-team` | `ix://agent-ix/dev-team/E005` | Shared FR-020, M01–M76 |
| E006 `effect.confirmed` | Provider adapter | `effect_intent` | C? A? I | `intent:EffectIntent`, `provider_receipt:ProviderReceipt`, `observed_result:Outcome` | M06, M07, M12, M31, M32, M47, M48 | M31, M32, M47, M48, M51, M55 | M51, M55 | Carry T3 · `T3:1487` | `dev-team` | `ix://agent-ix/dev-team/E006` | Shared FR-020, M01–M76 |
| E007 `effect.refused` | Provider adapter | `effect_intent` | C? A? I | `intent:EffectIntent`, `reason:Reason`, `evidence:EvidenceRef[]` | M14, M29, M31, M32 | M14, M29, M31, M32, M45, M48, M55, M74 | M45, M48, M55, M74 | Carry T3 · `T3:1488` | `dev-team` | `ix://agent-ix/dev-team/E007` | Shared FR-020, M01–M76 |
| E008 `effect.uncertain` | Provider adapter | `effect_intent` | C? A? I | `intent:EffectIntent`, `boundary:FailureBoundary`, `last_known_result:Outcome?` | M14, M29, M30, M31, M32, M47, M48 | M01, M14, M29, M31, M32, M44, M45, M47, M48, M51, M55, M74 | M01, M44, M45, M51, M55, M74 | Carry T3 · `T3:1489` | `dev-team` | `ix://agent-ix/dev-team/E008` | Shared FR-020, M01–M76 |
| E009 `effect.reconciled` | Reconciliation controller | `effect_intent` | C? A? I | `intent:EffectIntent`, `verified_outcome:Outcome`, `provider_evidence:EvidenceRef[]` | M06, M07, M12, M29, M31, M32, M47, M48 | M29, M31, M32, M44, M45, M47, M48, M49, M55, M74 | M44, M45, M49, M55, M74 | Carry T3 · `T3:1490` | `dev-team` | `ix://agent-ix/dev-team/E009` | Shared FR-020, M01–M76 |

### T3 intake, specification and plan

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E010 `work.proposed` | Owner, requester or reporting lead | `work_request` | — | `request:WorkRequest`, `origin:SourceIdentity`, `scope:ScopeRef` | M01, M69 | M01, M69 | — | Carry T3 · `T3:1496` | `dev-team` | `ix://agent-ix/dev-team/E010` | M01/M06/M67 intake producers |
| E011 `work.clarification_requested` | Planner | `work_request` | — | `request:WorkRequest`, `missing_information:ClarificationQuestion[]` | M01, M69 | M01, M69 | — | Carry T3 · `T3:1497` | `ix-board` | `ix://agent-ix/ix-board/E011` | M01/M69 intake controller |
| E012 `work.accepted` | Planner | `work_request` | — | `request:WorkRequest`, `ticket:Ticket?`, `acceptance:DecisionRef` | M01, M06, M69 | M01, M06, M69 | — | Ticket reference requires verified readback · `T3:1498` | `ix-board` | `ix://agent-ix/ix-board/E012` | M01/M69 intake controller |
| E013 `work.folded` | Planner | `work_request` | — | `request:WorkRequest`, `destination_ticket:Ticket` | M01, M69 | M01, M69 | — | Carry T3 · `T3:1499` | `ix-board` | `ix://agent-ix/ix-board/E013` | M01/M69 intake controller |
| E014 `work.disposed` | Planner | `work_request` | — | `request:WorkRequest`, `outcome:enum(duplicate,declined)`, `reason:Reason`, `duplicate_of:Choice(request:WorkRequest,resolved:VerifiedDuplicateTarget)?` | M01, M69 | M01, M69 | — | Duplicate preserves its verified target · `T3:1500`, M01-T07 | `ix-board` | `ix://agent-ix/ix-board/E014` | M01/M69 intake controller |
| E015 `spec.declared` | Spec steward or planner | `specification` | — | `specification:SpecRef`, `revision:SpecRevision`, `requirements:RequirementRef[]` | M02, M70 | M02, M70 | — | Carry T3 · `T3:1501` | `quoin` | `ix://agent-ix/quoin/E015` | M02 |
| E016 `design.submitted` | Designer | `specification` | — | `design_revision:SpecRevision`, `machines:MachineId[]`, `contracts:SpecRef[]` | M02, M70 | M02, M70 | — | Carry T3 · `T3:1502` | `quoin` | `ix://agent-ix/quoin/E016` | M02 |
| E017 `design.reviewed` | Independent design reviewer | `specification` | — | `revision:SpecRevision`, `methods:ReviewMethod[]`, `findings:Finding[]` | M02, M70 | M02, M70 | — | Carry T3 · `T3:1503` | `quoin` | `ix://agent-ix/quoin/E017` | M02 |
| E018 `design.approved` | Authorized design owner | `specification` | — | `revision:SpecRevision`, `acceptance_evidence:EvidenceRef[]` | M02, M06, M35, M70 | M02, M06, M35, M70 | — | Carry T3 · `T3:1504` | `quoin` | `ix://agent-ix/quoin/E018` | M02 |
| E019 `design.changes_requested` | Design reviewer | `specification` | — | `revision:SpecRevision`, `required_changes:Finding[]` | M02, M35, M70 | M02, M35, M70 | — | Carry T3 · `T3:1505` | `quoin` | `ix://agent-ix/quoin/E019` | M02 |
| E020 `design.retired` | Specification owner | `specification` | — | `revision:SpecRevision`, `disposition:Choice(successor:SpecRef,withdrawn:Reason)` | M02, M35, M70 | M02, M35, M45, M70 | M45 | Retain approved revision retirement; distinguish E331 · `T3:1506` | `quoin` | `ix://agent-ix/quoin/E020` | M02 |
| E021 `program.created` | Planner | `program` | P | `program:Program`, `mandate:MandateRef`, `owner:Principal` | M03 | M03 | — | Carry T3 · `T3:1507` | `ix-board` | `ix://agent-ix/ix-board/E021` | M03 |
| E022 `program.validated` | Board | `program` | P | `scope:ScopeRef`, `roster:RosterRef`, `mode:ExecutionMode`, `results:ValidationResult` | M03, M08 | M03, M09 | M09 | Carry T3 · `T3:1508` | `ix-board` | `ix://agent-ix/ix-board/E022` | M03 |
| E023 `program.activated` | Planner | `program` | P | `program_revision:ProgramRevision`, `authority:AuthorityRef` | M03, M04, M07 | M03 | — | Carry T3 · `T3:1509` | `ix-board` | `ix://agent-ix/ix-board/E023` | M03 |
| E024 `program.control_changed` | Authorized owner | `program` | P | `revision:ProgramRevision`, `action:enum(pause,resume,complete)` | M03, M07, M09 | M03, M07, M09 | — | Retain control event; distinguish E324 completion · `T3:1510` | `ix-board` | `ix://agent-ix/ix-board/E024` | M03 |
| E025 `program.retired` | Program owner | `program` | P | `final_revision:ProgramRevision`, `disposition:Disposition` | M03, M07, M09 | M03, M07 | — | Carry T3 · `T3:1511` | `ix-board` | `ix://agent-ix/ix-board/E025` | M03 |
| E026 `plan.item_added` | Planner | `plan` | — | `ticket:Ticket`, `scope:ScopeRef`, `specification:SpecRef`, `order:Ordinal` | M04, M06, M43 | M01, M04, M69 | M01, M69 | Carry T3 · `T3:1512` | `ix-board` | `ix://agent-ix/ix-board/E026` | M04 |
| E027 `plan.order_set` | Planner | `plan` | — | `ordered_members:PlanItemRef[]`, `layers:PlanLayer[]`, `dependencies:DependencyRef[]` | M04, M08, M43 | M04 | — | Carry T3 · `T3:1513` | `ix-board` | `ix://agent-ix/ix-board/E027` | M04 |
| E028 `plan.constraints_set` | Planner | `plan` | — | `waits:WaitConstraint[]`, `radius:ScopeRadius`, `verification:VerificationContract`, `allocation_mode:AllocationMode` | M04, M08, M11 | M04 | — | Carry T3 · `T3:1514` | `ix-board` | `ix://agent-ix/ix-board/E028` | M04 |
| E029 `plan.committed` | Board planning controller | `plan` | — | `validated_revision:PlanRevision`, `plan:Plan`, `graph:DependencyGraphRef` | M03, M04, M05, M06, M07, M08, M12, M43 | M04, M06, M43 | — | Carry T3 · `T3:1515` | `ix-board` | `ix://agent-ix/ix-board/E029` | M04 |
| E030 `plan.hold_changed` | Planner or authorized controller | `plan` | — | `hold:HoldRef`, `cause:Reason`, `affected_subjects:SubjectRef[]`, `release_condition:TriggerRef` | M04, M06, M08, M11, M43, M44 | M04, M06, M43 | — | Carry T3 · `T3:1516` | `ix-board` | `ix://agent-ix/ix-board/E030` | M04 |
| E031 `plan.revised` | Planner | `plan` | — | `previous_revision:PlanRevision`, `current_revision:PlanRevision`, `changed_members:PlanItemRef[]` | M04, M05, M06, M07, M08, M12, M43, M44 | M04, M05, M43 | — | Carry T3 · `T3:1517` | `ix-board` | `ix://agent-ix/ix-board/E031` | M04 |
| E032 `grant.proposed` | Planner | `approval` | P? | `grant_kind:GrantKind`, `tickets:Ticket[]`, `project:ProjectRef`, `lanes:LaneAddress[]`, `limits:PolicyRef` | M05 | M05 | — | Carry T3 · `T3:1518` | `ix-board` | `ix://agent-ix/ix-board/E032` | M05 |
| E033 `grant.approved` | Planner | `approval` | P | `grant:Approval`, `scope_revision:ProgramRevision`, `approval_evidence:EvidenceRef[]` | M05, M06 | M05, M06 | — | Carry T3 · `T3:1519` | `ix-board` | `ix://agent-ix/ix-board/E033` | M05 |
| E034 `grant.enabled` | Coordinator or authorized project controller | `approval` | P? | `grant:Approval`, `activation_revision:Revision` | M05, M12 | M05 | — | Carry T3 · `T3:1520` | `ix-board` | `ix://agent-ix/ix-board/E034` | M05 |
| E035 `grant.claimed` | Board | `approval` | P? | `grant:Approval`, `target:Choice(ticket:Ticket,project:ProjectRef)`, `claim:GrantClaimRef` | M05, M12 | M05 | — | Carry T3 · `T3:1521` | `ix-board` | `ix://agent-ix/ix-board/E035` | M05 |
| E036 `grant.consumed` | Board | `approval` | P? | `grant:Approval`, `spent_member:SubjectRef`, `receipt:Choice(assignment:Assignment,project:ProviderReceipt)` | M05, M12 | M05 | — | Carry T3 · `T3:1522` | `ix-board` | `ix://agent-ix/ix-board/E036` | M05 |
| E037 `grant.ended` | Planner or grant controller | `approval` | P? | `grant:Approval`, `outcome:enum(exhausted,revoked,expired)` | M05, M07, M11 | M05 | — | Carry T3 · `T3:1523` | `ix-board` | `ix://agent-ix/ix-board/E037` | M05 |

### T3 change and coordinator

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E038 `change.ready` | Board planning controller | `case` | P? C A? | `case:Case`, `eligibility:DecisionRef`, `approval_evidence:EvidenceRef[]` | M06, M08, M11, M12, M43 | M06 | — | Carry T3 · `T3:1529` | `ix-board` | `ix://agent-ix/ix-board/E038` | M06 |
| E039 `change.assigned` | Board assignment controller | `case` | P? C A | `case:Case`, `lane:LaneAddress`, `assignment_epoch:AssignmentEpoch` | M06, M11, M12, M21 | M06, M12 | — | Carry T3 · `T3:1530` | `ix-board` | `ix://agent-ix/ix-board/E039` | M06 |
| E040 `change.started` | Board after verified coder or managed submission | `case` | P? C A? | `case:Case`, `binding:Choice(worktree:Worktree,request:BuildRequest)` | M06, M11, M35, M43 | M06, M35 | — | Retain Board process move; E163 and E164 are inputs only · `T3:1531` | `ix-board` | `ix://agent-ix/ix-board/E040` | M06 |
| E041 `change.frozen` | Code lead through Board | `case` | P? C A? | `case:Case`, `pr:RepositoryCandidate`, `head:GitCommit`, `evidence:EvidenceRef[]` | M06, M11, M35, M43, M45 | M06, M35, M47 | M47 | Carry T3 · `T3:1532` | `ix-board` | `ix://agent-ix/ix-board/E041` | M06 |
| E042 `change.findings_recorded` | Board review authority | `case` | P? C A? | `case:Case`, `review:Review`, `finding_ids:Finding[]` | M06, M11, M35, M43, M46 | M06, M35, M43 | — | Carry T3 · `T3:1533` | `ix-board` | `ix://agent-ix/ix-board/E042` | M06 |
| E043 `change.refrozen` | Code lead through Board | `case` | P? C A? | `case:Case`, `head:GitCommit`, `disposition_evidence:EvidenceRef[]` | M06, M11, M35, M43, M45 | M06, M35, M47 | M47 | Carry T3 · `T3:1534` | `ix-board` | `ix://agent-ix/ix-board/E043` | M06 |
| E044 `change.blocked` | Authorized case owner | `case` | P? C A? | `case:Case`, `cause:Reason`, `responsible_party:Principal`, `resume_trigger:TriggerRef` | M06, M11, M14, M35, M43 | M06, M35 | — | Carry T3 · `T3:1535` | `ix-board` | `ix://agent-ix/ix-board/E044` | M06 |
| E045 `change.unblocked` | Board after verified trigger | `case` | P? C A? | `case:Case`, `prior_state:StateId`, `evidence:EvidenceRef[]` | M06, M11, M43 | M06, M29, M43, M47 | M29, M47 | Carry T3 · `T3:1536` | `ix-board` | `ix://agent-ix/ix-board/E045` | M06 |
| E046 `change.escalated` | Authorized lead | `case` | P? C A? | `case:Case`, `decision_request:Escalation` | M06, M14, M23 | M06 | — | Carry T3 · `T3:1537` | `ix-board` | `ix://agent-ix/ix-board/E046` | M06 |
| E047 `change.decision_applied` | Board | `case` | P? C A? | `case:Case`, `operator_decision:DecisionRef`, `resulting_move:TransitionId` | M06, M07, M11 | M06 | — | Carry T3 · `T3:1538` | `ix-board` | `ix://agent-ix/ix-board/E047` | M06 |
| E048 `change.cancelled` | Authorized case owner | `case` | P? C A? | `case:Case`, `reason:Reason`, `remaining_custody:CustodyRef[]` | M06, M11, M43, M49 | M04, M06, M35, M47, M48 | M04, M35, M47, M48 | Carry T3 · `T3:1539` | `ix-board` | `ix://agent-ix/ix-board/E048` | M06 |
| E049 `change.returned` | Board assignment controller | `case` | P? C A? | `case:Case`, `preserved_evidence:EvidenceRef[]`, `release_disposition:Disposition` | M06, M11, M12, M49 | M05, M06, M12, M35 | M05, M35 | Carry T3 · `T3:1540` | `ix-board` | `ix://agent-ix/ix-board/E049` | M06/M12/M43/M49 |
| E050 `coordinator.opened` | Coordinator or cadence controller | `coordinator_pass` | P | `pass:CoordinatorPass`, `program_revision:ProgramRevision`, `initial_obligations:Obligation[]` | M07, M29 | M07, M29 | — | Carry T3 · `T3:1541` | `ix-board` | `ix://agent-ix/ix-board/E050` | M07 |
| E051 `coordinator.begun` | Board case controller | `coordinator_pass` | P? | `pass:CoordinatorPass`, `identity:Principal`, `observation:Observation` | M07, M29 | M07, M29 | — | Carry T3 · `T3:1542` | `ix-board` | `ix://agent-ix/ix-board/E051` | M07 |
| E052 `coordinator.progress_recorded` | Board case controller | `coordinator_pass` | P? | `pass:CoordinatorPass`, `actions:ActionRecordRef[]`, `decisions:DecisionRef[]`, `remaining_obligations:Obligation[]` | M07, M29 | M07, M29 | — | Carry T3 · `T3:1543` | `ix-board` | `ix://agent-ix/ix-board/E052` | M07 |
| E053 `coordinator.wait_registered` | Runtime resume authority through Board | `coordinator_pass` | P? | `pass:CoordinatorPass`, `wait:Wait`, `covered_obligations:Obligation[]` | M07, M24, M29 | M07, M29 | — | Carry T3 · `T3:1544` | `ix-board` | `ix://agent-ix/ix-board/E053` | M07 |
| E054 `coordinator.resumed` | Board after verified wake | `coordinator_pass` | P? | `pass:CoordinatorPass`, `wait_termination:EventRef`, `current_observation:Observation` | M07, M29 | M07, M29 | — | Carry T3 · `T3:1545` | `ix-board` | `ix://agent-ix/ix-board/E054` | M07 |
| E055 `coordinator.settled` | Board case controller | `coordinator_pass` | P? | `pass:CoordinatorPass`, `completion_proof:EvidenceRef[]`, `revision:Revision` | M07, M29, M30 | M07, M29 | — | Carry T3 · `T3:1546` | `ix-board` | `ix://agent-ix/ix-board/E055` | M07 |
| E056 `check.requested` | Coordinator, Stop hook or cadence | `source_run` | — | `run:SourceRun`, `program:Program`, `deadline:DeadlineRef` | M08, M56 | M08, M56 | — | Carry T3 · `T3:1547` | `ix-board` | `ix://agent-ix/ix-board/E056` | M08 |
| E057 `check.observation_started` | Board collector | `source_run` | P | `run:SourceRun`, `revision:ProgramRevision`, `source_budget:BudgetRef` | M08, M50, M56 | M08, M56 | — | Carry T3 · `T3:1548` | `ix-board` | `ix://agent-ix/ix-board/E057` | M08 |
| E058 `check.observation_sealed` | Board collector | `observation` | — | `observation:Observation`, `coverage:Coverage`, `lane_rows:LaneObservation[]`, `evidence_references:EvidenceRef[]` | M08, M56 | M08, M56 | — | Carry T3 · `T3:1549` | `ix-board` | `ix://agent-ix/ix-board/E058` | M08 |
| E059 `check.evaluated` | Board evaluator | `observation` | — | `verdict:enum(ACTION_REQUIRED,WAITING,CLEAR,NO_READY_WORK,UNKNOWN)`, `reasons:Reason[]`, `actions:ActionRecordRef[]`, `holds:HoldRef[]`, `layer:DecisionLayer` | M07, M08, M14, M56, M65 | M08, M56 | — | Carry T3 · `T3:1550` | `ix-board` | `ix://agent-ix/ix-board/E059` | M08 |

### T3 lane control, assignment and intervention

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E060 `lane.paused` | Authorized operator | `lane_address` | — | `lane:LaneAddress`, `control_revision:Revision`, `pause:enum(timed,manual_only)`, `duration:Duration?` | M09, M10, M11, M12, M13, M14 | M09, M13 | — | Timed and manual-only pause are distinct · `T3:1556`, M09-T02/T08 | `ix-board` | `ix://agent-ix/ix-board/E060` | M09 |
| E061 `lane.resumed` | Authorized operator or control expiry | `lane_address` | — | `lane:LaneAddress`, `revision:Revision`, `authoritative_time:Instant` | M09, M10, M11, M12, M13, M14 | M09, M13 | — | Carry T3 · `T3:1557` | `ix-board` | `ix://agent-ix/ix-board/E061` | M09 |
| E062 `lane.draining` | Capacity controller or operator | `lane_address` | — | `lane:LaneAddress`, `reason:Reason`, `deadline:DeadlineRef` | M09, M10, M11, M12, M13 | M09, M13 | — | Carry T3 · `T3:1558` | `ix-board` | `ix://agent-ix/ix-board/E062` | M09 |
| E063 `lane.drain_completed` | Capacity controller | `lane_address` | — | `lane:LaneAddress`, `remaining_custody_evidence:EvidenceRef[]` | M09, M10, M11, M12, M13 | M09, M13 | — | Carry T3 · `T3:1559` | `ix-board` | `ix://agent-ix/ix-board/E063` | M09 |
| E064 `lane.retired` | Authorized operator | `lane_address` | — | `lane:LaneAddress`, `final_disposition:Disposition` | M09, M12, M13, M16 | M09, M13 | — | Carry T3 · `T3:1560` | `ix-board` | `ix://agent-ix/ix-board/E064` | M09 |
| E065 `lane.session_started` | Native session owner | `native_session` | C? A? S V? | `lane:LaneAddress`, `session:NativeSession`, `generation:SessionGeneration` | M10, M16, M26 | M16, M26 | — | Carry T3 · `T3:1561` | `ix-runtime` | `ix://agent-ix/ix-runtime/E065` | M26/M29 native adapters |
| E066 `lane.session_ended` | Native session owner | `native_session` | C? A? S V? | `lane:LaneAddress`, `generation:SessionGeneration`, `exit_evidence:EvidenceRef[]` | M10, M16, M26, M28 | M16, M18, M24, M26, M68 | M18, M24, M68 | Carry T3 · `T3:1562` | `ix-runtime` | `ix://agent-ix/ix-runtime/E066` | M26/M29 native adapters |
| E067 `lane.turn_opened` | Native harness | `native_session` | C? A? S V? | `session:NativeSession`, `turn:NativeTurnRef`, `opened_at:Instant` | M10, M11, M26, M29 | M26, M29 | — | Carry T3 · `T3:1563` | `ix-runtime` | `ix://agent-ix/ix-runtime/E067` | M26/M29 native adapters |
| E068 `lane.turn_ended` | Native harness | `native_session` | C? A? S V? | `session:NativeSession`, `turn:NativeTurnRef`, `outcome:Outcome` | M10, M11, M26, M29 | M26, M29 | — | Carry T3 · `T3:1564` | `ix-runtime` | `ix://agent-ix/ix-runtime/E068` | M26/M29 native adapters |
| E069 `lane.dialog_changed` | Native harness | `native_session` | C? A? S V? | `session:NativeSession`, `dialog_kind:DialogKind`, `state:enum(open,cleared)` | M10, M11, M14, M26 | M26 | — | Carry T3 · `T3:1565` | `ix-runtime` | `ix://agent-ix/ix-runtime/E069` | M26/M29 native adapters |
| E070 `lane.activity_boundary` | Local session observer | `native_session` | C? A? S V? | `turn:NativeTurnRef`, `quiescence_watermark:Watermark`, `coverage:Coverage`, `threshold:Duration` | M08, M10, M11, M14 | M26 | M26 | Carry T3 · `T3:1566` | `ix-runtime` | `ix://agent-ix/ix-runtime/E070` | M26/M29 native adapters |
| E071 `assignment.proposed` | Coordinator | `assignment_proposal` | — | `work:Ticket[]`, `lane:LaneAddress`, `plan_revision:PlanRevision` | M12, M17 | M12 | — | Carry T3 · `T3:1567` | `ix-board` | `ix://agent-ix/ix-board/E071` | M12 |
| E072 `assignment.reserved` | Board | `assignment_proposal` | P | `reservation:AssignmentReservation`, `grant:Approval`, `scope_revision:ProgramRevision` | M11, M12, M17 | M12 | — | Carry T3 · `T3:1568` | `ix-board` | `ix://agent-ix/ix-board/E072` | M12 |
| E073 `assignment.committed` | Board | `assignment` | P? C? A | `ordered_tickets:Ticket[]`, `epochs:AssignmentEpoch[]`, `authority:AuthorityRef`, `recipient:LaneAddress` | M06, M11, M12, M17, M20, M21 | M12, M21 | — | Carry T3 · `T3:1569` | `ix-board` | `ix://agent-ix/ix-board/E073` | M12 |
| E074 `assignment.appended` | Board | `assignment` | P? C? A? | `assignment:Assignment`, `additional_tickets:Ticket[]`, `epochs:AssignmentEpoch[]` | M11, M12, M20, M21 | M12, M21 | — | Carry T3 · `T3:1570` | `ix-board` | `ix://agent-ix/ix-board/E074` | M12 |
| E075 `assignment.adopted` | Board after lead acceptance | `assignment` | P? C A? S | `assignment:Assignment`, `case:Case`, `recipient_generation:SessionGeneration`, `receipt:ProviderReceipt` | M06, M11, M12, M21, M29 | M12, M21, M29, M49 | M49 | Carry T3 · `T3:1571` | `ix-board` | `ix://agent-ix/ix-board/E075` | M12 |
| E076 `assignment.transfer_requested` | Coordinator | `assignment` | P? C? A? | `previous_owner:LaneAddress`, `successor:LaneAddress`, `preserved_work:EvidenceRef[]` | M06, M11, M12, M20, M21, M49 | M06, M12, M21, M29, M49 | M29 | Carry T3 · `T3:1572` | `ix-board` | `ix://agent-ix/ix-board/E076` | M12 |
| E077 `assignment.transferred` | Board after fencing | `assignment` | P? C? A | `old_epoch:AssignmentEpoch`, `new_epoch:AssignmentEpoch`, `custody_proof:EvidenceRef[]` | M06, M11, M12, M20, M21, M49 | M06, M12, M21, M29, M49 | M29 | Carry T3 · `T3:1573` | `ix-board` | `ix://agent-ix/ix-board/E077` | M12 |
| E078 `assignment.withdrawn` | Board | `assignment` | P? C? A? | `assignment:Assignment`, `cause:Reason`, `retained_obligations:Obligation[]` | M06, M11, M12, M20, M21, M49 | M05, M06, M12, M21, M24, M29, M49 | M05, M24, M29 | Carry T3 · `T3:1574` | `ix-board` | `ix://agent-ix/ix-board/E078` | M12 |
| E079 `capacity.discovery_started` | Capacity controller | `capacity_campaign` | — | `campaign:CapacityCampaign`, `hosts:HostRef[]`, `limits:PolicyRef` | M13, M64 | M13, M64 | — | Carry T3 · `T3:1575` | `ix-board` | `ix://agent-ix/ix-board/E079` | M13 |
| E080 `capacity.sampled` | Host metrics producer | `capacity_sample` | — | `host:HostRef`, `resources:ResourceMeasurement[]`, `sampled_at:Instant`, `coverage:Coverage` | M13, M64 | M13, M64 | — | Carry T3 · `T3:1576` | `ix-build` | `ix://agent-ix/ix-build/E080` | M38 host metrics and identity |
| E081 `capacity.changed` | Capacity controller | `lane_address` | — | `lane:LaneAddress`, `resource_type:ResourceKind`, `status:enum(unmeasured,available,full,overloaded,draining,unavailable)`, `source:EvidenceRef`, `policy:RuleRef`, `available_capacity:ResourceQuantity?` | M08, M11, M13 | M64 | M64 | Preserve declared state, source and policy separately from any measured quantity · `T3:1577`, M13-T01/T14 | `ix-board` | `ix://agent-ix/ix-board/E081` | M13 |
| E082 `capacity.overload_detected` | Capacity controller | `capacity_sample` | — | `host:HostRef`, `measured_limit:ResourceQuantity`, `affected_allocations:ResourceRef[]` | M13, M14, M64 | M13, M64 | — | Carry T3 · `T3:1578` | `ix-board` | `ix://agent-ix/ix-board/E082` | M13 |
| E083 `capacity.discovery_ended` | Capacity controller | `capacity_campaign` | — | `campaign:CapacityCampaign`, `disposition:enum(complete,incomplete)`, `ending_evidence:EvidenceRef`, `accepted_observations:Observation[]` | M13, M64 | M13, M64 | — | Retain the exact closing observation or deadline, including accepted observations from incomplete campaigns · `T3:1579`, M13-T23 | `ix-board` | `ix://agent-ix/ix-board/E083` | M13 |
| E084 `intervention.observed` | Board obligation evaluator | `obligation` | P? | `condition:Obligation`, `subject:SubjectRef`, `rule:RuleRef`, `evidence:EvidenceRef[]` | M14 | M14 | — | Carry T3 · `T3:1580` | `dev-team` | `ix://agent-ix/dev-team/E084` | M14 multi-repository reporting |
| E085 `intervention.due` | Board deadline evaluator | `obligation` | P? | `condition:Obligation`, `due_at:Instant`, `proposed_action:ActionKind` | M07, M14 | M14 | — | Carry T3 · `T3:1581` | `ix-board` | `ix://agent-ix/ix-board/E085` | M14 |
| E086 `intervention.claimed` | Board action controller | `action_claim` | P? | `condition:Obligation`, `transition:TransitionId`, `claim:ActionClaim` | M14 | M14 | — | Carry T3 · `T3:1582` | `ix-board` | `ix://agent-ix/ix-board/E086` | M14 |
| E087 `intervention.sent` | Action executor | `action_claim` | P? | `claim:ActionClaim`, `operation:Choice(delivery:DeliveryAttempt,operation:OperationRef)` | M07, M14 | M14 | — | Carry T3 · `T3:1583` | `ix-board` | `ix://agent-ix/ix-board/E087` | M14 |
| E088 `intervention.uptake_verified` | Independent evidence adapter | `action_claim` | P? | `claim:ActionClaim`, `proof:Choice(activity:EvidenceRef,case:ProviderReceipt)` | M07, M14 | M14 | — | Carry T3 · `T3:1584` | `ix-board` | `ix://agent-ix/ix-board/E088` | M14 |
| E089 `intervention.cooldown_elapsed` | Board clock | `obligation` | P? | `condition:Obligation`, `budget:BudgetRef`, `next_eligible_at:Instant`, `deadline:DeadlineRef` | M14 | M14 | — | Carry T3 · `T3:1585` | `ix-board` | `ix://agent-ix/ix-board/E089` | M14 |
| E090 `intervention.escalated` | Board action controller | `obligation` | P? | `condition:Obligation`, `exhausted_budget:BudgetRef`, `destination:LaneAddress` | M07, M14, M23 | M14 | — | Carry T3 · `T3:1586` | `ix-board` | `ix://agent-ix/ix-board/E090` | M14 |
| E091 `intervention.retry_authorized` | Authorized operator | `obligation` | P? | `condition:Obligation`, `retry_authority:AuthorityRef` | M14 | M14 | — | Carry T3 · `T3:1587` | `ix-board` | `ix://agent-ix/ix-board/E091` | M14 |
| E092 `intervention.ended` | Board case controller | `obligation` | P? | `condition:Obligation`, `disposition:enum(resolved,withdrawn,superseded)` | M07, M14 | M14 | — | Carry T3 · `T3:1588` | `ix-board` | `ix://agent-ix/ix-board/E092` | M14 |

### T3 messaging, native identity and wakeups

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E093 `message.requested` | Authorized sender | `message_request` | — | `message:MessageDraft`, `destination:LaneAddress`, `intent:MessageIntent`, `deduplication_key:IdempotencyKey` | M15, M17 | M15, M17 | — | Carry T3 · `T3:1594` | `dev-team` | `ix://agent-ix/dev-team/E093` | M17 multi-repository senders, including M01/M21 |
| E094 `message.queued` | Relay store | `message` | — | `original_id:Message`, `recipient:LaneAddress`, `enqueue_order:Ordinal` | M12, M14, M17, M18 | M12, M14, M17, M21, M22 | M21, M22 | Carry T3 · `T3:1595` | `ix-relay` | `ix://agent-ix/ix-relay/E094` | M17 |
| E095 `message.refused` | Relay | `message_request` | — | `original_request:MessageRequest`, `reason:Reason` | M12, M14, M17 | M12, M14, M21, M22 | M21, M22 | Carry T3 · `T3:1596` | `ix-relay` | `ix://agent-ix/ix-relay/E095` | M17 |
| E096 `message.claimed` | Relay consumer | `delivery_attempt` | S? V? | `original_id:Message`, `attempt:DeliveryAttempt`, `lease:DeliveryLease`, `route:RouteId` | M18, M19, M20 | M18 | — | Carry T3 · `T3:1597` | `ix-relay` | `ix://agent-ix/ix-relay/E096` | M18/M19/M20/M22 transport |
| E097 `message.held` | Route adapter | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `cause:Reason`, `deadline:DeadlineRef` | M18, M19, M20 | M18, M19 | — | Carry T3 · `T3:1598` | `ix-relay` | `ix://agent-ix/ix-relay/E097` | M18/M19/M20/M22 transport |
| E098 `message.delivered` | Route adapter | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `acceptance_evidence:EvidenceRef[]` | M12, M14, M18, M19, M20, M21 | M12, M14, M18, M19, M20, M21 | — | Carry T3 · `T3:1599` | `ix-relay` | `ix://agent-ix/ix-relay/E098` | M18/M19/M20/M22 transport |
| E099 `message.delivery_uncertain` | Route adapter | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `unknown_boundary:FailureBoundary` | M18, M19, M20, M22 | M18, M19, M20, M22 | — | Carry T3 · `T3:1600` | `ix-relay` | `ix://agent-ix/ix-relay/E099` | M18/M19/M20/M22 transport |
| E100 `message.requeued` | Relay store | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `reason:Reason`, `redelivery:Bool` | M18, M19, M20, M22 | M18 | — | Carry T3 · `T3:1601` | `ix-relay` | `ix://agent-ix/ix-relay/E100` | M18/M19/M20/M22 transport |
| E101 `message.consumed` | Native recipient or verified observer | `message` | A? S | `original_id:Message`, `attempt:DeliveryAttempt`, `session:NativeSession`, `turn:NativeTurnRef`, `proof:EvidenceRef[]` | M12, M14, M18, M19, M20, M21 | M12, M14, M18, M19, M20, M21, M22 | M22 | Carry T3 · `T3:1602` | `ix-relay` | `ix://agent-ix/ix-relay/E101` | M18/M19/M20/M22 transport |
| E102 `message.acknowledged` | Relay store | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `lease:DeliveryLease`, `settlement_proof:EvidenceRef[]` | M18, M19, M20, M22 | M18 | — | Carry T3 · `T3:1603` | `ix-relay` | `ix://agent-ix/ix-relay/E102` | M18/M19/M20/M22 transport |
| E103 `message.expired` | Relay lease clock | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `previous_owner:Principal`, `retries:Count`, `deadline:DeadlineRef` | M18, M19, M20, M22 | M18, M19 | — | Carry T3 · `T3:1604` | `ix-relay` | `ix://agent-ix/ix-relay/E103` | M18/M19/M20/M22 transport |
| E104 `message.dead_lettered` | Relay store | `message` | — | `original_id:Message`, `cause:Reason`, `retention:PolicyRef` | M18, M19, M20, M22 | M18, M21, M22, M24 | M21, M24 | Carry T3 · `T3:1605` | `ix-relay` | `ix://agent-ix/ix-relay/E104` | M18/M19/M20/M22 transport |
| E105 `handoff.acted` | Verified recipient | `handoff` | S | `handoff:Handoff`, `session:NativeSession`, `acceptance_evidence:EvidenceRef[]` | M12, M14, M20, M21 | M12, M14, M21, M29 | M29 | Carry T3 · `T3:1606` | `ix-relay` | `ix://agent-ix/ix-relay/E105` | M21 intake attests the verified recipient through Relay; Board adopts with E075 |
| E106 `message.superseded` | Relay after authority verification | `message` | — | `old_assignment:Assignment`, `new_assignment:Assignment` | M12, M18, M20, M21 | M12, M18, M20, M21 | — | Carry T3 · `T3:1607` | `ix-relay` | `ix://agent-ix/ix-relay/E106` | M18/M19/M20/M22 transport |
| E107 `message.forwarded` | Relay watcher | `message` | — | `original_id:Message`, `old_binding:RecipientBinding`, `verified_successor:RecipientBinding` | M12, M18, M20, M21, M22 | M12, M18, M21, M22 | — | Carry T3 · `T3:1608` | `ix-relay` | `ix://agent-ix/ix-relay/E107` | M22 |
| E108 `decision.filed` | Authorized lead | `escalation` | — | `escalation:Escalation`, `ticket:Ticket`, `context:EvidenceRef[]`, `options:DecisionOption[]`, `recommendation:DecisionOptionRef` | M06, M07, M14, M23 | M14, M23 | — | Carry T3 · `T3:1609` | `dev-team` | `ix://agent-ix/dev-team/E108` | M23 ingress, M14/M74 producers |
| E109 `decision.investigation_started` | Authorized operator | `escalation` | — | `escalation:Escalation`, `operator:Principal` | M14, M23 | M14, M23 | — | Carry T3 · `T3:1610` | `ix-relay` | `ix://agent-ix/ix-relay/E109` | M23 |
| E110 `decision.resolved` | Peter or configured operator | `escalation` | — | `escalation:Escalation`, `answer:DecisionAnswer`, `authority:AuthorityRef` | M06, M07, M14, M23, M29 | M14, M23, M29 | — | Carry T3 · `T3:1611` | `ix-relay` | `ix://agent-ix/ix-relay/E110` | M23 |
| E111 `decision.communicated` | Relay | `escalation` | — | `escalation:Escalation`, `destination:LaneAddress`, `receipt:ProviderReceipt` | M07, M14, M23 | M14, M23 | — | Carry T3 · `T3:1612` | `ix-relay` | `ix://agent-ix/ix-relay/E111` | M23 |
| E112 `registration.requested` | Genuine SessionStart or authorized launcher | `registration` | S? V? | `address:LaneAddress`, `session:NativeSession`, `home:HomeRef`, `topology:TopologyRef` | M15, M16, M25, M26 | M16, M25 | — | Carry T3 · `T3:1613` | `ix-relay` | `ix://agent-ix/ix-relay/E112` | M16 |
| E113 `registration.verified` | Local watcher | `registration` | S? V? | `address:LaneAddress`, `binding:RecipientBinding`, `proof:EvidenceRef[]` | M15, M16, M25, M26 | M15, M16, M22, M25 | M22 | Carry T3 · `T3:1614` | `ix-relay` | `ix://agent-ix/ix-relay/E113` | M16 |
| E114 `registration.renewed` | Local watcher | `registration` | S? V | `binding_generation:ProviderGeneration`, `lease:RegistrationLease` | M15, M16, M26 | M16, M26 | — | Carry T3 · `T3:1615` | `ix-relay` | `ix://agent-ix/ix-relay/E114` | M16 |
| E115 `registration.expired` | Relay clock | `registration` | S? V? | `binding:RecipientBinding`, `last_verified_at:Instant`, `deadline:DeadlineRef` | M15, M16, M18, M22 | M16, M22, M26 | M26 | Carry T3 · `T3:1616` | `ix-relay` | `ix://agent-ix/ix-relay/E115` | M16 |
| E116 `registration.replaced` | Local watcher | `registration` | S? V? | `previous_binding:RecipientBinding`, `current_binding:RecipientBinding` | M10, M15, M16, M18, M22, M26 | M07, M12, M15, M16, M18, M19, M20, M22, M24, M25, M26, M68 | M07, M12, M19, M20, M24, M25, M68 | Carry T3 · `T3:1617` | `ix-relay` | `ix://agent-ix/ix-relay/E116` | M16 |
| E117 `registration.relinked` | Local watcher | `registration` | S? V? | `previous_place:NativeLocation`, `current_place:NativeLocation`, `session_proof:EvidenceRef[]` | M16, M19, M20, M25, M26 | M15, M16, M19, M22, M24, M25, M26, M34 | M15, M22, M24, M34 | Carry T3 · `T3:1618` | `ix-relay` | `ix://agent-ix/ix-relay/E117` | M16 |
| E118 `registration.claimed` | Authorized operator | `registration` | S? V? | `claim:Choice(socket:ResourceRef,native:RegistrationClaim)`, `previous_owner:Principal?` | M16, M19, M20, M25 | M16, M19, M20, M25, M26, M34 | M26, M34 | Carry T3 · `T3:1619` | `ix-relay` | `ix://agent-ix/ix-relay/E118` | M16 |
| E119 `registration.retired` | Watcher or authorized spawner | `registration` | S? V? | `binding:RecipientBinding`, `retirement_proof:EvidenceRef[]` | M16, M18, M19, M20, M22, M26 | M15, M16, M18, M19, M20, M22, M24, M26, M34 | M15, M24, M34 | Carry T3 · `T3:1620` | `ix-relay` | `ix://agent-ix/ix-relay/E119` | M16 |
| E120 `registration.pruned` | Relay retention controller | `registration` | S? V? | `binding:RecipientBinding`, `final_custody_evidence:EvidenceRef[]` | M16, M18, M22 | M15, M16, M19, M22, M26, M34 | M15, M19, M26, M34 | Carry T3 · `T3:1621` | `ix-relay` | `ix://agent-ix/ix-relay/E120` | M16 |
| E121 `wait.requested` | Current role through Runtime | `wait_request` | C S? | `case:Case`, `cause:WaitCause`, `provider:ProviderBinding`, `due_event:TriggerRef` | M21, M24, M29, M30 | M21, M24 | — | Carry T3 · `T3:1622` | `ix-runtime` | `ix://agent-ix/ix-runtime/E121` | M24 registration SWM-1588 |
| E122 `wait.registered` | Runtime resume authority | `wait` | C? A? S V? | `wait:Wait`, `session_generation:SessionGeneration`, `coverage:Coverage`, `expires_at:Instant` | M07, M11, M24, M29, M30 | M24, M29 | — | Carry T3 · `T3:1623` | `ix-runtime` | `ix://agent-ix/ix-runtime/E122` | M24 registration SWM-1588 |
| E123 `wait.renewed` | Runtime resume authority | `wait` | C? A? S? V? | `wait:Wait`, `lease_extension:Duration` | M24, M29, M30 | M24, M29 | — | Carry T3 · `T3:1624` | `ix-runtime` | `ix://agent-ix/ix-runtime/E123` | M24 registration SWM-1588 |
| E124 `wait.due` | Runtime M24 wait registration authority | `wait` | C? A? S? V? | `wait:Wait`, `triggering_event:EventRef` | M11, M24, M29 | M24, M29 | — | Preserve the shared declaration. Runtime commits Due and publishes one E124 for the exact wait and declared trigger, including a terminal E165 arriving before Armed. A provider or timer supplies the original cause only · `T3:1625`, M24-T09/T10 | `dev-team` | `ix://agent-ix/dev-team/E124` | M24 Runtime wait registration |
| E125 `wake.claimed` | Relay wake consumer | `wake_claim` | C A S V? | `wait:Wait`, `claim:WakeClaim`, `delivery_key:IdempotencyKey`, `target_generation:SessionGeneration`, `registration_revision:Revision` | M24, M26, M29, M30 | M24, M26, M29, M49 | M49 | Carry T3 and pin the original key and registration revision when the claim commits · `T3:1626` | `ix-relay` | `ix://agent-ix/ix-relay/E125` | M24 transport SWM-1587 |
| E126 `wake.resumed` | Runtime | `wait` | C A? S V? | `wait:Wait`, `session:NativeSession`, `case:Case`, `resume_observation:EvidenceRef`, `custody:WakeCustodyBinding?` | M07, M11, M24, M26, M29, M30 | M24, M26, M29, M49 | M49 | Carry T3 and join Relay transport to exact resumed custody when applicable · `T3:1627` | `ix-runtime` | `ix://agent-ix/ix-runtime/E126` | M24 registration SWM-1588 |
| E127 `wait.ended` | Runtime | `wait_or_request` | C? A? S? | `wait:Wait?`, `request:EventRef`, `disposition:enum(withdrawn,lost,expired,failed,resumed)` | M07, M11, M12, M21, M24, M26, M29, M30, M49 | M07, M21, M24, M26, M29, M49 | — | Retain; reconcile rebound as E377 and resumed as a terminal disposition · `T3:1628` | `ix-runtime` | `ix://agent-ix/ix-runtime/E127` | M24 registration SWM-1588 |
| E128 `tool.started` | Native harness | `native_session` | C? A? S V? | `session:NativeSession`, `turn:NativeTurnRef`, `tool_call:ToolCallRef` | M10, M11, M26, M28 | M26, M28, M29 | M29 | Carry T3 · `T3:1629` | `ix-runtime` | `ix://agent-ix/ix-runtime/E128` | M26/M29 native adapters |
| E129 `tool.finished` | Native harness | `native_session` | C? A? S V? | `tool_call:ToolCallRef`, `outcome:Outcome` | M10, M11, M26, M28 | M26, M28, M29 | M29 | Carry T3 · `T3:1630` | `ix-runtime` | `ix://agent-ix/ix-runtime/E129` | M26/M29 native adapters |
| E130 `activity.inventory_published` | Local session observer | `observation` | — | `parent:NativeSession`, `tools:ToolCallRef[]`, `children:ChildReservation[]`, `builds:BuildRequest[]`, `quiescence:Watermark`, `coverage:Coverage` | M08, M10, M11, M13, M26, M28, M49 | M13, M26, M28, M29, M30, M49 | M29, M30 | Carry T3 · `T3:1631` | `ix-runtime` | `ix://agent-ix/ix-runtime/E130` | M26/M29 native adapters |
| E131 `directory.published` | Watcher | `directory_publication` | V | `host:HostRef`, `topology_generation:ProviderGeneration`, `lease:DirectoryLease`, `entries:RecipientBinding[]` | M15, M16 | M15, M16 | — | Carry T3 · `T3:1632` | `ix-relay` | `ix://agent-ix/ix-relay/E131` | M15 |
| E132 `directory.refresh_requested` | Relay resolver | `directory_publication` | — | `host:HostRef`, `lookup:DirectoryLookupRef`, `expected_revision:Revision?` | M15, M16 | M15 | — | Carry T3 · `T3:1633` | `ix-relay` | `ix://agent-ix/ix-relay/E132` | M15 |
| E133 `directory.refresh_failed` | Watcher | `directory_publication` | — | `host:HostRef`, `failure:Reason`, `last_publication:DirectoryPublication?` | M15, M16 | M15, M16 | — | Carry T3 · `T3:1634` | `ix-relay` | `ix://agent-ix/ix-relay/E133` | M15 |
| E134 `directory.resolved` | Relay resolver | `directory_lookup` | — | `address:LaneAddress`, `cardinality:Count`, `binding:RecipientBinding?`, `coverage:Coverage` | M15, M16, M17 | M17 | — | Carry T3 · `T3:1635` | `ix-relay` | `ix://agent-ix/ix-relay/E134` | M15 |
| E135 `route.selected` | Relay route selector | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `route:RouteId`, `verified_destination:RecipientBinding` | M18, M19, M20 | M18, M19 | — | Carry T3 · `T3:1636` | `ix-relay` | `ix://agent-ix/ix-relay/E135` | M19 |
| E136 `route.approval_changed` | Receiver or native harness | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `approval:enum(held,approved,denied)` | M18, M19, M20 | M18, M19 | — | Carry T3 · `T3:1637` | `ix-relay` | `ix://agent-ix/ix-relay/E136` | M19 |
| E137 `route.proof_observed` | Native adapter | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `proof:Choice(queue:EvidenceRef,turn:EvidenceRef,transcript:EvidenceRef,final_no_effect:WakeProviderProofBinding,same_key_replay:WakeProviderProofBinding)` | M18, M19, M20, M24 | M18, M19, M20, M22 | M22 and M24 T16/T17 | Wake proof joins the original submitted operation, E376 and its unchanged key · `T3:1638` | `ix-relay` | `ix://agent-ix/ix-relay/E137` | M19, M24 |
| E138 `route.deadline_elapsed` | Relay clock | `delivery_attempt_or_wake_claim` | C? A? S? V? | `scope:Choice(delivery:DeliveryAttempt,wake_claim:WakeClaimDeadlineBinding,wake:WakeDeadlineBinding)`, `outstanding_proof:ProofKind[]`, `deadline:DeadlineRef` | M18, M19, M20, M22, M24 | M18, M19, M20, M22 | M24 T14/T16/T17 | P1 binds E125 before delivery; P19 binds E376 after acceptance · `T3:1639` | `ix-relay` | `ix://agent-ix/ix-relay/E138` | M19, M24 |
| E139 `message.replay_authorized` | Authorized operator | `message` | — | `retained_message:Message`, `reason:Reason`, `replay_identity:MessageRequest` | M17, M22 | M18, M22 | M18 | Carry T3 · `T3:1640` | `ix-relay` | `ix://agent-ix/ix-relay/E139` | M22 |
| E140 `message.removed` | Relay store | `message` | — | `original_id:Message`, `disposition:enum(plain_read,retention)` | M18, M22 | M18 | — | Carry T3 · `T3:1641` | `ix-relay` | `ix://agent-ix/ix-relay/E140` | M22 |

### T3 managed execution and role turns

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E141 `seat.requested` | Role launcher or dispatcher | `seat_request` | C | `principal:Principal`, `role:Role`, `case:Case`, `resource:ResourceRef` | M13, M25, M26, M27, M33, M34 | M13, M25, M26, M27, M33, M34 | — | Carry T3 · `T3:1647` | `dev-team` | `ix://agent-ix/dev-team/E141` | M25/M26 launcher and Runtime request entry |
| E142 `seat.reserved` | Runtime authority | `seat` | S? V | `seat:Seat`, `generation:ProviderGeneration`, `assignment:Assignment` | M25, M26, M27, M33, M34 | M25, M26, M27, M33, M34 | — | Carry T3 · `T3:1648` | `ix-runtime` | `ix://agent-ix/ix-runtime/E142` | M26 |
| E143 `session.prepared` | Runtime or launcher | `native_session` | C? A? S V? | `session:NativeSession`, `home:HomeRef`, `pane:NativeLocation`, `provider_evidence:EvidenceRef[]` | M25, M26, M27, M33, M34 | M25, M26, M27, M33, M34 | — | Carry T3 · `T3:1649` | `ix-runtime` | `ix://agent-ix/ix-runtime/E143` | M26 |
| E144 `session.bound` | Runtime | `native_session` | C? A? S V? | `native_identity:NativeSession`, `generation:SessionGeneration`, `assignment:Assignment` | M16, M25, M26, M27, M33, M34 | M25, M26, M27, M33, M34 | — | Carry T3 · `T3:1650` | `ix-runtime` | `ix://agent-ix/ix-runtime/E144` | M26 |
| E145 `session.activated` | Runtime | `native_session` | C? A? S V? | `session:NativeSession`, `live_proof:EvidenceRef[]`, `grant:ExecutionGrant` | M26, M27, M29, M33, M34 | M25, M26, M27, M29, M33, M34 | M25 | Carry T3 · `T3:1651` | `ix-runtime` | `ix://agent-ix/ix-runtime/E145` | M26 |
| E146 `session.held` | Runtime | `native_session` | C? A? S V? | `session:NativeSession`, `condition:Reason`, `current_custody:CustodyRef[]` | M26, M27, M33, M34 | M26, M27, M29, M33, M34 | M29 | Carry T3 · `T3:1652` | `ix-runtime` | `ix://agent-ix/ix-runtime/E146` | M26 |
| E147 `session.steer_requested` | Authorized dispatcher | `native_session` | C? A? S V? | `session:NativeSession`, `operation:OperationRef`, `target_turn:NativeTurnRef` | M26, M28, M33, M34 | M26, M28, M29, M33, M34 | M29 | Carry T3 · `T3:1653` | `ix-runtime` | `ix://agent-ix/ix-runtime/E147` | M26 |
| E148 `session.steer_observed` | Native provider | `native_session` | C? A? S V? | `operation:OperationRef`, `observed_outcome:Outcome` | M26, M28, M33, M34 | M26, M28, M29, M33, M34 | M29 | Carry T3 · `T3:1654` | `ix-runtime` | `ix://agent-ix/ix-runtime/E148` | M26 |
| E149 `session.fenced` | Runtime authority | `native_session` | C? A? S V? | `session:NativeSession`, `generation:SessionGeneration`, `fence_evidence:EvidenceRef[]` | M26, M27, M28, M29, M30, M31, M32, M33, M34, M49 | M26, M27, M28, M29, M30, M32, M33, M34, M47, M48, M49 | M47, M48 | Carry T3 · `T3:1655` | `ix-runtime` | `ix://agent-ix/ix-runtime/E149` | M26 |
| E150 `session.closed` | Runtime | `native_session` | C? A? S V? | `session:NativeSession`, `exit_receipt:ProviderReceipt`, `cleanup_receipts:ProviderReceipt[]` | M26, M27, M28, M29, M33, M34, M49 | M26, M27, M28, M29, M33, M34, M49 | — | Carry T3 · `T3:1656` | `ix-runtime` | `ix://agent-ix/ix-runtime/E150` | M26 |
| E151 `grant.identity_verified` | Runtime identity provider | `principal` | — | `principal:Principal`, `tenant:TenantRef`, `role:Role`, `policy:PolicyRef` | M27, M34 | M27, M34 | — | Carry T3 · `T3:1657` | `ix-runtime` | `ix://agent-ix/ix-runtime/E151` | M27 |
| E152 `execution.granted` | Runtime authority | `execution_grant` | V | `grant:ExecutionGrant`, `operation:OperationRef`, `expires_at:Instant`, `generation:ProviderGeneration` | M27, M33, M34, M40 | M26, M27, M33, M34, M40 | M26 | Carry T3 · `T3:1658` | `ix-runtime` | `ix://agent-ix/ix-runtime/E152` | M27 |
| E153 `execution.revoked` | Runtime authority | `execution_grant` | — | `grant:ExecutionGrant`, `reason:Reason`, `fence:FenceRef` | M27, M33, M34, M40 | M26, M27, M33, M34, M36, M37, M39, M40, M41 | M26, M36, M37, M39, M41 | Carry T3 · `T3:1659` | `ix-runtime` | `ix://agent-ix/ix-runtime/E153` | M27 |
| E154 `child.reserved` | Runtime child controller | `child_reservation` | C A? S? | `parent:NativeSession`, `child_role:Role`, `case:Case`, `grant:ExecutionGrant` | M28, M29, M35, M45 | M28, M29 | — | Carry T3 · `T3:1660` | `ix-runtime` | `ix://agent-ix/ix-runtime/E154` | M28 |
| E155 `child.started` | Native dispatcher | `child_reservation` | C? A? S | `reservation:ChildReservation`, `native_child:NativeSession`, `generation:SessionGeneration` | M10, M28, M29, M35, M45 | M28, M29, M35, M45 | — | Carry T3 · `T3:1661` | `ix-runtime` | `ix://agent-ix/ix-runtime/E155` | M28 |
| E156 `child.outcome_observed` | Native observer | `child_reservation` | C? A? S? | `child:ChildReservation`, `observation:Choice(completed:EvidenceRef,interrupted:EvidenceRef,unresolved:Reason)` | M10, M28, M29, M35, M45 | M28, M29, M35, M45 | — | Carry T3 · `T3:1662` | `ix-runtime` | `ix://agent-ix/ix-runtime/E156` | M28 |
| E157 `child.closed` | Runtime child controller | `child_reservation` | C? A? S? | `child:ChildReservation`, `disposition:Disposition`, `outstanding_effects:EffectIntent[]` | M11, M28, M29, M45, M49 | M26, M28, M29, M35, M45, M49 | M26, M35 | Carry T3 · `T3:1663` | `ix-runtime` | `ix://agent-ix/ix-runtime/E157` | M28 |
| E158 `turn.case_read` | Board | `case` | P? C A? | `case_revision:CaseRevision`, `role:Role`, `state:StateId`, `obligations:Obligation[]` | M29, M30, M31 | M29, M30, M31 | — | Carry T3 · `T3:1664` | `ix-board` | `ix://agent-ix/ix-board/E158` | M29 Board decision adapter |
| E159 `turn.move_selected` | Board | `case` | P? C A? | `selection_result:SelectionResult`, `transition:TransitionId?`, `guard_evidence:EvidenceRef[]` | M29, M30, M31, M32 | M29, M30, M31, M32 | — | Carry T3 · `T3:1665` | `ix-board` | `ix://agent-ix/ix-board/E159` | M29 Board decision adapter |
| E160 `turn.move_attempted` | Assigned role | `case` | P? C A? I? | `move:TransitionId`, `case_revision:CaseRevision`, `intent:EffectIntent?` | M29, M30, M31, M32 | M29, M31, M32 | — | Carry T3 · `T3:1666` | `dev-team` | `ix://agent-ix/dev-team/E160` | M29 role adapter |
| E161 `turn.move_recorded` | Board | `case` | P? C A? I? | `transition:TransitionId`, `post_state:StateId`, `receipts:ProviderReceipt[]` | M06, M07, M29, M30, M31, M32 | M29, M31, M32 | — | Carry T3 · `T3:1667` | `ix-board` | `ix://agent-ix/ix-board/E161` | M29 Board decision adapter |
| E162 `turn.interrupted` | Native harness or Runtime | `case` | P? C A? S | `case:Case`, `generation:SessionGeneration`, `failure:Reason`, `custody:CustodyRef[]` | M29, M30, M31, M32 | M29, M30, M31, M32, M47, M48 | M47, M48 | Carry T3 · `T3:1668` | `ix-runtime` | `ix://agent-ix/ix-runtime/E162` | M26/M29 native adapters |

### T3 build requests and execution

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E163 `build.queued` | ix-build requester/queue | `build_request` | P? C? A? V? | `request:BuildRequest`, `requester:Principal`, `source:SourceRevision`, `command:CommandRef`, `case_binding:CaseBinding?` | M06, M10, M24, M35, M36, M37, M38, M39, M43, M44, M61 | M24, M35, M36, M37, M39, M43, M44, M61, M62 | M62 | Carry T3 · `T3:1674` | `ix-build` | `ix://agent-ix/ix-build/E163` | M36 |
| E164 `build.admitted` | ix-build local scheduler | `build_request` | P? C? A? V? | `request:BuildRequest`, `placement:Placement`, `admission_lease:AdmissionLease` | M06, M10, M11, M24, M35, M36, M37, M38, M39, M43, M44, M61 | M06, M24, M35, M36, M37, M38, M39, M40, M41, M61 | M40, M41 | Retain local scheduler admission; M36 records the provider's original event · `T3:1675` | `ix-build` | `ix://agent-ix/ix-build/E164` | M39 |
| E165 `build.ended` | ix-build result authority | `build_request` | P? C? A? V? I? | `request:BuildRequest`, `outcome:BuildOutcome`, `ran:Truth`, `placement:Placement?`, `execution_attempt:ExecutionAttempt?`, `exit:ProcessExit?`, `reason:Reason?`, `receipts:ProviderReceipt[]` | M06, M10, M11, M24, M35, M36, M37, M38, M39, M40, M41, M42, M43, M44, M47, M61 | M24, M35, M37, M38, M40, M41, M42, M43, M44, M47, M61, M62 | M62 | Carry T3 · `T3:1676` | `ix-build` | `ix://agent-ix/ix-build/E165` | M36 |
| E166 `build.quoted` | Host agent | `build_request` | P? C? A? V? | `job:BuildRequest`, `host:HostRef`, `available_capacity:ResourceQuantity[]`, `quote_expires_at:Instant` | M36, M37, M38, M39, M40 | M33, M36, M37, M38 | M33 | Carry T3 · `T3:1677` | `ix-build` | `ix://agent-ix/ix-build/E166` | M37 |
| E167 `build.placement_claimed` | Central queue | `placement` | P? C? A? V | `job:BuildRequest`, `host:HostRef`, `placement_generation:PlacementGeneration` | M36, M37, M38, M39, M40 | M33, M36, M37, M38, M39, M40 | M33 | Carry T3 · `T3:1678` | `ix-build` | `ix://agent-ix/ix-build/E167` | M37 |
| E168 `build.preparation_observed` | Executor | `placement` | P? C? A? V | `placement:Placement`, `source:SourceRevision`, `preparation_evidence:EvidenceRef[]`, `gate_evidence:EvidenceRef[]` | M33, M36, M37, M38, M39, M40 | M33, M37, M40 | — | Carry T3 · `T3:1679` | `ix-build` | `ix://agent-ix/ix-build/E168` | M40/M41 |
| E169 `build.started` | Build supervisor | `execution_attempt` | P? C? A? V | `request:BuildRequest`, `execution_attempt:ExecutionAttempt`, `command_group:ProcessGroupRef` | M10, M33, M36, M37, M38, M39, M40, M41, M61 | M33, M36, M37, M38, M39, M40, M41, M59, M61 | M59 | Carry T3 · `T3:1680` | `ix-build` | `ix://agent-ix/ix-build/E169` | M40/M41 |
| E170 `build.heartbeat` | Host agent | `placement` | P? C? A? V | `placement:Placement`, `generation:PlacementGeneration`, `custody:CustodyRef`, `progress:ProgressObservation` | M36, M37, M38, M39, M40, M41 | M33, M37, M38, M41, M61 | M33, M61 | Carry T3 · `T3:1681` | `ix-build` | `ix://agent-ix/ix-build/E170` | M38 host metrics and identity |
| E171 `build.return_requested` | Central queue | `placement` | P? C? A? V | `placement:Placement`, `return_fence:FenceRef`, `reason:Reason` | M36, M37, M38, M39, M40 | M33, M37, M38, M39, M40, M41, M61 | M33, M41, M61 | Carry T3 · `T3:1682` | `ix-build` | `ix://agent-ix/ix-build/E171` | M37 |
| E172 `build.no_start_verified` | Host agent or managed executor | `placement` | P? C? A? V I? | `placement:Placement`, `fence:FenceRef`, `no_execution_proof:EvidenceRef[]` | M33, M36, M37, M38, M39, M40, M41 | M33, M36, M37, M38, M39, M40, M42, M61 | M42, M61 | Carry T3 · `T3:1683` | `dev-team` | `ix://agent-ix/dev-team/E172` | M33/M39–M41 verified no-start producers |
| E173 `build.placement_returned` | Central queue | `placement` | P? C? A? V | `placement:Placement`, `return_receipt:ProviderReceipt`, `next_disposition:Disposition` | M36, M37, M38, M39, M40, M41 | M36, M37, M38, M61 | M61 | Carry T3 · `T3:1684` | `ix-build` | `ix://agent-ix/ix-build/E173` | M37 |
| E174 `build.lease_suspect` | Queue or host lease clock | `placement` | P? C? A? V | `placement:Placement`, `heartbeat_age:Duration`, `custody_uncertainty:Reason`, `deadline:DeadlineRef` | M36, M37, M38, M39, M40, M41 | M36, M37, M38, M42, M61 | M42, M61 | Carry T3 · `T3:1685` | `ix-build` | `ix://agent-ix/ix-build/E174` | M37 |
| E175 `build.fenced` | Execution authority | `placement` | P? C? A? V I? | `placement:Placement`, `execution_generation:ProviderGeneration`, `proof:EvidenceRef[]` | M36, M37, M38, M39, M40, M41 | M36, M37, M38, M39, M40, M41, M42, M61 | M42, M61 | Carry T3 · `T3:1686` | `ix-build` | `ix://agent-ix/ix-build/E175` | M40/M41 |
| E176 `build.cancel_requested` | Authorized requester | `build_request` | P? C? A? V? | `request:BuildRequest`, `reason:Reason`, `authority:AuthorityRef` | M36, M37, M38, M39, M40, M41, M61 | M36, M37, M39, M40, M41, M42, M61 | M42 | Carry T3 · `T3:1687` | `ix-build` | `ix://agent-ix/ix-build/E176` | M36 |
| E177 `build.execution_limit_reached` | Supervisor | `execution_attempt` | P? C? A? V | `attempt:ExecutionAttempt`, `limit:ResourceLimitKind`, `deadline:DeadlineRef` | M36, M37, M38, M39, M40, M41, M61 | M36, M39, M40, M41, M61 | — | Carry T3 · `T3:1688` | `ix-build` | `ix://agent-ix/ix-build/E177` | M41 |
| E178 `build.custody_reconciled` | Queue and verified host observer | `placement` | P? C? A? V | `placement:Placement`, `custody:Choice(recovered:CustodyRef,ended:EvidenceRef)` | M36, M37, M38, M39, M40, M41, M61 | M36, M37, M38, M39, M40, M41, M61 | — | Carry T3 · `T3:1689` | `ix-build` | `ix://agent-ix/ix-build/E178` | M37 |
| E179 `build.exit_observed` | Worker or supervisor | `execution_attempt` | P? C? A? V | `attempt:ExecutionAttempt`, `process_outcome:ProcessExit`, `remaining_processes:ProcessRef[]` | M36, M41, M42, M62 | M36, M37, M41, M61, M62 | M37, M61 | Carry T3 · `T3:1690` | `ix-build` | `ix://agent-ix/ix-build/E179` | M41 |
| E180 `build.exit_verified` | Supervisor | `execution_attempt` | P? C? A? V I? | `attempt:ExecutionAttempt`, `termination_proof:EvidenceRef[]` | M36, M41, M42, M62 | M36, M37, M39, M40, M41, M42, M59, M61, M62 | M37, M39, M40, M59, M61 | Carry T3 · `T3:1691` | `ix-build` | `ix://agent-ix/ix-build/E180` | M41 |
| E181 `artifact.requested` | Requester or result contract | `artifact` | — | `output_identity:ArtifactRef`, `request:BuildRequest`, `scope:ScopeRef` | M36, M42, M49, M59, M62 | M42, M49, M59, M62 | — | Carry T3 · `T3:1692` | `ix-build` | `ix://agent-ix/ix-build/E181` | M42 |
| E182 `artifact.published` | Artifact provider | `artifact` | — | `output:ArtifactRef`, `integrity:DigestRef`, `location:ArtifactLocation`, `outcome:Outcome` | M36, M42, M49, M59, M62 | M42, M49, M59, M62 | — | Carry T3 · `T3:1693` | `ix-build` | `ix://agent-ix/ix-build/E182` | M42 |
| E183 `artifact.released` | Artifact provider | `artifact` | I? | `output:ArtifactRef`, `disposition:Choice(retrieved:ProviderReceipt,released:ProviderReceipt)` | M36, M42, M49, M59, M62 | M42, M49, M59, M62 | — | Carry T3 · `T3:1694` | `ix-build` | `ix://agent-ix/ix-build/E183` | M42 |

### T3 repository, review and delivery

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E184 `worktree.bound` | Worktree controller | `worktree` | P? C | `case:Case`, `path_identity:PathRef`, `branch:GitRef`, `repository:RepositoryRef` | M06, M35, M45 | M35 | — | Carry T3 · `T3:1700` | `dev-team` | `ix://agent-ix/dev-team/E184` | M35 |
| E185 `repo.pull_opened` | GitHub adapter | `repository_candidate` | C? | `repository:RepositoryRef`, `pr:RepositoryCandidate`, `head:GitCommit`, `base:GitCommit`, `draft:Bool` | M06, M35, M43, M44, M45, M47 | M06, M31, M35 | M31 | Carry T3 · `T3:1701` | `ix-board` | `ix://agent-ix/ix-board/E185` | M43 repository observation adapter |
| E186 `repo.draft_changed` | GitHub adapter | `repository_candidate` | C? | `pr:RepositoryCandidate`, `head:GitCommit`, `prior_draft:Bool`, `current_draft:Bool` | M06, M35, M43, M44, M45, M47 | M06, M35 | — | Carry T3 · `T3:1702` | `ix-board` | `ix://agent-ix/ix-board/E186` | M43 repository observation adapter |
| E187 `repo.pushed` | GitHub adapter | `repository_ref` | — | `repository:RepositoryRef`, `ref:GitRef`, `prior_head:GitCommit?`, `current_head:GitCommit?` | M06, M35, M43, M44, M45, M46, M47 | M06, M31, M35, M43, M44, M45, M46, M47 | M31 | Carry T3 · `T3:1703` | `ix-board` | `ix://agent-ix/ix-board/E187` | M43 repository observation adapter |
| E188 `repo.status_changed` | GitHub adapter | `repository_candidate` | C? | `pr:RepositoryCandidate`, `change:Choice(checks:CheckRef[],conflict:Truth,open:Unit,closed:Unit)` | M06, M35, M43, M44, M45, M47 | M06, M35, M47 | — | Carry T3 · `T3:1704` | `ix-board` | `ix://agent-ix/ix-board/E188` | M43 repository observation adapter |
| E189 `review.requested` | Code lead through Board | `review` | P? C? A? | `subject:SubjectRef`, `head:GitCommit`, `method:ReviewMethod`, `reviewer_constraints:PolicyRef` | M06, M35, M43, M45, M70 | M43, M45, M70 | — | Carry T3 · `T3:1705` | `dev-team` | `ix://agent-ix/dev-team/E189` | M02/M06/M73 review request surfaces |
| E190 `review.assigned` | Runtime review dispatcher | `review` | P? C? A? S | `review:Review`, `independent_reviewer:Principal`, `generation:SessionGeneration` | M11, M28, M45 | M45 | — | Carry T3 · `T3:1706` | `ix-runtime` | `ix://agent-ix/ix-runtime/E190` | M28 dispatch, M45 consumes |
| E191 `review.recorded` | Board after Linear readback | `review` | P? C? A? | `review:Review`, `exact_head:GitCommit`, `method:ReviewMethod`, `author:Principal`, `record_id:ProviderReceipt` | M06, M11, M31, M43, M45, M46, M47 | M06, M31, M43, M45, M47, M70 | M70 | Carry T3 · `T3:1707` | `ix-board` | `ix://agent-ix/ix-board/E191` | M45 |
| E192 `finding.opened` | Reviewer | `finding` | — | `review:Review`, `finding:Finding`, `evidence:EvidenceRef[]`, `severity:FindingSeverity` | M06, M45, M46, M70 | M46, M70 | — | Carry T3 · `T3:1708` | `ix-board` | `ix://agent-ix/ix-board/E192` | M46 |
| E193 `finding.disposition_proposed` | Code lead or coder | `finding` | — | `finding:Finding`, `proposed_result:FindingDisposition`, `supporting_evidence:EvidenceRef[]` | M45, M46, M70 | M46, M70 | — | Carry T3 · `T3:1709` | `ix-board` | `ix://agent-ix/ix-board/E193` | M46 |
| E194 `finding.verification_requested` | Code lead | `finding` | — | `finding:Finding`, `correction_head:GitCommit`, `targeted_tests:TestRef[]` | M45, M46 | M46, M70 | M70 | Carry T3 · `T3:1710` | `ix-board` | `ix://agent-ix/ix-board/E194` | M46 |
| E195 `finding.disposed` | Authorized independent reviewer | `finding` | — | `finding:Finding`, `outcome:FindingDisposition`, `evidence:EvidenceRef[]`, `applicable_head:GitCommit` | M06, M11, M31, M43, M45, M46, M47, M70 | M06, M43, M45, M46, M47, M70 | — | Carry T3 · `T3:1711` | `ix-board` | `ix://agent-ix/ix-board/E195` | M46 |
| E196 `review.superseded` | Board after provider evidence | `review` | P? C? A? | `review:Review`, `disposition:Choice(replaced:GitCommit,withdrawn:Reason)` | M45, M46, M47, M70 | M45, M46, M47, M70 | — | Carry T3 · `T3:1712` | `ix-board` | `ix://agent-ix/ix-board/E196` | M45 |
| E197 `merge.check_requested` | Code lead | `repository_candidate` | C? | `candidate:RepositoryCandidate`, `target:GitRef`, `required_receipts:ProofKind[]` | M47 | M47 | — | Carry T3 · `T3:1713` | `ix-board` | `ix://agent-ix/ix-board/E197` | M47 |
| E198 `merge.authorization_recorded` | Board merge controller | `effect_intent` | C? A? I | `intent:EffectIntent`, `pinned_head:GitCommit`, `guard_evidence:EvidenceRef[]` | M31, M47 | M43, M47, M48 | M43, M48 | Carry T3 · `T3:1714` | `ix-board` | `ix://agent-ix/ix-board/E198` | M47 |
| E199 `merge.requested` | Code lead through provider | `effect_intent` | C? A? I | `intent:EffectIntent`, `repository:RepositoryRef`, `target:GitRef`, `head:GitCommit` | M31, M44, M47 | M31, M44, M47 | — | Carry T3 · `T3:1715` | `ix-board` | `ix://agent-ix/ix-board/E199` | M47 |
| E200 `merge.refused` | GitHub adapter | `effect_intent` | C? A? I | `intent:EffectIntent`, `cause:Reason`, `current_head:GitCommit?` | M31, M44, M47 | M31, M43, M44, M47 | M43 | Carry T3 · `T3:1716` | `ix-board` | `ix://agent-ix/ix-board/E200` | M47 |
| E201 `repo.pull_merged` | GitHub adapter | `repository_candidate` | C? I? | `pr:RepositoryCandidate`, `head:GitCommit`, `target:GitRef`, `merge_commit:GitCommit` | M06, M11, M31, M35, M43, M44, M47, M48, M74 | M06, M31, M35, M43, M44, M47, M48, M74 | — | Carry T3 · `T3:1717` | `ix-board` | `ix://agent-ix/ix-board/E201` | M47 |
| E202 `delivery.verified` | Board closure controller | `ticket` | C? | `ticket:Ticket`, `expected_artifacts:ArtifactRef[]`, `target_evidence:EvidenceRef[]` | M31, M47, M48 | M31, M48 | — | Carry T3 · `T3:1718` | `ix-board` | `ix://agent-ix/ix-board/E202` | M48 |
| E203 `tracker.close_authorized` | Board closure controller | `ticket` | C | `ticket:Ticket`, `case:Case`, `delivery:DecisionRef`, `authority:AuthorityRef` | M31, M48 | M48 | — | Carry T3 · `T3:1719` | `ix-board` | `ix://agent-ix/ix-board/E203` | M48 |
| E204 `tracker.close_requested` | Code lead through provider | `effect_intent` | C? A? I | `ticket:Ticket`, `intent:EffectIntent`, `evidence:EvidenceRef[]` | M31, M48 | M31, M48 | — | Carry T3 · `T3:1720` | `ix-board` | `ix://agent-ix/ix-board/E204` | M48 |
| E205 `tracker.ticket_closed` | Linear adapter | `ticket` | C? I? | `ticket:Ticket`, `revision:TrackerRevision`, `status:TrackerState`, `receipt:ProviderReceipt` | M06, M11, M31, M35, M48, M49, M69, M74 | M04, M06, M31, M48, M49, M69, M74 | M04 | Retain Linear observation; M48 projects the provider's original response · `T3:1721` | `ix-board` | `ix://agent-ix/ix-board/E205` | M48 |
| E206 `cleanup.requested` | Declared case role with cleanup-request authority, or Board release authority for a protected M06/M49 release | `worktree` | P? C | `case:Case`, `worktree:Worktree`, `resources:ResourceRef[]`, `exclusions:ResourceRef[]` | M35, M48, M49, M59 | M13, M35, M59 | M13 | Bind the exact case revision, worktree, issuer scope and original authorization. Board issuance cites the protected release decision. Preserve ordered resources and exclusions · `T3:1722`, M06-T49, M49-T08/T10 | `dev-team` | `ix://agent-ix/dev-team/E206` | Declared case close-out or Board M06/M49 release |
| E207 `cleanup.confirmed` | Resource owners | `worktree` | P? C? | `worktree:Worktree`, `resource_dispositions:ResourceDisposition[]` | M12, M35, M49, M59 | M13, M31, M35, M49, M59 | M13, M31 | Preserve ordered, attributable resource-owner readbacks. A request or incomplete confirmation cannot settle another owner's custody · `T3:1723` | `dev-team` | `ix://agent-ix/dev-team/E207` | M35 worktree or M59 resource disposition |
| E208 `lane.capacity_released` | Board release controller | `lane_address` | A | `lane:LaneAddress`, `assignment_epoch:AssignmentEpoch`, `released_capacity:ResourceQuantity[]`, `remaining_capacity:ResourceQuantity[]` | M07, M08, M09, M10, M11, M12, M13, M24, M49 | M12, M13, M24, M49 | — | Carry T3 · `T3:1724` | `ix-board` | `ix://agent-ix/ix-board/E208` | M49 |
| E209 `stop.requested` | Native Stop hook | `native_session` | C? A? S V? | `session:NativeSession`, `role:Role`, `held_cases:Case[]` | M29, M30, M32 | M29, M30, M32 | — | Carry T3 · `T3:1725` | `ix-runtime` | `ix://agent-ix/ix-runtime/E209` | M30 |
| E210 `stop.decided` | Runtime after Board decision | `native_session` | C? A? S V? | `request:EventRef`, `disposition:StopDisposition`, `evidence:EvidenceRef[]`, `case_bindings:StopCaseBinding[]`, `blocking_facts:GuardFinding[]`, `next_move:TransitionId?` | M14, M29, M30, M32 | M29, M32 | — | Carry T3 · `T3:1726` | `ix-runtime` | `ix://agent-ix/ix-runtime/E210` | M30 |
| E211 `divergence.recorded` | Board or Runtime | `divergence` | — | `types:DivergenceKind[]`, `affected_identities:SubjectRef[]`, `evidence:EvidenceRef[]`, `containment:ContainmentRef[]` | M14, M30, M32 | M31, M32 | M31 | Carry T3 · `T3:1727` | `dev-team` | `ix://agent-ix/dev-team/E211` | M32 shared Board/Runtime divergence |

### T3 queue control and grouped delivery

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E212 `queue.held` | Authorized host or queue owner | `queue` | — | `queue:QueueRef`, `cause:Reason`, `deadline:DeadlineRef` | M38, M39, M58, M60 | M37, M38, M58, M60 | M37 | Carry T3 · `T3:1733` | `ix-build` | `ix://agent-ix/ix-build/E212` | M58 build services / M60 queue control |
| E213 `queue.hold_overdue` | Queue clock | `queue` | — | `queue:QueueRef`, `deadline:DeadlineRef`, `outstanding_custody:CustodyRef[]` | M38, M39, M58, M60 | M37, M38, M39, M58, M60 | M37 | Carry T3 · `T3:1734` | `ix-build` | `ix://agent-ix/ix-build/E213` | M58 build services / M60 queue control |
| E214 `queue.resumed` | Authorized host or queue owner | `queue` | — | `queue:QueueRef`, `control_revision:Revision` | M38, M39, M58, M60 | M37, M38, M39, M58, M60 | M37 | Carry T3 · `T3:1735` | `ix-build` | `ix://agent-ix/ix-build/E214` | M58 build services / M60 queue control |
| E215 `host.availability_changed` | Host agent or supervisor | `host` | — | `host:HostRef`, `status:HostStatus`, `capability:CapabilityRef[]`, `proof:EvidenceRef[]` | M13, M37, M38, M39, M58, M60 | M37, M38, M39, M58, M60 | — | Carry T3 · `T3:1736` | `ix-build` | `ix://agent-ix/ix-build/E215` | M58 build services / M60 queue control |
| E216 `batch.opened` | Planner or delivery controller | `batch` | P? | `batch:Batch`, `member_identities:Case[]`, `owner:Principal` | M43, M44 | M43 | — | Carry T3 · `T3:1737` | `ix-board` | `ix://agent-ix/ix-board/E216` | M43 |
| E217 `batch.dispatched` | Code lead | `batch` | P? | `batch:Batch`, `assignment:Assignment`, `verification_contract:VerificationContract` | M43, M44 | M43 | — | Carry T3 · `T3:1738` | `ix-board` | `ix://agent-ix/ix-board/E217` | M43 |
| E218 `batch.held` | Delivery controller | `batch` | P? | `batch:Batch`, `cause:Reason`, `resume_condition:TriggerRef` | M43, M44 | M43, M44 | — | Carry T3 · `T3:1739` | `ix-board` | `ix://agent-ix/ix-board/E218` | M43 |
| E219 `batch.ended` | Delivery controller | `batch` | P? | `batch:Batch`, `disposition:enum(landed,cancelled)` | M43, M44 | M43, M44 | — | Carry T3 · `T3:1740` | `ix-board` | `ix://agent-ix/ix-board/E219` | M43 |
| E220 `landing.group_formed` | Landing controller | `landing_group` | P? | `members:Case[]`, `base:GitCommit`, `pinned_heads:RepositoryCandidate[]`, `combined_test:BuildRequest?` | M44, M47 | M43, M44 | M43 | Carry T3 · `T3:1741` | `ix-board` | `ix://agent-ix/ix-board/E220` | M44 |
| E221 `landing.group_ended` | Landing controller | `landing_group` | P? | `group:LandingGroup`, `member_outcomes:MemberOutcome[]`, `final_disposition:Disposition` | M43, M44, M48 | M43, M44 | — | Carry T3 · `T3:1742` | `ix-board` | `ix://agent-ix/ix-board/E221` | M44 |

### T3 source reads, admission and history

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E222 `source.requested` | Board command | `source_run` | — | `run:SourceRun`, `operation:SourceOperation`, `caller_class:CallerClass`, `budget:BudgetRef` | M50, M53, M65 | M50, M52, M53, M65 | M52 | Carry T3 · `T3:1748` | `ix-board` | `ix://agent-ix/ix-board/E222` | M50 |
| E223 `cache.lookup_completed` | Cache | `cache_key` | V | `key:CacheKey`, `coverage:Coverage`, `freshness:Freshness`, `generation:ProviderGeneration` | M50, M51, M65 | M50, M56, M65 | M56 | Carry T3 · `T3:1749` | `ix-board` | `ix://agent-ix/ix-board/E223` | M51 |
| E224 `source.fetch_started` | Source adapter | `source_run` | — | `run:SourceRun`, `reservation:QuotaReservation`, `page:PageRef` | M50, M51, M53, M54 | M50, M51, M53, M54, M56 | M56 | Carry T3 · `T3:1750` | `ix-board` | `ix://agent-ix/ix-board/E224` | M50 |
| E225 `source.page_received` | Provider adapter | `source_page` | — | `page_identity:PageRef`, `revision:Revision`, `cost:QuotaQuantity`, `continuation:CursorValue?` | M50, M51, M53, M54 | M50, M51, M53, M54, M56 | M56 | Carry T3 · `T3:1751` | `ix-board` | `ix://agent-ix/ix-board/E225` | M50 |
| E226 `source.validated` | Source validator | `source_entity` | — | `entity:SourceEntityRef`, `coverage:Coverage`, `validation_evidence:EvidenceRef[]` | M50, M51, M54, M65 | M50, M51, M56, M65 | M56 | Carry T3 · `T3:1752` | `ix-board` | `ix://agent-ix/ix-board/E226` | M50 |
| E227 `source.published` | Cache | `source_projection` | V | `projection:ProjectionRef`, `generation:ProviderGeneration`, `published_at:Instant` | M50, M51, M54, M56, M65 | M50, M51, M56, M65 | — | Carry T3 · `T3:1753` | `ix-board` | `ix://agent-ix/ix-board/E227` | M51 |
| E228 `source.failed` | Source adapter | `source_run` | — | `operation:SourceOperation`, `failure_category:SourceFailureKind`, `affected_keys:CacheKey[]` | M08, M50, M51, M52, M53, M54, M55, M56, M65 | M08, M48, M50, M51, M53, M54, M55, M56, M65 | M48 | Carry T3 · `T3:1754` | `ix-board` | `ix://agent-ix/ix-board/E228` | M50 |
| E229 `source.deferred` | Admission or budget controller | `source_run` | — | `operation:SourceOperation`, `reason:Reason`, `retry_at:Instant?` | M50, M51, M52, M53, M54, M65 | M08, M50, M51, M53, M54, M56, M65 | M08, M56 | Carry T3 · `T3:1755` | `ix-board` | `ix://agent-ix/ix-board/E229` | M50 |
| E230 `cache.invalidated` | Authorized mutation adapter | `cache_key` | V | `entity:SourceEntityRef`, `previous_generation:ProviderGeneration`, `current_generation:ProviderGeneration` | M50, M51, M54, M65 | M51, M56, M65 | M56 | Carry T3 · `T3:1756` | `ix-board` | `ix://agent-ix/ix-board/E230` | M51 |
| E231 `quota.evidence_observed` | Provider adapter | `quota_pool` | — | `pool:QuotaPool`, `dimension:QuotaDimension`, `capacity:QuotaQuantity`, `remaining:QuotaQuantity`, `reset_at:Instant?` | M52, M53 | M52 | — | Carry T3 · `T3:1757` | `ix-board` | `ix://agent-ix/ix-board/E231` | M52/M53 |
| E232 `quota.reserved` | Quota gate | `quota_pool` | — | `pool:QuotaPool`, `dimension:QuotaDimension`, `request:SourceRun`, `cost:QuotaQuantity` | M52, M53 | M50, M52, M53 | M50 | Carry T3 · `T3:1758` | `ix-board` | `ix://agent-ix/ix-board/E232` | M52/M53 |
| E233 `quota.held` | Quota gate | `quota_pool` | — | `pool:QuotaPool`, `caller:CallerClass`, `hold_reason:Reason`, `retry_at:Instant?` | M50, M52, M53 | M50, M53 | — | Carry T3 · `T3:1759` | `ix-board` | `ix://agent-ix/ix-board/E233` | M52/M53 |
| E234 `quota.settled` | Quota gate | `quota_reservation` | — | `reservation:QuotaReservation`, `actual_cost:QuotaQuantity`, `provider_evidence:EvidenceRef[]` | M52, M53 | M52, M53 | — | Carry T3 · `T3:1760` | `ix-board` | `ix://agent-ix/ix-board/E234` | M52/M53 |
| E235 `quota.backoff_started` | Provider adapter | `quota_pool` | — | `pool:QuotaPool`, `limit_type:QuotaDimension`, `reset_at:Instant` | M52, M53, M57 | M50, M52 | M50 | Carry T3 · `T3:1761` | `ix-board` | `ix://agent-ix/ix-board/E235` | M52/M53 |
| E236 `quota.window_changed` | Quota clock | `quota_pool` | — | `pool:QuotaPool`, `previous_window:TimeWindow`, `current_window:TimeWindow`, `deadline:DeadlineRef` | M52, M53 | M52, M53 | — | Carry T3 · `T3:1762` | `ix-board` | `ix://agent-ix/ix-board/E236` | M52/M53 |
| E237 `source.cursor_committed` | Ingestion controller | `source_stream` | — | `stream:SourceStreamRef`, `coverage:Coverage`, `watermark:Watermark` | M54, M55 | M54, M55 | — | Carry T3 · `T3:1763` | `ix-board` | `ix://agent-ix/ix-board/E237` | M54 |
| E238 `source.gap_detected` | Ingestion controller | `source_stream` | — | `stream:SourceStreamRef`, `missing_interval:TimeWindow`, `consequence:Reason` | M08, M32, M54, M55 | M54, M55 | — | Carry T3 · `T3:1764` | `ix-board` | `ix://agent-ix/ix-board/E238` | M54 |
| E239 `source.resumed` | Ingestion controller | `source_stream` | — | `stream:SourceStreamRef`, `repaired_coverage:Coverage`, `watermark:Watermark` | M54, M55 | M54, M55 | — | Carry T3 · `T3:1765` | `ix-board` | `ix://agent-ix/ix-board/E239` | M54 |
| E240 `journal.event_appended` | Factory journal | `event` | — | `event_identity:EventRef`, `sequence:Ordinal`, `model_revision:ModelRevision` | M55, M56, M65 | M55, M56, M65 | — | Retain M55-only append authority; other outputs are append requests · `T3:1766` | `ix-board` | `ix://agent-ix/ix-board/E240` | M55 |
| E241 `journal.replay_completed` | Factory journal | `journal_replay` | — | `interval:ReplayInterval`, `resulting_projection:ProjectionRef`, `coverage:Coverage` | M55, M56, M65 | M55, M63, M65 | M63 | Carry T3 · `T3:1767` | `ix-board` | `ix://agent-ix/ix-board/E241` | M55 |
| E242 `observation.publication_decided` | Observation store | `observation` | — | `run:SourceRun`, `outcome:enum(published,older_than_current)` | M56, M65 | M56, M65 | — | Carry T3 · `T3:1768` | `ix-board` | `ix://agent-ix/ix-board/E242` | M56 |

### T3 scheduled operation, resources and measurement

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E243 `schedule.declared` | Service or program owner | `scheduled_job` | — | `job:ScheduledJob`, `owner:Principal`, `schedule:ScheduleRef`, `limits:PolicyRef` | M57, M58, M64, M67, M68 | M57, M64, M67, M68 | — | Carry T3 · `T3:1774` | `dev-team` | `ix://agent-ix/dev-team/E243` | M57 cadence and job owners in participating repositories |
| E244 `schedule.due` | Scheduler | `scheduled_job` | — | `job:ScheduledJob`, `due_at:Instant`, `period:TimeWindow`, `deadline:DeadlineRef` | M07, M08, M57, M64, M67, M68 | M57, M64, M67, M68 | — | Carry T3 · `T3:1775` | `dev-team` | `ix://agent-ix/dev-team/E244` | M57 cadence and job owners in participating repositories |
| E245 `schedule.claimed` | Scheduler | `schedule_run` | — | `job:ScheduledJob`, `run:ScheduleRun`, `claim:ScheduleClaimRef` | M57, M64, M67, M68 | M57, M64, M67 | — | Carry T3 · `T3:1776` | `dev-team` | `ix://agent-ix/dev-team/E245` | M57 cadence and job owners in participating repositories |
| E246 `schedule.started` | Scheduled worker | `schedule_run` | — | `run:ScheduleRun`, `service:ServiceInstance`, `execution_identity:SubjectRef` | M57, M58, M64, M67, M68 | M57, M58, M64, M67, M68 | — | Carry T3 · `T3:1777` | `dev-team` | `ix://agent-ix/dev-team/E246` | M57 cadence and job owners in participating repositories |
| E247 `schedule.finished` | Scheduled worker | `schedule_run` | — | `run:ScheduleRun`, `result:Outcome`, `evidence:EvidenceRef[]` | M57, M58, M64, M67, M68 | M57, M64, M67, M68 | — | Carry T3 · `T3:1778` | `dev-team` | `ix://agent-ix/dev-team/E247` | M57 cadence and job owners in participating repositories |
| E248 `schedule.overdue` | Scheduler | `scheduled_job` | — | `job:ScheduledJob`, `deadline:DeadlineRef`, `missing_receipt:ProofKind` | M14, M57, M58, M64, M67, M68 | M57, M58, M64, M67, M68 | — | Carry T3 · `T3:1779` | `dev-team` | `ix://agent-ix/dev-team/E248` | M57 cadence and job owners in participating repositories |
| E249 `resource.reserved` | ix-build resource manager | `resource` | V? | `resource:ResourceRef`, `request:BuildRequest`, `owner:Principal` | M59, M61 | M59 | — | Carry T3 · `T3:1780` | `ix-build` | `ix://agent-ix/ix-build/E249` | M59 |
| E250 `resource.retained` | ix-build resource manager | `resource` | V? | `resource:ResourceRef`, `reason:Reason`, `retention_owner:Principal` | M59, M61 | M59 | — | Carry T3 · `T3:1781` | `ix-build` | `ix://agent-ix/ix-build/E250` | M59 |
| E251 `resource.released` | ix-build resource manager | `resource` | V? | `resource:ResourceRef`, `absence_of_use_evidence:EvidenceRef[]` | M49, M59, M61 | M39, M49, M59, M61 | M39 | Carry T3 · `T3:1782` | `ix-build` | `ix://agent-ix/ix-build/E251` | M59 |
| E252 `interactive.session_changed` | ix-build interactive manager | `interactive_session` | — | `request:BuildRequest`, `action:enum(attach,detach,save,resume,close)` | M59, M61 | M59, M61 | — | Carry T3 · `T3:1783` | `ix-build` | `ix://agent-ix/ix-build/E252` | M61 |
| E253 `probe.started` | ix-build probe controller | `probe_batch` | — | `batch:ProbeBatch`, `declared_inputs:ProbeInputRef[]`, `measurements:MetricId[]` | M62, M64 | M62, M64 | — | Carry T3 · `T3:1784` | `ix-build` | `ix://agent-ix/ix-build/E253` | M62 |
| E254 `probe.finished` | Probe worker | `probe_batch` | — | `measurements:MeasurementRef[]`, `coverage:Coverage`, `result:Outcome` | M62, M64 | M62, M64 | — | Carry T3 · `T3:1785` | `ix-build` | `ix://agent-ix/ix-build/E254` | M62 |
| E255 `cache.publication_requested` | Build worker | `cache_publication` | — | `cache_key:CacheKey`, `eligibility:DecisionRef`, `source:SourceRevision` | M62, M64 | M62, M64 | — | Carry T3 · `T3:1786` | `ix-build` | `ix://agent-ix/ix-build/E255` | M62 |
| E256 `cache.publication_finished` | Cache publisher | `cache_publication` | — | `key:CacheKey`, `result:enum(published,skipped,failed)` | M62, M64 | M62, M64 | — | Carry T3 · `T3:1787` | `ix-build` | `ix://agent-ix/ix-build/E256` | M62 |
| E257 `forecast.issued` | Board forecast controller | `forecast` | — | `population:ScopeRef`, `horizon:TimeWindow`, `prediction:ForecastValue`, `baseline:EvidenceRef` | M63, M64, M66 | M63 | — | Carry T3 · `T3:1788` | `ix-board` | `ix://agent-ix/ix-board/E257` | M63 |
| E258 `forecast.matured` | Board outcome observer | `forecast` | — | `forecast:Forecast`, `actual_outcomes:ForecastOutcome[]` | M63, M64, M66 | M63 | — | Carry T3 · `T3:1789` | `ix-board` | `ix://agent-ix/ix-board/E258` | M63 |
| E259 `forecast.voided` | Board forecast controller | `forecast` | — | `forecast:Forecast`, `invalidating_evidence:EvidenceRef[]` | M63, M66 | M63 | — | Carry T3 · `T3:1790` | `ix-board` | `ix://agent-ix/ix-board/E259` | M63 |
| E260 `measurement.collected` | Exporter | `measurement_series` | — | `series:SeriesRef`, `samples:MeasurementRef[]`, `sampled_at:Instant`, `coverage:Coverage` | M13, M64 | M64 | — | Carry T3 · `T3:1791` | `dev-team` | `ix://agent-ix/dev-team/E260` | M64 participating measurement producers, including M62 |
| E261 `measurement.published` | Publisher | `measurement_series` | — | `series:SeriesRef`, `period:TimeWindow`, `publication_evidence:EvidenceRef[]` | M64, M65, M66 | M64 | — | Carry T3 · `T3:1792` | `dev-team` | `ix://agent-ix/dev-team/E261` | M64 participating measurement producers, including M62 |
| E262 `measurement.expired` | Measurement clock | `measurement_series` | — | `series:SeriesRef`, `previous_at:Instant`, `freshness_limit:Duration`, `deadline:DeadlineRef` | M13, M64, M65 | M64, M65 | — | Carry T3 · `T3:1793` | `dev-team` | `ix://agent-ix/dev-team/E262` | M64 participating measurement producers, including M62 |
| E263 `view.opened` | Operator client | `view_session` | — | `user:Principal`, `requested_scope:ScopeRef`, `view:ViewKind` | M65 | M65 | — | Carry T3 · `T3:1794` | `dev-team` | `ix://agent-ix/dev-team/E263` | M65 participating operator clients |
| E264 `view.scope_selected` | Operator client | `view_session` | — | `selection:ScopeRef`, `resolution:ScopeResolution`, `precedence:SelectionSource` | M65 | M65 | — | Carry T3 · `T3:1795` | `dev-team` | `ix://agent-ix/dev-team/E264` | M65 participating operator clients |
| E265 `view.command_requested` | Authenticated operator | `view_session` | — | `command:CommandRef`, `target:SubjectRef`, `originating_view:ViewSession` | M17, M23, M65 | M65 | — | Carry T3 · `T3:1796` | `dev-team` | `ix://agent-ix/dev-team/E265` | M65 participating operator clients |
| E266 `view.closed` | Operator client | `view_session` | — | `view_session:ViewSession` | M65 | M65 | — | Carry T3 · `T3:1797` | `dev-team` | `ix://agent-ix/dev-team/E266` | M65 participating operator clients |

### T3 improvement, assurance and subordinate workflows

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E267 `improvement.proposed` | Coordinator or assessment owner | `improvement` | — | `hypothesis:HypothesisRef`, `scope:ScopeRef`, `baseline:EvidenceRef` | M66, M67 | M66, M67 | — | Carry T3 · `T3:1803` | `ix-board` | `ix://agent-ix/ix-board/E267` | M66 |
| E268 `improvement.applied` | Authorized owner | `improvement` | — | `intervention:Improvement`, `applied_at:Instant`, `expected_effect:MeasurementTarget` | M66, M67 | M66, M67 | — | Carry T3 · `T3:1804` | `ix-board` | `ix://agent-ix/ix-board/E268` | M66 |
| E269 `improvement.measured` | Board analysis | `improvement` | — | `before_evidence:EvidenceRef[]`, `after_evidence:EvidenceRef[]`, `sample_coverage:Coverage` | M66, M67 | M66, M67 | — | Carry T3 · `T3:1805` | `ix-board` | `ix://agent-ix/ix-board/E269` | M66 |
| E270 `improvement.ended` | Assessment owner | `improvement` | — | `outcome:enum(helped,did_not_help,inconclusive,withdrawn)` | M66, M67 | M66, M67 | — | Carry T3 · `T3:1806` | `ix-board` | `ix://agent-ix/ix-board/E270` | M66 |
| E271 `assessment.opened` | Assessment owner | `assessment` | — | `assessment:Assessment`, `scope:ScopeRef`, `period:TimeWindow` | M67, M68, M69 | M67, M68, M69 | — | Carry T3 · `T3:1807` | `dev-team` | `ix://agent-ix/dev-team/E271` | M67 |
| E272 `assessment.submitted` | Assigned assessor | `assessment` | — | `assessment:Assessment`, `evidence:EvidenceRef[]`, `findings:Finding[]` | M67, M68, M69 | M67, M68, M69 | — | Carry T3 · `T3:1808` | `dev-team` | `ix://agent-ix/dev-team/E272` | M67 |
| E273 `assessment.completed` | Assessment owner | `assessment` | — | `assessment:Assessment`, `result:Outcome`, `action_references:ActionRecordRef[]` | M67, M68, M69 | M67, M68 | — | Carry T3 · `T3:1809` | `dev-team` | `ix://agent-ix/dev-team/E273` | M67 |
| E274 `obligation.assigned` | Board schedule controller | `obligation` | P? | `duty:Obligation`, `role:Role`, `due_at:Instant` | M07, M29, M68, M69 | M68 | — | Carry T3 · `T3:1810` | `ix-board` | `ix://agent-ix/ix-board/E274` | M68 |
| E275 `obligation.accepted` | Authorized receiver | `obligation` | P? | `duty:Obligation`, `artifact:ArtifactRef`, `acceptance:DecisionRef` | M68, M69 | M68 | — | Carry T3 · `T3:1811` | `ix-board` | `ix://agent-ix/ix-board/E275` | M68 |
| E276 `obligation.waived` | Authorized owner | `obligation` | P? | `duty:Obligation`, `reason:Reason`, `authority:AuthorityRef` | M68, M69 | M68, M69 | — | Carry T3 · `T3:1812` | `ix-board` | `ix://agent-ix/ix-board/E276` | M68 |
| E277 `feature.ready_for_check` | Delivery lead | `work_request` | — | `request:WorkRequest`, `delivered_revision:Revision`, `acceptance_criteria:RequirementRef[]` | M69 | M69 | — | Carry T3 · `T3:1813` | `ix-board` | `ix://agent-ix/ix-board/E277` | M69 |
| E278 `feature.checked` | Requester or assigned checker | `work_request` | — | `request:WorkRequest`, `result:enum(accepted,rejected,incomplete)` | M69 | M69 | — | Carry T3 · `T3:1814` | `ix-board` | `ix://agent-ix/ix-board/E278` | M69 |
| E279 `feature.closed` | Intake owner | `work_request` | — | `request:WorkRequest`, `linked_outcome:DecisionRef`, `evidence:EvidenceRef[]` | M69 | M69 | — | Carry T3 · `T3:1815` | `ix-board` | `ix://agent-ix/ix-board/E279` | M69 |
| E280 `assurance.depth_chosen` | Assessment authority | `assurance_plan` | — | `risk:RiskClass`, `methods:ReviewMethod[]`, `scope:ScopeRef` | M70, M76 | M70, M76 | — | Carry T3 · `T3:1816` | `quoin` | `ix://agent-ix/quoin/E280` | M70 |
| E281 `assurance.depth_agreed` | Authorized reviewer | `assurance_plan` | — | `assessment_plan:AssurancePlan`, `acceptance:DecisionRef` | M70, M76 | M70, M76 | — | Carry T3 · `T3:1817` | `quoin` | `ix://agent-ix/quoin/E281` | M70 |
| E282 `assurance.evidence_gathered` | Review or proof producer | `assurance_plan` | — | `required_method:ReviewMethod`, `evidence:EvidenceRef[]` | M70, M76 | M70 | — | Carry T3 · `T3:1818` | `quoin` | `ix://agent-ix/quoin/E282` | M70 |
| E283 `assurance.decided` | Assessment authority | `assurance_plan` | — | `result:enum(accepted,rejected,held,superseded)` | M70, M76 | M70, M76 | — | Carry T3 · `T3:1819` | `quoin` | `ix://agent-ix/quoin/E283` | M70 |
| E284 `workflow.created` | ix-flow | `workflow_run` | P? | `definition:WorkflowDefinition`, `run_identity:WorkflowRun`, `actor:Principal` | M71 | M71 | — | Carry T3 · `T3:1820` | `ix-flow` | `ix://agent-ix/ix-flow/E284` | M71/M72 |
| E285 `phase.advanced` | ix-flow | `workflow_run` | P? | `prior_phase:PhaseId`, `target_phase:PhaseId`, `revision:Revision` | M71, M72 | M71, M72 | — | Carry T3 · `T3:1821` | `ix-flow` | `ix://agent-ix/ix-flow/E285` | M71/M72 |
| E286 `gate.deferred` | ix-flow | `workflow_gate` | — | `gate:WorkflowGate`, `token:GateTokenRef`, `required_actor:Principal` | M71, M72 | M71, M72 | — | Carry T3 · `T3:1822` | `ix-flow` | `ix://agent-ix/ix-flow/E286` | M71/M72 |
| E287 `gate.acknowledged` | Authorized person | `workflow_gate` | — | `gate:WorkflowGate`, `token:GateTokenRef`, `response:GateResponse` | M71, M72 | M71, M72 | — | Carry T3 · `T3:1823` | `ix-flow` | `ix://agent-ix/ix-flow/E287` | M71/M72 |
| E288 `gate.auto_acked` | ix-flow | `workflow_gate` | — | `gate:WorkflowGate`, `configured_rule:RuleRef`, `evidence:EvidenceRef[]` | M71, M72 | M71, M72 | — | Carry T3 · `T3:1824` | `ix-flow` | `ix://agent-ix/ix-flow/E288` | M71/M72 |
| E289 `interview.answers_recorded` | Workflow participant | `workflow_run` | P? | `run:WorkflowRun`, `question_identities:QuestionRef[]`, `responses:InterviewAnswer[]` | M71, M72 | M71, M72 | — | Carry T3 · `T3:1825` | `ix-flow` | `ix://agent-ix/ix-flow/E289` | M71/M72 |
| E290 `item.added` | Workflow participant | `workflow_item` | — | `run:WorkflowRun`, `item:WorkflowItem`, `type:WorkflowItemKind` | M71 | M71 | — | Carry T3 · `T3:1826` | `ix-flow` | `ix://agent-ix/ix-flow/E290` | M71/M72 |
| E291 `item.updated` | Workflow participant | `workflow_item` | — | `item:WorkflowItem`, `revision:Revision` | M71 | M71 | — | Carry T3 · `T3:1827` | `ix-flow` | `ix://agent-ix/ix-flow/E291` | M71/M72 |
| E292 `item.system_seeded` | Trusted workflow host | `workflow_item` | — | `system_owned_item:WorkflowItem` | M71, M72 | M71, M72 | — | Carry T3 · `T3:1828` | `ix-flow` | `ix://agent-ix/ix-flow/E292` | M71/M72 |
| E293 `items.linked` | Workflow participant | `workflow_run` | P? | `source_item:WorkflowItem`, `target_item:WorkflowItem`, `relationship:RelationshipKind` | M71, M72 | M71, M72 | — | Carry T3 · `T3:1829` | `ix-flow` | `ix://agent-ix/ix-flow/E293` | M71/M72 |

### T3 catalogue, publication and qualification

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E294 `publisher.claimed` | Authorized publisher | `publisher` | — | `source:SourceEntityRef`, `publisher:Publisher`, `ownership_evidence:EvidenceRef[]` | M73 | M73 | — | Carry T3 · `T3:1835` | `agent-plugins` | `ix://agent-ix/agent-plugins/E294` | M73 |
| E295 `publisher.changed` | Catalogue maintainer | `publisher` | — | `previous_owner:Principal`, `current_owner:Principal` | M73 | M73 | — | Carry T3 · `T3:1836` | `agent-plugins` | `ix://agent-ix/agent-plugins/E295` | M73 |
| E296 `catalogue.submitted` | Publisher | `catalogue_entry` | — | `entry:CatalogueEntry`, `source_revision:SourceRevision`, `evidence:EvidenceRef[]` | M73, M74 | M73, M74 | — | Carry T3 · `T3:1837` | `agent-plugins` | `ix://agent-ix/agent-plugins/E296` | M73 |
| E297 `catalogue.reviewed` | Catalogue reviewer | `catalogue_entry` | — | `entry:CatalogueEntry`, `assessed_revision:Revision`, `outcome:Outcome` | M73, M74 | M73, M74 | — | Carry T3 · `T3:1838` | `agent-plugins` | `ix://agent-ix/agent-plugins/E297` | M73 |
| E298 `catalogue.listed` | Catalogue maintainer | `catalogue_entry` | — | `entry:CatalogueEntry`, `accepted_identity:SourceEntityRef` | M73, M74 | M73, M74 | — | Carry T3 · `T3:1839` | `agent-plugins` | `ix://agent-ix/agent-plugins/E298` | M73 |
| E299 `catalogue.status_changed` | Authorized publisher or maintainer | `catalogue_entry` | — | `entry:CatalogueEntry`, `condition:enum(advisory,blocked,restored,withdrawn)` | M73, M74 | M73, M74 | — | Carry T3 · `T3:1840` | `agent-plugins` | `ix://agent-ix/agent-plugins/E299` | M73 |
| E300 `release.evidence_bound` | Code lead | `release` | P? | `deliverable:DeliverableRef`, `scope:ScopeRef`, `receipts:ProviderReceipt[]` | M74 | M74 | — | Carry T3 · `T3:1841` | `ix-board` | `ix://agent-ix/ix-board/E300` | M74 |
| E301 `release.accepted` | Assessment authority | `release` | P? | `deliverable:DeliverableRef`, `acceptance_evidence:EvidenceRef[]` | M74 | M74 | — | Carry T3 · `T3:1842` | `ix-board` | `ix://agent-ix/ix-board/E301` | M74 |
| E302 `release.authorized` | Owner or standing authority evaluator | `release` | P? | `deliverable:DeliverableRef`, `authority:AuthorityRef`, `revision:Revision` | M74 | M74 | — | Carry T3 · `T3:1843` | `ix-board` | `ix://agent-ix/ix-board/E302` | M74 |
| E303 `release.published` | Authorized code lead | `release` | P? I? | `published_identity:PublicationRef`, `provider_receipt:ProviderReceipt` | M74 | M74 | — | Carry T3 · `T3:1844` | `ix-board` | `ix://agent-ix/ix-board/E303` | M74 |
| E304 `release.confirmed` | Publication observer | `release` | P? I? | `published_identity:PublicationRef`, `verified_result:EvidenceRef` | M74 | M74 | — | Carry T3 · `T3:1845` | `ix-board` | `ix://agent-ix/ix-board/E304` | M74 |
| E305 `monitor.observation` | Sandbox observer | `sandbox_execution` | — | `execution:SandboxExecution`, `current_observation:EvidenceRef` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1846` | `ix-runtime` | `ix://agent-ix/ix-runtime/E305` | M75 |
| E306 `monitor.ready` | Sandbox observer | `sandbox_execution` | — | `execution:SandboxExecution`, `readiness_proof:EvidenceRef[]` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1847` | `ix-runtime` | `ix://agent-ix/ix-runtime/E306` | M75 |
| E307 `monitor.exit_success` | Sandbox observer | `sandbox_execution` | — | `execution:SandboxExecution`, `exit_evidence:EvidenceRef[]` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1848` | `ix-runtime` | `ix://agent-ix/ix-runtime/E307` | M75 |
| E308 `monitor.cleanup_confirmed` | Sandbox observer | `sandbox_execution` | — | `execution:SandboxExecution`, `cleanup_receipt:ProviderReceipt` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1849` | `ix-runtime` | `ix://agent-ix/ix-runtime/E308` | M75 |
| E309 `monitor.hold_checked` | Qualification observer | `sandbox_execution` | — | `hold:HoldRef`, `comparison_result:Outcome` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1850` | `ix-runtime` | `ix://agent-ix/ix-runtime/E309` | M75 |
| E310 `monitor.end` | Qualification observer | `sandbox_execution` | — | `observation:EvidenceRef`, `terminal_evidence:EvidenceRef[]` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1851` | `ix-runtime` | `ix://agent-ix/ix-runtime/E310` | M75 |
| E311 `monitor.heartbeat_gap` | Sandbox observer | `sandbox_execution` | — | `execution:SandboxExecution`, `missing_heartbeat:DeadlineRef` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1852` | `ix-runtime` | `ix://agent-ix/ix-runtime/E311` | M75 |
| E312 `monitor.telemetry_loss` | Sandbox observer | `sandbox_execution` | — | `execution:SandboxExecution`, `missing_coverage:Coverage` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1853` | `ix-runtime` | `ix://agent-ix/ix-runtime/E312` | M75 |
| E313 `monitor.hook_fault` | Native hook observer | `sandbox_execution` | — | `execution:SandboxExecution`, `hook_failure:Reason` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1854` | `ix-runtime` | `ix://agent-ix/ix-runtime/E313` | M75 |
| E314 `monitor.stale_evidence` | Sandbox observer | `sandbox_execution` | — | `fact:FactKey`, `age:Duration`, `expires_at:Instant` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1855` | `ix-runtime` | `ix://agent-ix/ix-runtime/E314` | M75 |
| E315 `monitor.incomplete` | Sandbox observer | `sandbox_execution` | — | `missing_terminal_evidence:ProofKind[]` | M75, M76 | M75, M76 | — | Carry T3 · `T3:1856` | `ix-runtime` | `ix://agent-ix/ix-runtime/E315` | M75 |
| E316 `qualification.prepared` | Assurance harness | `qualification_run` | — | `model:ModelRevision`, `source_revision:SourceRevision`, `fixtures:FixtureSetRef` | M76 | M76 | — | Carry T3 · `T3:1857` | `dev-team` | `ix://agent-ix/dev-team/E316` | M76 participating qualification harnesses |
| E317 `qualification.executed` | Assurance harness | `qualification_run` | — | `run:QualificationRun`, `cases:QualificationCaseRef[]`, `recorded_observations:EvidenceRef[]` | M76 | M76 | — | Carry T3 · `T3:1858` | `dev-team` | `ix://agent-ix/dev-team/E317` | M76 participating qualification harnesses |
| E318 `qualification.compared` | Assurance comparator | `qualification_run` | — | `expected_moves:TransitionId[]`, `actual_moves:TransitionId[]`, `coverage:Coverage` | M76 | M76 | — | Carry T3 · `T3:1859` | `dev-team` | `ix://agent-ix/dev-team/E318` | M76 participating qualification harnesses |
| E319 `qualification.recorded` | Assurance owner | `qualification_run` | — | `outcome:Outcome`, `limits:QualificationLimit[]`, `evidence_references:EvidenceRef[]` | M70, M76 | M76 | — | Carry T3 · `T3:1860` | `dev-team` | `ix://agent-ix/dev-team/E319` | M76 participating qualification harnesses |

### Proposals from 5.1 planning and authorization

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E320 `work.clarified` | Requester | `work_request` | — | `request:WorkRequest`, `answer:ClarificationAnswer` | M01, M69 | M01 | — | Retain proposal. Clarifying has no exit back to Proposed · `5.1:27` | `ix-board` | `ix://agent-ix/ix-board/E320` | M01/M69 intake controller |
| E321 `work.clarification_expired` | Board clock | `work_request` | — | `request:WorkRequest`, `due_at:Instant`, `deadline:DeadlineRef` | M01, M14 | M01 | — | Retain proposal. An unanswered clarification must surface to the planner · `5.1:28` | `ix-board` | `ix://agent-ix/ix-board/E321` | M01/M69 intake controller |
| E322 `design.started` | Designer | `specification` | — | `specification_revision:SpecRevision`, `designer:Principal` | M02 | M02 | — | Retain proposal. Specified to UnderDesign has no event · `5.1:29` | `quoin` | `ix://agent-ix/quoin/E322` | M02 |
| E323 `program.validation_requested` | Planner | `program` | P | `program:Program`, `proposed_revision:ProgramRevision` | M03 | M03 | — | Retain proposal. Draft to Validating has no event; also carries a revision of an Active program · `5.1:30` | `ix-board` | `ix://agent-ix/ix-board/E323` | M03 |
| E324 `program.completed` | Board program store | `program` | P | `program:Program`, `final_inventory:InventoryRef` | M03, M07 | M03 | — | Retain completion after final inventory; distinguish E024. Completing to Completed has no event · `5.1:31` | `ix-board` | `ix://agent-ix/ix-board/E324` | M03 |
| E325 `plan.validated` | Board planning controller | `plan` | — | `plan_revision:PlanRevision`, `result:enum(pass,fail)`, `findings:Finding[]` | M04 | M04 | — | Retain proposal. Ordered to Validated has no event; E029 is the commit · `5.1:32` | `ix-board` | `ix://agent-ix/ix-board/E325` | M04 |
| E326 `plan.satisfied` | Board planning controller | `plan` | — | `plan_revision:PlanRevision`, `member_outcomes:MemberOutcome[]` | M03, M04 | M03, M04 | — | Retain proposal. Committed to Satisfied has no event · `5.1:33` | `ix-board` | `ix://agent-ix/ix-board/E326` | M04 |
| E327 `plan.cancelled` | Planner | `plan` | — | `plan_revision:PlanRevision`, `reason:Reason`, `dispositions:MemberOutcome[]` | M04, M06, M43 | M04 | — | Retain proposal. Cancelled has no event · `5.1:34` | `ix-board` | `ix://agent-ix/ix-board/E327` | M04 |
| E328 `grant.claim_released` | Board grant controller | `approval` | P? | `grant:Approval`, `claim:GrantClaimRef`, `reason:Reason` | M05, M12 | M05 | — | Retain proposal. A claim whose assignment was refused has no way back · `5.1:35` | `ix-board` | `ix://agent-ix/ix-board/E328` | M05 |
| E329 `change.unready` | Board planning controller | `case` | P? C A? | `case:Case`, `failed_start_condition:RuleRef` | M06, M08, M11 | M06 | — | Retain proposal. Ready to Planned has no event (blocker added, grant ended, hold set) · `5.1:36` | `ix-board` | `ix://agent-ix/ix-board/E329` | M06 |
| E330 `change.created` | Board case controller | `case` | P? C A? | `case:Case`, `ticket:Ticket`, `origin:Choice(intake:EventRef,plan:EventRef)`, `plan_item:PlanItemRef?` | M06, M04 | M06 | — | Retain proposal. Case creation follows exact ticket readback, with either intake E012 or plan E026 as the typed origin · `5.1:37` | `ix-board` | `ix://agent-ix/ix-board/E330` | M06 |
| E331 `spec.withdrawn` | Specification owner | `specification` | — | `revision:SpecRevision`, `reason:Reason` | M02, M35, M70 | M02 | — | Retain pre-approval withdrawal; distinguish E020. Withdrawal of a revision that was never approved; E020 covers retirement of an approved one · `5.1:38` | `quoin` | `ix://agent-ix/quoin/E331` | M02 |

### Proposals from 5.2 coordination and lane allocation

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E340 `assignment.refused` | Board assignment controller | `assignment_proposal` | — | `proposal:AssignmentProposal`, `reason:Reason`, `failing_or_unknown_facts:GuardFinding[]` | M07, M11, M12, M14 | M12 | — | Retain proposal · `5.2:20` | `ix-board` | `ix://agent-ix/ix-board/E340` | M12 |
| E341 `assignment.transfer_cancelled` | Coordinator through Board | `assignment` | P? C? A? | `assignment:Assignment`, `transfer_request:Handoff`, `reason:Reason` | M11, M12, M21 | M12 | — | Retain proposal · `5.2:21` | `ix-board` | `ix://agent-ix/ix-board/E341` | M12 |
| E342 `assignment.dispatch_failed` | Board assignment controller, from Relay's terminal delivery outcome | `assignment` | P? C? A | `assignment:Assignment`, `epoch:AssignmentEpoch`, `message:Message?`, `relay_cause:Reason` | M11, M12, M14 | M12, M14 | — | Retain proposal · `5.2:22` | `ix-board` | `ix://agent-ix/ix-board/E342` | M12 |
| E343 `capacity.discovery_stepped` | Capacity controller | `capacity_campaign` | — | `campaign:CapacityCampaign`, `step:Ordinal`, `target:HostRef`, `window:TimeWindow` | M13, M64 | M13 | — | Retain proposal · `5.2:23` | `ix-board` | `ix://agent-ix/ix-board/E343` | M13 |
| E344 `intervention.claim_released` | Board action controller or its claim clock | `action_claim` | P? | `condition:Obligation`, `claim:ActionClaim`, `reason:Reason`, `attempt_spent:Bool` | M14 | M14 | — | Retain proposal · `5.2:24` | `ix-board` | `ix://agent-ix/ix-board/E344` | M14 |

### Proposals from 5.3 communication delivery decisions

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E360 `message.validated` | Relay send validator | `message_request` | — | `request:MessageRequest`, `size:Bytes`, `content_check:ValidationResult` | M17 | M17 | — | Retain proposal · `5.3:42` | `ix-relay` | `ix://agent-ix/ix-relay/E360` | M17 |
| E361 `message.duplicate_detected` | Relay store | `message_request` | — | `request:MessageRequest`, `deduplication_key:IdempotencyKey`, `original_message_id:Message` | M17 | M17 | — | Retain proposal · `5.3:43` | `ix-relay` | `ix://agent-ix/ix-relay/E361` | M17 |
| E362 `message.send_cancelled` | Sender, or send deadline | `message_request` | — | `request:MessageRequest`, `reason:Reason` | M17 | M17 | — | Retain proposal · `5.3:44` | `ix-relay` | `ix://agent-ix/ix-relay/E362` | M17 |
| E363 `directory.publication_expired` | Relay clock | `directory_publication` | V | `host:HostRef`, `publication_generation:ProviderGeneration`, `lease_ended_at:Instant`, `deadline:DeadlineRef` | M15, M16 | M15, M16 | — | Retain proposal · `5.3:45` | `ix-relay` | `ix://agent-ix/ix-relay/E363` | M15 |
| E364 `message.submitted` | Route adapter | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `route:RouteId`, `submission_started_at:Instant` | M18, M19, M20 | M18, M19, M20 | — | Retain proposal · `5.3:46` | `ix-relay` | `ix://agent-ix/ix-relay/E364` | M18/M19/M20/M22 transport |
| E365 `message.undecodable` | Relay consumer | `relay_entry` | — | `raw_entry:RelayEntryRef`, `decode_failure:Reason` | M18, M22 | M18, M22 | — | Retain proposal · `5.3:47` | `ix-relay` | `ix://agent-ix/ix-relay/E365` | M22 |
| E366 `message.sender_notified` | Relay recovery | `message` | — | `original_id:Message`, `cause:Reason`, `notice_message_id:Message` | M17, M22 | M22 | — | Retain proposal · `5.3:48` | `ix-relay` | `ix://agent-ix/ix-relay/E366` | M22 |
| E367 `route.readiness_changed` | Watcher | `delivery_route` | — | `recipient:RecipientBinding`, `route:RouteId`, `ready:Bool`, `cause:Reason` | M19 | M19 | — | Retain proposal · `5.3:49` | `ix-relay` | `ix://agent-ix/ix-relay/E367` | M19 |
| E368 `route.not_sent` | Route adapter | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `no_submission_proof:EvidenceRef[]`, `cause:Reason`, `wake:WakeClaimDeadlineBinding?` | M18, M19, M20, M24 | M18, M19, M20, M24 | M24 | Retain proposal. Require at least one proof. M24 requires the immutable E125 wake binding · `5.3:50` | `ix-relay` | `ix://agent-ix/ix-relay/E368` | M18/M19/M20/M24 transport |
| E369 `route.undeliverable` | Route adapter | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `readback:Choice(gone:EvidenceRef,replaced:EvidenceRef,home_unverified:EvidenceRef)` | M18, M19, M20, M22 | M18, M19 | — | Retain proposal · `5.3:51` | `ix-relay` | `ix://agent-ix/ix-relay/E369` | M18/M19/M20/M22 transport |
| E370 `managed.authority_checked` | Relay managed delivery | `delivery_attempt` | S? V? | `attempt:DeliveryAttempt`, `result:enum(unmanaged,current,superseded,authority_uncertain,recipient_uncertain,assignment_scope_mismatch)`, `assignment_scope:ManagedAssignmentScope?`, `scope_issue:ManagedScopeGap?` | M18, M19, M20 | M18, M20 | M19 scope guard read | Compare exact declared scope from Board's immutable assignment. Hold a named unresolved binding and refuse a verified mismatch while preserving already dispatched custody for historical reconciliation · `5.3:52` | `ix-relay` | `ix://agent-ix/ix-relay/E370` | M20 |
| E371 `managed.custody_reserved` | Relay managed delivery | `delivery_attempt` | A S V? | `attempt:DeliveryAttempt`, `session_generation:SessionGeneration`, `assignment_epoch:AssignmentEpoch`, `reservation:DeliveryReservation`, `assignment_scope:ManagedAssignmentScope` | M18, M19, M20 | M20 | M19 scope guard read | Bind the same exact checked assignment, case, declared role and task kind at reservation and before submit · `5.3:53` | `ix-relay` | `ix://agent-ix/ix-relay/E371` | M20 |
| E372 `handoff.declined` | Verified recipient | `handoff` | — | `handoff:Handoff`, `session:NativeSession`, `reason:Reason` | M12, M14, M21 | M21 | — | Retain proposal · `5.3:54` | `ix-board` | `ix://agent-ix/ix-board/E372` | M21 |
| E373 `handoff.expired` | Board clock | `handoff` | — | `handoff:Handoff`, `offer_revision:Revision`, `deadline:DeadlineRef`, `last_receipt:ProviderReceipt?` | M12, M14, M21 | M21 | — | Retain proposal. Only the exact P20 instance for the open offer can expire it · `5.3:55` | `ix-board` | `ix://agent-ix/ix-board/E373` | M21 |
| E374 `recovery.custody_checked` | Watcher | `message` | — | `original_id:Message`, `prior_custodian:Principal?`, `result:enum(successor_unique,no_holder,prior_custody_may_act,unknown)` | M22 | M22 | — | Retain proposal · `5.3:56` | `ix-relay` | `ix://agent-ix/ix-relay/E374` | M22 |
| E375 `retention.expired` | Relay clock | `relay_record` | — | `record_kind:RelayRecordKind`, `record_id:SubjectRef`, `retention_rule:RuleRef`, `deadline:DeadlineRef` | M22, M23 | M18, M22, M23 | M18 | Retain proposal · `5.3:57` | `ix-relay` | `ix://agent-ix/ix-relay/E375` | M18/M22/M23 retention |
| E376 `wake.delivered` | Relay wake consumer | `wake_claim` | C A S V? | `wait:Wait`, `claim:WakeClaim`, `delivery_key:IdempotencyKey`, `delivery_receipt:WakeDeliveryReceipt` | M24 | M24 | — | Retain the exact transport receipt and original claim/key. E126 owns native resume · `5.3:58` | `ix-relay` | `ix://agent-ix/ix-relay/E376` | M24 transport SWM-1587 |
| E377 `wake.rebound` | Runtime resume authority | `wait` | C A S V? | `wait:Wait`, `previous_generation:SessionGeneration`, `current_generation:SessionGeneration`, `custody:Choice(unclaimed:Unit,committed:WakeCustodyBinding)` | M07, M24, M26 | M07, M24 | — | M07-T16B may project the original Runtime E377 only for the same wait, case and assignment epoch, verified live successor and unchanged current coverage. Keep Waiting. This supplies no resume, obligation release or fresh transport authority. Relay preserves and projects the original custody · `5.3:59`, M07-T16B | `ix-runtime` | `ix://agent-ix/ix-runtime/E377` | M24 registration SWM-1588 |
| E378 `watcher.cycle_completed` | Watcher | `watcher_cycle` | — | `host:HostRef`, `cycle:WatcherCycle`, `steps:WatcherStepResult[]` | M57, M58 | — | — | Retain watcher procedure event; M57/M58 integration in SWM-1708 · `5.3:60` | `ix-relay` | `ix://agent-ix/ix-relay/E378` | Watcher cycle SWM-1708, observed in M57/M58 |
| E379 `watcher.step_failed` | Watcher | `watcher_cycle` | — | `host:HostRef`, `cycle:WatcherCycle`, `step:WatcherStepKind`, `failure:Reason`, `consequence:Reason` | M57, M58 | — | — | Retain watcher procedure event; M57/M58 integration in SWM-1708 · `5.3:61` | `ix-relay` | `ix://agent-ix/ix-relay/E379` | Watcher cycle SWM-1708, observed in M57/M58 |

### Proposals from 5.4 role execution

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E380 `launch.declared` | Role-lane launcher | `role_launch` | P? | `role_definition:SpecRef`, `program:Program`, `lane_address:LaneAddress`, `home:HomeRef`, `pane:NativeLocation`, `mode:enum(start,resume)` | M25 | M25 | — | Retain proposal · `5.4:25` | `dev-team` | `ix://agent-ix/dev-team/E380` | M25 |
| E381 `launch.failed` | Role-lane launcher | `role_launch` | P? | `launch:RoleLaunch`, `stage:LaunchStage`, `cause:Reason`, `residue:ResourceRef[]` | M14, M25, M26 | M25 | — | Retain proposal · `5.4:26` | `dev-team` | `ix://agent-ix/dev-team/E381` | M25 |
| E382 `launch.cleaned` | Role-lane launcher | `role_launch` | P? | `launch:RoleLaunch`, `residue_dispositions:ResourceDisposition[]` | M25, M26, M27 | M25 | — | Retain proposal · `5.4:27` | `dev-team` | `ix://agent-ix/dev-team/E382` | M25 |
| E383 `session.resume_requested` | Authorized dispatcher or Runtime resume authority | `native_session` | C? A? S V? | `session:NativeSession`, `generation:SessionGeneration`, `cause:Reason`, `wait:Wait?` | M26, M27 | M26, M27 | — | Retain proposal · `5.4:28` | `ix-runtime` | `ix://agent-ix/ix-runtime/E383` | M26 |
| E384 `session.stop_requested` | Authorized dispatcher, launcher or operator | `native_session` | C? A? S V? | `session:NativeSession`, `mode:enum(drain,stop,cleanup)`, `authority:AuthorityRef` | M25, M26, M28 | M25, M26 | — | Retain proposal · `5.4:29` | `ix-runtime` | `ix://agent-ix/ix-runtime/E384` | M26 |
| E385 `session.failed` | Runtime session controller | `native_session` | C? A? S V? | `session:NativeSession`, `stage:SessionStage`, `cause:Reason`, `custody:Choice(known:CustodyRef,unresolved:Reason)` | M14, M26, M27, M33 | M26 | — | Retain proposal · `5.4:30` | `ix-runtime` | `ix://agent-ix/ix-runtime/E385` | M26 |
| E386 `grant.refused` | Runtime authority | `grant_request` | — | `request:GrantRequest`, `reason:Reason`, `failed_fact:GuardFinding` | M25, M26, M27, M34 | M25, M26, M27, M34 | — | Retain proposal · `5.4:31` | `ix-runtime` | `ix://agent-ix/ix-runtime/E386` | M27 |
| E387 `grant.released` | Runtime authority | `execution_grant` | — | `grant:ExecutionGrant`, `cause:enum(finished,unused,assignment_released)` | M12, M26, M27, M49 | M27 | — | Retain proposal · `5.4:32` | `ix-runtime` | `ix://agent-ix/ix-runtime/E387` | M27 |
| E388 `grant.expired` | Runtime authority clock | `execution_grant` | — | `grant:ExecutionGrant`, `expires_at:Instant`, `deadline:DeadlineRef` | M26, M27, M33, M34 | M26, M27, M33, M34 | — | Retain proposal · `5.4:33` | `ix-runtime` | `ix://agent-ix/ix-runtime/E388` | M27 |
| E389 `grant.eligibility_decided` | Runtime authority | `grant_request` | — | `request:GrantRequest`, `result:Choice(eligible:Unit,ineligible:GuardFinding[],unknown:GuardFinding[])` | M27 | M27 | — | Retain proposal · `5.4:34` | `ix-runtime` | `ix://agent-ix/ix-runtime/E389` | M27 |
| E390 `child.cancel_requested` | Parent lead through Runtime, or Runtime | `child_reservation` | C? A? S? | `child_reservation:ChildReservation`, `reason:Reason`, `authority:AuthorityRef` | M28, M29 | M28 | — | Retain proposal · `5.4:35` | `ix-runtime` | `ix://agent-ix/ix-runtime/E390` | M28 |
| E391 `effect.reserved` | Board case controller | `effect_intent` | C A? I | `intent:EffectIntent`, `case_revision:CaseRevision`, `exclusive_reservation:EffectReservation`, `expires_at:Instant` | M31, M47, M48 | M31 | — | Retain proposal · `5.4:36` | `ix-board` | `ix://agent-ix/ix-board/E391` | M31 |
| E392 `divergence.contained` | Board or Runtime | `divergence` | — | `occurrence:DivergenceRef`, `controls:ContainmentRef[]`, `types_covered:DivergenceKind[]`, `observe_only_types:DivergenceKind[]` | M14, M32 | M32 | — | Retain proposal · `5.4:37` | `dev-team` | `ix://agent-ix/dev-team/E392` | M32 shared Board/Runtime divergence |
| E393 `divergence.routed` | Board case controller | `divergence` | — | `occurrence:DivergenceRef`, `independent_owner:Principal`, `obligation:Obligation` | M14, M32 | — | — | Retain proposal · `5.4:38` | `ix-board` | `ix://agent-ix/ix-board/E393` | M32 |
| E394 `divergence.closed` | Board case controller | `divergence` | — | `occurrence:DivergenceRef`, `disposition:Disposition`, `controls_lifted:ContainmentRef[]` | M14, M32 | M32 | — | Retain proposal · `5.4:39` | `ix-board` | `ix://agent-ix/ix-board/E394` | M32 |
| E395 `hosted.start_requested` | Runtime session controller or build managed executor | `hosted_gate` | C? A? S? V? I? | `gate:HostedGate`, `grant:ExecutionGrant`, `dispatch_token:DispatchTokenRef` | M33, M40 | M33 | — | Retain proposal · `5.4:40` | `dev-team` | `ix://agent-ix/dev-team/E395` | M33/M40 hosted operation adapters |
| E396 `hosted.dispatched` | Hosted provider adapter | `hosted_gate` | C? A? S? V? I? | `gate:HostedGate`, `token:DispatchTokenRef`, `provider_operation_id:OperationRef` | M33, M40 | M33 | — | Retain proposal · `5.4:41` | `dev-team` | `ix://agent-ix/dev-team/E396` | M33/M40 hosted operation adapters |
| E397 `hosted.sealed` | Runtime authority | `hosted_gate` | C? A? S? V? I? | `gate:HostedGate`, `no_execution_proof:EvidenceRef[]` | M26, M33, M34, M40 | M26, M33, M34 | — | Retain proposal · `5.4:42` | `ix-runtime` | `ix://agent-ix/ix-runtime/E397` | M33 |
| E398 `placement.released` | Runtime | `placement_operation` | — | `subject:Choice(operation:OperationRef,reservation:PlacementReservation)`, `disposition:enum(released,settled)` | M27, M34 | M27, M34 | — | Retain Runtime placement operation; distinct from ix-build E173 · `5.4:43` | `ix-runtime` | `ix://agent-ix/ix-runtime/E398` | M27/M34 |
| E399 `stop.exception_authorized` | Verified operator through Runtime | `native_session` | C? A? S V? | `session:NativeSession`, `generation:SessionGeneration`, `operator:Principal`, `reason:Reason`, `stop_request:EventRef` | M30, M32 | M30 | — | Retain proposal. Exact E209 bound once to the current Stop · `5.4:44` | `ix-runtime` | `ix://agent-ix/ix-runtime/E399` | M30 |

### Proposals from 5.5 implementation and builds

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E400 `worktree.requested` | Code lead through Board | `worktree` | P? C A | `case:Case`, `ticket:Ticket`, `repository:RepositoryRef`, `base:GitCommit`, `assignment_epoch:AssignmentEpoch` | M35 | M35 | — | Retain proposal · `5.5:18` | `dev-team` | `ix://agent-ix/dev-team/E400` | M35 |
| E401 `worktree.reserved` | Worktree controller | `worktree` | P? C? | `worktree_id:Worktree`, `path_identity:PathRef`, `branch_name:GitRef` | M35 | M35 | — | Retain proposal · `5.5:19` | `dev-team` | `ix://agent-ix/dev-team/E401` | M35 |
| E402 `worktree.created` | Worktree controller | `worktree` | P? C? | `worktree_id:Worktree`, `outcome:enum(created,failed)`, `git_readback:EvidenceRef[]` | M35 | M35 | — | Retain proposal · `5.5:20` | `dev-team` | `ix://agent-ix/dev-team/E402` | M35 |
| E403 `build.submitted` | ix-build requester | `build_request` | P? C? A? V? | `request_id:BuildRequest`, `requester:Principal`, `source_revision:SourceRevision`, `command:CommandRef`, `case_binding:CaseBinding?`, `deduplication_key:IdempotencyKey` | M36 | M36 | — | Retain requester submission before E163 durable enqueue · `5.5:21` | `ix-build` | `ix://agent-ix/ix-build/E403` | M36 |
| E404 `build.caller_lease_expired` | Queue clock | `build_request` | P? C? A? V? | `request:BuildRequest`, `last_caller_contact_at:Instant`, `limit:Duration`, `deadline:DeadlineRef` | M36, M37 | M36, M37 | — | Retain proposal · `5.5:22` | `ix-build` | `ix://agent-ix/ix-build/E404` | M36 |
| E405 `build.record_removed` | Queue retention | `build_request` | P? C? A? V? | `request:BuildRequest`, `terminal_outcome:BuildOutcome`, `retention_rule:RuleRef` | M36 | M36 | — | Retain proposal · `5.5:23` | `ix-build` | `ix://agent-ix/ix-build/E405` | M36 |
| E406 `agent.registered` | Host agent | `host_agent` | V | `host_identity:HostRef`, `agent_generation:ProviderGeneration`, `binary_version:Version`, `protocol_version:Version`, `capabilities:CapabilityRef[]`, `custody_claims:CustodyRef[]` | M38 | M38 | — | Retain proposal · `5.5:24` | `ix-build` | `ix://agent-ix/ix-build/E406` | M38 host metrics and identity |
| E407 `agent.registration_decided` | Queue | `host_agent` | V | `agent_generation:ProviderGeneration`, `result:Choice(accepted:Unit,refused:Reason)` | M38, M58 | M38 | — | Retain proposal · `5.5:25` | `ix-build` | `ix://agent-ix/ix-build/E407` | M37 |
| E408 `admission.evaluated` | Local scheduler | `build_request` | P? C? A? V? | `request:BuildRequest`, `stage:enum(started,granted,held,refused)`, `reason:Reason?`, `policy_revision:Revision` | M37, M39 | M37, M39 | — | Retain proposal · `5.5:26` | `ix-build` | `ix://agent-ix/ix-build/E408` | M39 |
| E409 `admission.released` | Local scheduler | `admission_lease` | P? C? A? V | `admission_lease:AdmissionLease`, `resources_returned:ResourceQuantity[]`, `no_live_user_proof:EvidenceRef[]` | M38, M39, M59 | M37, M38, M39 | M37 | Retain proposal · `5.5:27` | `ix-build` | `ix://agent-ix/ix-build/E409` | M39 |
| E410 `build.start_attempted` | Build worker or managed executor | `execution_attempt` | P? C? A? V | `execution_attempt_id:ExecutionAttempt`, `command_group_intent:OperationRef`, `journal_reference:EvidenceRef` | M40, M41 | M40, M41 | — | Retain proposal · `5.5:28` | `ix-build` | `ix://agent-ix/ix-build/E410` | M40/M41 |
| E411 `build.supervisor_lost` | Watchdog or guardian | `execution_attempt` | P? C? A? V | `attempt:ExecutionAttempt`, `last_supervisor_contact_at:Instant`, `last_process_identity:ProcessRef?` | M36, M37, M41 | M36, M37, M41 | — | Retain proposal · `5.5:29` | `ix-build` | `ix://agent-ix/ix-build/E411` | M40/M41 |
| E412 `artifact.transfer_progress` | Artifact service | `artifact` | — | `output:ArtifactRef`, `stage:enum(preparing,uploading,verifying)`, `attempt_count:Count` | M42 | M42 | — | Retain proposal · `5.5:30` | `ix-build` | `ix://agent-ix/ix-build/E412` | M42 |
| E413 `artifact.expired` | Artifact retention clock | `artifact` | — | `output:ArtifactRef`, `retention_limit:Duration`, `deadline:DeadlineRef` | M42, M59 | M42 | — | Retain proposal · `5.5:31` | `ix-build` | `ix://agent-ix/ix-build/E413` | M42 |
| E414 `build.custody_disposition_recorded` | Authorized operator | `placement` | P? C? A? V | `placement:Placement`, `disposition:enum(ended,no_start)`, `host_cannot_execute_evidence:EvidenceRef[]` | M36, M37, M38, M39, M40, M41 | M36, M37, M38, M39, M41 | — | Retain proposal · `5.5:32` | `ix-build` | `ix://agent-ix/ix-build/E414` | M36 |

### Proposals from 5.6 review merge closure

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E420 `review.withdrawn` | Code lead through Board, or Board on cancellation of the subject | `review` | P? C? A? | `review:Review`, `cause:Reason`, `open_findings:Finding[]`, `carry_forward:FindingCarryForward[]` | M45, M46, M47 | M45, M46 | — | Retain withdrawal with finding carry-forward; distinct from E196 head invalidation · `5.6:17` | `ix-board` | `ix://agent-ix/ix-board/E420` | M45 |
| E421 `finding.acknowledged` | Code lead or coder through Board | `finding` | — | `finding:Finding`, `actor:Principal` | M46 | M46 | — | Retain proposal · `5.6:18` | `ix-board` | `ix://agent-ix/ix-board/E421` | M46 |
| E422 `merge.held` | Board merge controller | `repository_candidate` | C? | `candidate:RepositoryCandidate`, `unsatisfied_guards:GuardFinding[]`, `duty:Obligation`, `owner:Principal` | M06, M11, M43, M44, M47 | M47 | — | Retain proposal · `5.6:19` | `ix-board` | `ix://agent-ix/ix-board/E422` | M47 |
| E423 `merge.authorization_lapsed` | Board merge controller | `effect_intent` | C? A? I | `intent:EffectIntent`, `cause:enum(expired,evidence_changed,revoked)` | M31, M44, M47 | M47 | — | Retain proposal · `5.6:20` | `ix-board` | `ix://agent-ix/ix-board/E423` | M47 |
| E424 `merge.candidate_superseded` | Board merge controller after E187 | `repository_candidate` | C? | `candidate:RepositoryCandidate`, `old_head:GitCommit`, `new_head:GitCommit` | M06, M43, M44, M47 | M43, M44, M48 | M48 | Retain proposal · `5.6:21` | `ix-board` | `ix://agent-ix/ix-board/E424` | M47 |
| E425 `delivery.partial` | Board closure controller | `ticket` | C? | `ticket:Ticket`, `parts_delivered:DeliverableRef[]`, `parts_missing:MissingDeliverable[]` | M06, M11, M48 | M48 | — | Retain proposal · `5.6:22` | `ix-board` | `ix://agent-ix/ix-board/E425` | M48 |
| E426 `tracker.ticket_reopened` | Linear adapter | `ticket` | C? | `ticket:Ticket`, `revision:TrackerRevision`, `prior_status:TrackerState`, `current_status:TrackerState`, `actor:Principal` | M06, M48, M49 | M48, M49 | — | Retain proposal · `5.6:23` | `ix-board` | `ix://agent-ix/ix-board/E426` | M48 |
| E427 `assignment.released` | Board assignment authority | `assignment` | P? C? A | `assignment:Assignment`, `epoch:AssignmentEpoch`, `ticket:Ticket`, `retained_duties:OwnedObligation[]` | M06, M11, M12, M49 | M49 | — | Retain proposal · `5.6:24` | `ix-board` | `ix://agent-ix/ix-board/E427` | M49 |
| E428 `release.step_evaluated` | Board release controller | `assignment` | P? C? A? | `assignment:Assignment`, `step:ReleaseStepKind`, `evidence_snapshot:EvidenceSnapshot`, `result:Outcome` | M49 | M49 | — | Retain proposal · `5.6:25` | `ix-board` | `ix://agent-ix/ix-board/E428` | M49 |
| E429 `landing.dissolve_started` | Board landing controller | `landing_group` | P? | `group:LandingGroup`, `cause:Reason`, `landed_members:Case[]`, `returning_members:Case[]` | M43, M44, M47 | M44 | — | Retain dissolve initiation before E221 group outcome · `5.6:26` | `ix-board` | `ix://agent-ix/ix-board/E429` | M44 |

### Proposals from 5.7 evidence and processing

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E440 `cache.refresh_claimed` | Cache | `cache_key` | V | `key:CacheKey`, `owner_run:SourceRun`, `generation:ProviderGeneration`, `claim_expires_at:Instant` | M50, M51 | M51 | — | Retain proposal · `5.7:802` | `ix-board` | `ix://agent-ix/ix-board/E440` | M51 |
| E441 `cache.refresh_claim_ended` | Cache or claim clock | `cache_key` | V? | `key:CacheKey`, `claim:CacheRefreshClaim`, `outcome:enum(published,released,expired,superseded,wait_bound_reached)` | M50, M51 | M50, M51 | — | Retain proposal · `5.7:803` | `ix-board` | `ix://agent-ix/ix-board/E441` | M51 |
| E442 `quota.reservation_expired` | Quota gate | `quota_reservation` | — | `reservation:QuotaReservation`, `run:SourceRun`, `returned_cost:QuotaQuantity`, `deadline:DeadlineRef` | M50, M52, M53 | M53 | — | Retain proposal · `5.7:804` | `ix-board` | `ix://agent-ix/ix-board/E442` | M52/M53 |
| E443 `source.cursor_invalidated` | Cache migration or ingestion controller | `source_stream` | — | `stream:SourceStreamRef`, `scope:ScopeRef`, `cause:Reason` | M54, M55 | M54 | — | Retain proposal · `5.7:805` | `ix-board` | `ix://agent-ix/ix-board/E443` | M54 |
| E444 `journal.event_rejected` | Factory journal | `journal_ingress` | — | `source:SourceIdentity`, `raw_kind:EventKind`, `cause:enum(unknown_kind,producer_not_permitted,unknown_model_revision)` | M55, M32 | M55 | — | Retain proposal · `5.7:806` | `ix-board` | `ix://agent-ix/ix-board/E444` | M55 |
| E445 `journal.replay_requested` | Operator, qualification harness or Board start-up | `journal_replay` | — | `interval:ReplayInterval`, `pinned_model_revision:ModelRevision`, `purpose:ReplayPurpose` | M55, M76 | M55 | — | Retain proposal · `5.7:807` | `ix-board` | `ix://agent-ix/ix-board/E445` | M55 |
| E446 `observation.returned` | Observation store | `observation` | — | `observation:Observation`, `requester:Principal`, `joined_callers:Principal[]` | M56, M08 | M56 | — | Retain proposal · `5.7:808` | `ix-board` | `ix://agent-ix/ix-board/E446` | M56 |
| E447 `observation.failed` | Observation supervisor | `observation` | — | `observation:Observation`, `cause:Reason`, `collected:EvidenceRef[]` | M08, M56, M14 | M56 | — | Retain proposal · `5.7:809` | `ix-board` | `ix://agent-ix/ix-board/E447` | M56 |

### Proposals from 5.8 resource and host operation

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E460 `schedule.deferred` | Scheduler | `scheduled_job` | — | `job:ScheduledJob`, `period:TimeWindow`, `reason:Reason`, `retry_at:Instant?` | M57, M58 | M57 | — | Retain proposal · `5.8:13` | `dev-team` | `ix://agent-ix/dev-team/E460` | M57 cadence and job owners in participating repositories |
| E461 `schedule.control_changed` | Job owner | `scheduled_job` | — | `job:ScheduledJob`, `enabled:Bool`, `schedule_revision:Revision` | M57, M58 | M57 | — | Retain proposal · `5.8:14` | `dev-team` | `ix://agent-ix/dev-team/E461` | M57 cadence and job owners in participating repositories |
| E462 `schedule.run_lost` | Scheduler clock, with supervisor evidence | `schedule_run` | — | `job:ScheduledJob`, `run:ScheduleRun`, `last_evidence:EvidenceRef[]`, `worker_proven_gone:Truth`, `deadline:DeadlineRef` | M57, M58 | M57 | — | Retain proposal · `5.8:15` | `dev-team` | `ix://agent-ix/dev-team/E462` | M57 cadence and job owners in participating repositories |
| E463 `service.declared` | Service owner | `service` | — | `service:ServiceRef`, `host:HostRef`, `expected_identity:ServiceInstance`, `expected_binary:BinaryRef`, `expected_unit:UnitRef`, `health_check:CheckRef`, `owner:Principal` | M58 | M58 | — | Retain proposal · `5.8:16` | `dev-team` | `ix://agent-ix/dev-team/E463` | M58 participating service supervisors |
| E464 `service.health_observed` | The service's supervisor or its declared health check | `service_instance` | V? | `instance:ServiceInstance`, `status:enum(starting,healthy,degraded,unreachable,failed)`, `cause:Reason?`, `evidence:EvidenceRef[]` | M58, M57 | M58 | — | Retain proposal · `5.8:17` | `dev-team` | `ix://agent-ix/dev-team/E464` | M58 participating service supervisors |
| E465 `service.recovery_started` | Service owner or supervisor | `service_instance` | V? | `instance:ServiceInstance`, `action:ActionRecordRef`, `actor:Principal` | M58 | M58 | — | Retain proposal · `5.8:18` | `dev-team` | `ix://agent-ix/dev-team/E465` | M58 participating service supervisors |
| E466 `service.recovery_verified` | An observer independent of the actor that recovered it | `service_instance` | V? | `instance:ServiceInstance`, `service_contract_evidence:EvidenceRef[]` | M58 | M58 | — | Retain proposal · `5.8:19` | `dev-team` | `ix://agent-ix/dev-team/E466` | M58 participating service supervisors |
| E467 `service.stopped` | Authorized service owner | `service_instance` | V? | `instance:ServiceInstance`, `reason:Reason`, `custody_disposition:Disposition` | M58 | M58 | — | Retain proposal · `5.8:20` | `dev-team` | `ix://agent-ix/dev-team/E467` | M58 participating service supervisors |
| E468 `resource.release_requested` | Resource owner, prune job or disk-reserve rule | `resource` | V? | `resource:ResourceRef`, `requester:Principal`, `reason:Reason` | M59 | M59 | — | Retain proposal · `5.8:21` | `ix-build` | `ix://agent-ix/ix-build/E468` | M59 |
| E469 `resource.custody_check_started` | ix-build resource manager | `resource` | V? | `resource:ResourceRef`, `check_run:SourceRun` | M59 | M59 | — | Retain proposal · `5.8:22` | `ix-build` | `ix://agent-ix/ix-build/E469` | M59 |
| E470 `resource.custody_checked` | ix-build resource manager | `resource` | V? | `resource:ResourceRef`, `result:enum(no_live_user,live_user,unknown)`, `evidence:EvidenceRef[]` | M59 | M59 | — | Retain proposal · `5.8:23` | `ix-build` | `ix://agent-ix/ix-build/E470` | M59 |
| E471 `resource.protection_changed` | Recorded owner of the resource | `resource` | V? | `resource:ResourceRef`, `protected:Bool`, `purpose:Reason` | M59 | M59 | — | Retain proposal · `5.8:24` | `ix-build` | `ix://agent-ix/ix-build/E471` | M59 |
| E472 `resource.release_failed` | ix-build resource manager | `resource` | V? | `resource:ResourceRef`, `cause:Reason`, `disk_residue:ResourceRef[]` | M59 | M59 | — | Retain proposal · `5.8:25` | `ix-build` | `ix://agent-ix/ix-build/E472` | M59 |
| E473 `probe.planned` | Declared probe producer | `probe_batch` | — | `batch:ProbeBatch`, `inputs:ProbeInputRef[]`, `requested_measurements:MetricId[]` | M62 | M62 | — | Retain proposal · `5.8:26` | `ix-build` | `ix://agent-ix/ix-build/E473` | M62 |
| E474 `probe.cancelled` | Authorized requester | `probe_operation` | — | `subject:Choice(batch:ProbeBatch,publication:CachePublication)`, `reason:Reason` | M62 | M62 | — | Retain proposal · `5.8:27` | `ix-build` | `ix://agent-ix/ix-build/E474` | M62 |

### Proposals from 5.9 measurement and views

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E480 `forecast.item_ended` | Board outcome observer (factory fold) | `forecast` | — | `forecast:Forecast`, `item:ForecastItemRef`, `final_state:StateId`, `finished_at:Instant` | M63, M64 | M63 | — | Retain proposal · `5.9:20` | `ix-board` | `ix://agent-ix/ix-board/E480` | M63 |
| E481 `forecast.horizon_elapsed` | Board forecast clock | `forecast` | — | `forecast:Forecast`, `horizon:TimeWindow`, `items_not_ended:ForecastItemRef[]`, `deadline:DeadlineRef` | M63, M64, M66 | M63 | — | Retain proposal · `5.9:21` | `ix-board` | `ix://agent-ix/ix-board/E481` | M63 |
| E482 `measurement.period_closed` | Measurement producer | `measurement_series` | — | `series:SeriesRef`, `period:TimeWindow`, `coverage:enum(complete,partial)`, `sample_count:Count` | M64 | M64 | — | Retain proposal · `5.9:22` | `dev-team` | `ix://agent-ix/dev-team/E482` | M64 participating measurement producers, including M62 |
| E483 `measurement.publication_started` | Publisher | `measurement_series` | — | `series:SeriesRef`, `period:TimeWindow`, `target:PublicationTarget`, `attempt:AttemptRef` | M64 | M64 | — | Retain proposal · `5.9:23` | `dev-team` | `ix://agent-ix/dev-team/E483` | M64 participating measurement producers, including M62 |
| E484 `measurement.publication_failed` | Publisher | `measurement_series` | — | `series:SeriesRef`, `period:TimeWindow`, `attempt:AttemptRef`, `cause:Reason`, `certainty:enum(certain,uncertain)` | M64 | M64 | — | Retain proposal · `5.9:24` | `dev-team` | `ix://agent-ix/dev-team/E484` | M64 participating measurement producers, including M62 |
| E485 `view.scope_requested` | Operator client | `view_session` | — | `view_session:ViewSession`, `requested_identity:Choice(program:Program,initiative:InitiativeRef,project:ProjectRef,ticket:Ticket)`, `source:SelectionSource` | M65 | M65 | — | Retain proposal · `5.9:25` | `dev-team` | `ix://agent-ix/dev-team/E485` | M65 participating operator clients |
| E486 `view.reading_aged` | View clock | `view_session` | — | `view_session:ViewSession`, `reading:Observation`, `age:Duration`, `freshness_limit:Duration`, `deadline:DeadlineRef` | M65 | M65 | — | Retain proposal · `5.9:26` | `dev-team` | `ix://agent-ix/dev-team/E486` | M65 participating operator clients |
| E487 `view.session_expired` | View clock | `view_session` | — | `view_session:ViewSession`, `last_client_contact_at:Instant`, `deadline:DeadlineRef` | M65 | M65 | — | Retain proposal · `5.9:27` | `dev-team` | `ix://agent-ix/dev-team/E487` | M65 participating operator clients |
| E488 `improvement.window_elapsed` | Board analysis clock | `improvement` | — | `intervention:Improvement`, `window:TimeWindow`, `samples_seen:Count`, `deadline:DeadlineRef` | M66, M68 | M66 | — | Retain proposal · `5.9:28` | `ix-board` | `ix://agent-ix/ix-board/E488` | M66 |
| E489 `assessment.evidence_sealed` | Assigned assessor through Board | `assessment` | — | `assessment:Assessment`, `evidence_cut:EvidenceSnapshot`, `coverage:Coverage`, `stated_gaps:Reason[]` | M67 | M67 | — | Retain proposal · `5.9:29` | `dev-team` | `ix://agent-ix/dev-team/E489` | M67 |
| E490 `assessment.reviewed` | Independent reviewer for `accepted` or `changes_requested`; assessment controller for `not_required` under D-108 | `assessment` | — | `assessment:Assessment`, `draft_revision:Revision`, `result:enum(accepted,changes_requested,not_required)`, `exemption:ReviewExemption?` | M67 | M67 | — | Retain the proposal and make exempt-kind disposition explicit. The controller has no reviewer authority · `5.9:30` | `dev-team` | `ix://agent-ix/dev-team/E490` | M67 |
| E491 `assessment.actions_recorded` | Assessment owner | `assessment` | — | `assessment:Assessment`, `finding_actions:FindingAction[]` | M67, M68 | M67 | — | Preserve original order and one attributable outcome for each finding. This record cannot publish a downstream M66 improvement or settle an M68 obligation · `5.9:31` | `dev-team` | `ix://agent-ix/dev-team/E491` | M67 |
| E492 `obligation.returned` | Authorized receiver | `obligation` | P? | `duty_instance:Obligation`, `rejected_artifact:ArtifactRef`, `reason:Reason` | M68 | M68 | — | Retain proposal · `5.9:32` | `ix-board` | `ix://agent-ix/ix-board/E492` | M68 |
| E493 `obligation.wait_changed` | Duty owner through Runtime | `obligation` | P? | `duty_instance:Obligation`, `wait_id:Wait`, `action:enum(entered,left)` | M68 | M68 | — | Retain proposal · `5.9:33` | `ix-runtime` | `ix://agent-ix/ix-runtime/E493` | M24 registration, M68 duty projection |
| E494 `obligation.closed` | Board schedule controller | `obligation` | P? | `duty_instance:Obligation`, `outcome:enum(done,done_late,lapsed)`, `evidence:EvidenceRef[]` | M68, M07 | M68 | — | Retain closure outcome; trace lapsed closure to E495 · `5.9:34` | `ix-board` | `ix://agent-ix/ix-board/E494` | M68 |
| E495 `obligation.lapsed` | Board schedule controller | `obligation` | P? | `duty_instance:Obligation`, `replacing_instance:Obligation` | M68, M14 | M68 | — | Retain supersession proof; do not manufacture a second E494 · `5.9:35` | `ix-board` | `ix://agent-ix/ix-board/E495` | M68 |

### Proposals from 5.10 supporting workflows and qualification

| Kind | Source producer | Subject | Context | Logical fields | Listed | Rows | Review additions | Disposition and source | Owner repository | Event SemanticId | Emitting authority / machine |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E500 `intake.triaged` | Planner or tooling lead | `work_request` | — | `request:WorkRequest`, `classification:enum(real,fold,duplicate,cancel)`, `searches:SourceRun[]` | M69, M01 | M69 | — | Retain advisory classification; M01 consumption needs intake owner approval · `5.10:1101` | `ix-board` | `ix://agent-ix/ix-board/E500` | M01/M69 intake controller |
| E501 `assurance.depth_disputed` | Authorized reviewer | `assurance_plan` | — | `plan:AssurancePlan`, `objection:Reason` | M70 | M70 | — | Retain proposal · `5.10:1102` | `quoin` | `ix://agent-ix/quoin/E501` | M70 |
| E502 `workflow.held` | Invoking controller or authorized person | `workflow_run` | P? | `run:WorkflowRun`, `cause:Reason`, `resume_condition:TriggerRef` | M71 | M71 | — | Retain proposal · `5.10:1103` | `ix-flow` | `ix://agent-ix/ix-flow/E502` | M71/M72 |
| E503 `workflow.resumed` | Same authority | `workflow_run` | P? | `run:WorkflowRun`, `cleared_cause:Reason` | M71 | M71 | — | Retain proposal · `5.10:1104` | `ix-flow` | `ix://agent-ix/ix-flow/E503` | M71/M72 |
| E504 `workflow.cancelled` | Invoking controller or authorized person | `workflow_run` | P? | `run:WorkflowRun`, `reason:Reason` | M71, M72 | M71, M72 | — | Retain proposal · `5.10:1105` | `ix-flow` | `ix://agent-ix/ix-flow/E504` | M71/M72 |
| E505 `phase.advance_requested` | Agent, person or service | `workflow_run` | P? | `run:WorkflowRun`, `target_phase:PhaseId`, `expected_revision:Revision` | M71, M72 | M71, M72 | — | Retain proposal · `5.10:1106` | `ix-flow` | `ix://agent-ix/ix-flow/E505` | M71/M72 |
| E506 `gate.presented` | ix-flow or host | `workflow_gate` | — | `gate:WorkflowGate`, `token_reference:GateTokenRef`, `required_actor:Principal` | M72 | M72 | — | Retain proposal · `5.10:1107` | `ix-flow` | `ix://agent-ix/ix-flow/E506` | M71/M72 |
| E507 `gate.expired` | ix-flow clock | `workflow_gate` | — | `gate:WorkflowGate`, `declared_expiry:Instant`, `deadline:DeadlineRef` | M71, M72 | M71, M72 | — | Retain proposal · `5.10:1108` | `ix-flow` | `ix://agent-ix/ix-flow/E507` | M71/M72 |
| E508 `release.opened` | Coordinator | `release` | P? | `subject:Choice(project:ProjectRef,ticket:Ticket)`, `reason_class:ReleaseReason`, `repositories:RepositoryRef[]`, `release_lane:LaneAddress` | M74 | M74 | — | Retain proposal · `5.10:1109` | `ix-board` | `ix://agent-ix/ix-board/E508` | M74 |
| E509 `release.held` | Assessment authority or release controller | `release` | P? | `release:Release`, `cause:Reason`, `resume_condition:TriggerRef` | M74 | M74 | — | Retain proposal · `5.10:1110` | `ix-board` | `ix://agent-ix/ix-board/E509` | M74 |
| E510 `release.withdrawn` | Coordinator or owner | `release` | P? | `release:Release`, `reason:Reason` | M74 | M74 | — | Retain proposal · `5.10:1111` | `ix-board` | `ix://agent-ix/ix-board/E510` | M74 |
| E511 `qualification.started` | Assurance harness | `qualification_run` | — | `run:QualificationRun`, `case_count:Count` | M76 | M76 | — | Retain proposal · `5.10:1112` | `dev-team` | `ix://agent-ix/dev-team/E511` | M76 participating qualification harnesses |
| E512 `qualification.abandoned` | Harness supervisor clock | `qualification_run` | — | `run:QualificationRun`, `cause:Reason`, `deadline:DeadlineRef` | M76 | M76 | — | Retain proposal · `5.10:1113` | `dev-team` | `ix://agent-ix/dev-team/E512` | M76 participating qualification harnesses |

## Type bindings

### FR-020 identity aliases

The table spells common identity aliases as they appear in the payload columns. Issuers and additional coordinates are inherited from FR-020. A subject name shared with a registry kind uses the same identity contract.

| Draft type | FR-020 identity kind |
|---|---|
| `Program` | `program` |
| `Plan` | `plan` |
| `Ticket` | `ticket` |
| `Case` | `case` |
| `Approval` | `approval` |
| `Assignment` | `assignment` |
| `LaneAddress` | `lane_address` |
| `NativeSession` | `native_session` |
| `RoleAssignment` | `role_assignment` |
| `ChildReservation` | `child_reservation` |
| `Message` | `message` |
| `DeliveryAttempt` | `delivery_attempt` |
| `Handoff` | `handoff` |
| `Wait` | `wait` |
| `WakeClaim` | `wake_claim` |
| `BuildRequest` | `build_request` |
| `Placement` | `placement` |
| `AdmissionLease` | `admission_lease` |
| `ExecutionAttempt` | `execution_attempt` |
| `Worktree` | `worktree` |
| `RepositoryCandidate` | `repository_candidate` |
| `Review` | `review` |
| `Finding` | `finding` |
| `Batch` | `batch` |
| `LandingGroup` | `landing_group` |
| `EffectIntent` | `effect_intent` |
| `ProviderReceipt` | `provider_receipt` |
| `Observation` | `observation` |
| `Obligation` | `obligation` |
| `ActionClaim` | `action_claim` |
| `Escalation` | `escalation` |
| `EventRef` | `event` |
| `SourceRun` | `source_run` |
| `ModelRevision` | `model_revision` |

### Defined logical values

| Kind | Draft type | Binding and wire obligations |
|---|---|---|
| Composite field values | `WakeClaimDeadlineBinding` | Exact wait and claim, original delivery key, E125 occurrence target generation and immutable registration revision. E138 must match the P1 instance keyed to E125. E368 supplies independent non-submission proof and repeats the exact wake binding. Its route attempt must match the committed earlier reservation. |
| Composite field values | `WakeDeadlineBinding` | Exact wait, claim, original delivery key, E376 occurrence and original provider receipt. Its E138 deadline points to the P19 instance armed by that receipt. Wake tenant, case revision, epoch and target generation match the verified original attempt. |
| Composite field values | `WakeProviderProofBinding` | Original issuer-qualified E376 occurrence, `provider_operation`, `delivery_key` and exact provider evidence reference. The provider's current, authoritative disposition supplies final no-effect or the guarantee for the same-key replay. Relay verifies the source and joins the original custody before classifying a P19 branch. |
| Composite field values | `ManagedAssignmentScope` | Board-issued assignment identity and immutable revision with assignment epoch, exact case identity and revision, and the assignment's declared role definition and task-kind SemanticIds with their immutable revisions. The case belongs to that task kind. Role and task-kind references are open declared data. Adding a role or task kind does not change the machine or its payload shape. |
| Composite field values | `ManagedScopeGap` | A named unavailable proof: `assignment_binding_unavailable`, `role_definition_unavailable`, `task_kind_definition_unavailable`, `case_task_kind_unavailable` or `current_authority_unavailable`. It records a hold without asserting a proved mismatch. |
| Composite field values | `WakeCustodyBinding` | Exact committed wait, claim, original key and recorded attempt disposition. Carries the originally accepted E376 receipt when present. The immutable receipt retains its original generation even when a successor becomes the authorized reconciler. |
| Composite field values | `WakeDeliveryReceipt` | Provider receipt identity `(provider_receipt, issuer, issued_id)`, exact `provider_operation` and original `observed_generation`. The wait and claim use their FR-020 identity triples. The outer delivery key is the original nonempty string from E125. Verify receipt equality and issuer authority at the custody commit. |
| Composite field values | `ReviewExemption` | Nonempty `assessment_kind`, `policy_rule`, `policy_revision` and `draft_revision`. The inner draft revision matches the enclosing event and the named immutable policy revision declares an exemption for that assessment kind. |
| Composite field values | `VerifiedDuplicateTarget` | The exact existing resolved work identity and the original independent resolver evidence that binds it to the proposed request. |
| Authority and observation | `AuthorityRef` | origin evidence record within issuer scope. |
| Authority and observation | `EvidenceRef` | attributable immutable evidence record with kind, issuer, subject and revision. |
| Authority and observation | `EvidenceSnapshot` | ordered evidence references and exact observed cutoff. |
| Authority and observation | `DecisionRef` | recorded decision with case revision, selected answer and applicable evidence. |
| Authority and observation | `GuardFinding` | guard ID, true/false/unknown result, source and typed reason. |
| Authority and observation | `FactKey` | source scope plus field or projection selector. |
| Authority and observation | `FactValue` | tagged value admitted by the fact schema, including explicit unknown where declared. |
| Authority and observation | `Coverage` | disjoint verified present, missing, stale and excluded slices over the requested scope. |
| Authority and observation | `Freshness` | observed time, limit, clock and coverage state. |
| Authority and observation | `SourceIdentity` | typed provider or adapter identity and declared scope. |
| Authority and observation | `Outcome` | owning record's discriminated accepted, refused, incomplete or uncertain disposition, with evidence binding. |
| Authority and observation | `Disposition` | owning subject's typed state change or custody outcome. |
| Authority and observation | `SelectionResult` | enum(move,terminal,waiting,blocked,unknown,ambiguous,no_applicable_transition). |
| Authority and observation | `StopDisposition` | The M30 disposition enum: `AllowComplete`, `AllowWait`, `AllowHandoff`, `AllowException`, `Continue`, `CannotDecide`, `Refused`, `Escalated`. A case being blocked is an input to the decision and has no distinct Stop disposition. |
| Composite field values | `StopCaseBinding` | Exact case and revision plus either terminal evidence, verified handoff and adopter, verified wait and its trigger/resume owner/expiry, or an outstanding duty naming its ticket and responsible owner. |
| Authority and observation | `ProofKind` | declared required source proof kind with authority name. |
| Authority and observation | `TriggerRef` | event kind and matching exact subject or provider request, with condition/reference. |
| Authority and observation | `FailureBoundary` | declared stage at which the verified attempt became uncertain. |
| Authority and observation | `Reason` | versioned reason code and optional redacted context. |
| Time, revisions and cardinality | `Instant` | clock domain, declared epoch and nonnegative ticks. |
| Time, revisions and cardinality | `Duration` | nonnegative amount, unit and applicable clock domain. |
| Time, revisions and cardinality | `TimeWindow` | ordered opening and closing Instant in one declared clock domain. |
| Time, revisions and cardinality | `DeadlineRef` | issuing clock, clock instance and subject revision or generation, due time and original trigger. |
| Time, revisions and cardinality | `Count` | nonnegative count. |
| Time, revisions and cardinality | `Bytes` | nonnegative byte count. |
| Time, revisions and cardinality | `Ordinal` | nonnegative sequence number scoped to subject. |
| Time, revisions and cardinality | `Bool` | true or false. |
| Time, revisions and cardinality | `Truth` | true, false or unknown. |
| Time, revisions and cardinality | `Unit` | empty tagged-variant data. |
| Time, revisions and cardinality | `Revision` | issuer and exact identified immutable subject revision. |
| Time, revisions and cardinality | `ProgramRevision` | revision of Program. |
| Time, revisions and cardinality | `PlanRevision` | revision of Plan. |
| Time, revisions and cardinality | `CaseRevision` | revision of Case. |
| Time, revisions and cardinality | `SpecRevision` | revision of SpecRef. |
| Time, revisions and cardinality | `SourceRevision` | revision of provider source subject. |
| Time, revisions and cardinality | `TrackerRevision` | revision of Ticket. |
| Time, revisions and cardinality | `AssignmentEpoch` | issuer, Assignment and epoch. |
| Time, revisions and cardinality | `SessionGeneration` | issuer, NativeSession and generation. |
| Time, revisions and cardinality | `PlacementGeneration` | issuer, Placement and generation. |
| Time, revisions and cardinality | `ProviderGeneration` | issuer, provider subject and generation. |
| Time, revisions and cardinality | `Watermark` | stream identity, coverage interval and cursor position. |
| Time, revisions and cardinality | `Version` | exact declared producer contract version. |
| Composite field values | `CaseBinding` | program and case revision with assigned ticket, AssignmentEpoch, requester and declared operation binding. |
| Composite field values | `RecipientBinding` | lane address, native session and generation, provider identity and current registration lease. |
| Composite field values | `ScopeRef` | tagged program, initiative, project, ticket or owning machine scope with issuer and revision. |
| Composite field values | `ProcessExit` | tagged exited or signalled result with exact exit code or signal and termination proof reference. |
| Composite field values | `BuildOutcome` | the M36 request outcome for the exact attempt or verified nonexecution, preserving interrupted and unresolved custody separately. |
| Composite field values | `ReviewMethod` | versioned approved method identifier. |
| Composite field values | `MemberOutcome` | exact member subject and typed outcome, with evidence reference. |
| Composite field values | `MissingDeliverable` | exact missing deliverable, owner and reason. |
| Composite field values | `OwnedObligation` | exact duty identity and owner. |
| Composite field values | `FindingAction` | exact finding and either a named action plus owner or a no-action reason. |
| Composite field values | `FindingCarryForward` | original finding and successor review or stated disposition. |
| Composite field values | `ResourceDisposition` | exact resource, observed disposition and authority evidence. |
| Composite field values | `ResourceQuantity` | resource kind, nonnegative amount and unit. |
| Composite field values | `ResourceMeasurement` | resource quantity, time, originating authority and coverage reference. |
| Composite field values | `QuotaQuantity` | quota pool/dimension, nonnegative amount and unit. |
| Composite field values | `WatcherStepResult` | declared step identity, outcome done/partial/failed/skipped, duration and cause when partial or failed. |
| Composite field values | `InterviewAnswer` | question identity, declared answer variant, producer and scope. |
| Composite field values | `ReplayInterval` | journal source and inclusive sequence bounds or explicit interval keys. |
| Composite field values | `NativeLocation` | host and verified native workspace/pane or sandbox coordinates. |
| Composite field values | `GitCommit` | repository identity, declared object format and exact commit. |
| Composite field values | `GitRef` | repository identity and exact ref name. |
| Composite field values | `DigestRef` | algorithm identifier, digest and exact bytes or record it covers. |
| Composite field values | `IdempotencyKey` | nonempty key scoped to issuer, operation and owning request. |
| Composite field values | `EventKind` | one registered event kind at a pinned catalogue revision. |
| Composite field values | `MachineId` | one of M01–M76. |
| Composite field values | `TransitionId` | owning machine revision and exact transition row. |
| Composite field values | `StateId` | owning machine revision and exact state. |
| Composite field values | `Role` | declared factory role in the applicable role definition. |
| Composite field values | `ArtifactLocation` | scoped provider and opaque artifact reference. |
| Composite field values | `CursorValue` | opaque exact provider cursor with issuing scope and enumeration. |

### Values and references owned by other declarations

The remaining names identify exact versioned producer-owned enum codes or references to immutable repository or provider records. The owning repository must register each named schema, issuer and version before a payload can validate. This draft does not create additional universal identity issuers. Protected moves require the authenticated bound record, never free text, an unscoped name or an inferred ID.

| Field type form | Semantics | Draft types |
|---|---|---|
| Owner enum/value | Versioned value from the owning machine's closed vocabulary or value declaration | `ActionKind`, `AllocationMode`, `CallerClass`, `DecisionLayer`, `DialogKind`, `DivergenceKind`, `ExecutionMode`, `FindingDisposition`, `FindingSeverity`, `GateResponse`, `GrantKind`, `HostStatus`, `LaunchStage`, `MessageIntent`, `PhaseId`, `PublicationTarget`, `QuotaDimension`, `RelationshipKind`, `RelayRecordKind`, `ReleaseReason`, `ReleaseStepKind`, `ReplayPurpose`, `ResourceKind`, `ResourceLimitKind`, `RiskClass`, `RouteId`, `ScopeRadius`, `ScopeResolution`, `SelectionSource`, `SessionStage`, `SourceFailureKind`, `TrackerState`, `ValidationResult`, `ViewKind`, `WaitCause`, `WatcherStepKind`, `WorkflowItemKind` |
| Owner record reference | Issuer, record kind, record ID and exact revision or generation where defined, resolved against the event producer's declared source contract | `ActionRecordRef`, `ArtifactRef`, `Assessment`, `AssignmentProposal`, `AssignmentReservation`, `AssurancePlan`, `AttemptRef`, `BinaryRef`, `BudgetRef`, `CacheKey`, `CachePublication`, `CacheRefreshClaim`, `CapabilityRef`, `CapacityCampaign`, `CatalogueEntry`, `CheckRef`, `ClarificationAnswer`, `ClarificationQuestion`, `CommandRef`, `ContainmentRef`, `CoordinatorPass`, `CustodyRef`, `DecisionAnswer`, `DecisionOption`, `DecisionOptionRef`, `DeliverableRef`, `DeliveryLease`, `DeliveryReservation`, `DependencyGraphRef`, `DependencyRef`, `DirectoryLease`, `DirectoryLookupRef`, `DirectoryPublication`, `DispatchTokenRef`, `DivergenceRef`, `EffectReservation`, `ExecutionGrant`, `FenceRef`, `FixtureSetRef`, `Forecast`, `ForecastItemRef`, `ForecastOutcome`, `ForecastValue`, `GateTokenRef`, `GrantClaimRef`, `GrantRequest`, `HoldRef`, `HomeRef`, `HostRef`, `HostedGate`, `HypothesisRef`, `Improvement`, `InitiativeRef`, `InventoryRef`, `LaneObservation`, `MandateRef`, `MeasurementRef`, `MeasurementTarget`, `MessageDraft`, `MessageRequest`, `MetricId`, `NativeTurnRef`, `OperationRef`, `PageRef`, `PathRef`, `PlacementReservation`, `PlanItemRef`, `PlanLayer`, `PolicyRef`, `Principal`, `ProbeBatch`, `ProbeInputRef`, `ProcessGroupRef`, `ProcessRef`, `ProgressObservation`, `ProjectRef`, `ProjectionRef`, `ProviderBinding`, `PublicationRef`, `Publisher`, `QualificationCaseRef`, `QualificationLimit`, `QualificationRun`, `QuestionRef`, `QueueRef`, `QuotaPool`, `QuotaReservation`, `RegistrationClaim`, `RegistrationLease`, `RelayEntryRef`, `Release`, `RepositoryRef`, `RequirementRef`, `ResourceRef`, `RoleLaunch`, `RosterRef`, `RuleRef`, `SandboxExecution`, `ScheduleClaimRef`, `ScheduleRef`, `ScheduleRun`, `ScheduledJob`, `Seat`, `SeriesRef`, `ServiceInstance`, `ServiceRef`, `SourceEntityRef`, `SourceOperation`, `SourceStreamRef`, `SpecRef`, `SubjectRef`, `TenantRef`, `TestRef`, `ToolCallRef`, `TopologyRef`, `UnitRef`, `VerificationContract`, `ViewSession`, `WaitConstraint`, `WatcherCycle`, `WorkRequest`, `WorkflowDefinition`, `WorkflowGate`, `WorkflowItem`, `WorkflowRun` |

The activation dependency is the exact contract or codec of each owning machine. The catalogue makes the field choice and presence visible. Approval requires that each referenced type resolve with the correct issuer, closed discriminator and expected multiplicity. Unresolved owner codecs remain open acceptance findings.


## Unnumbered transition inputs

The following audit includes every extracted transition row whose event cell has no numbered reference. The dispositions are routing decisions for the owning machine's review. A textual association here grants no new input kind. Some cells express a state predicate, command or transition implementation step.

The same review must distinguish numbered causal mentions from direct subscriptions. For example, M24-T09 consumes E124 or an exact provider-verified trigger, while a mention of E165 inside an explanation of causation does not grant unrestricted build-result consumption.

| Draft row and source | Declared trigger text | Required reconciliation |
|---|---|---|
| `M02-T14` | review due clock | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M04-T12` | hold due clock | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M05-T11` | claim clock | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M06-T32` | closure due clock | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M06-T37` | block due clock | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M06-T43` | decision due clock | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M07-T04` | `begin` command | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M07-T07` | `register_wait` command | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M07-T12` | `settle` command | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M08-T04` | deadline elapsed before start | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M08-T12` | deadline elapsed | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M08-T13` | collector ended without sealing (crash, kill) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M08-T14` | later check of the same program completes | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M09-T10` | drain deadline elapsed | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M09-T12` | `retire` command | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M12-T06` | ledger write fails or is uncertain | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M12-T16` | adoption command | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M12-T18` | first member fails its start guard | Potential local decision or effect condition. Consume the recorded cause or committed evidence. A standalone input event requires an owner and schema. |
| `M12-T20` | append request | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M12-T26` | fencing or custody cannot be proven | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M12-T33` | a second current epoch for the same ticket is found | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M13-T02` | same | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M13-T03` | same | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M14-T05` | claim request | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M14-T06` | claim request | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M14-T07` | claim request | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M15-T13` | lookup | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M15-T14` | lookup | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M15-T15` | lookup | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M15-T16` | lookup | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M15-T17` | lookup, then T07 | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M15-T18` | lookup with an address that is not exactly `server:workspace:tab` | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M16-T13` | P17 elapsed | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M16-T15` | successor registration reaches Live | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M17-T09` | grant or assignment check fails | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M17-T10` | grant or assignment evidence unknown | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M17-T12` | store failure before commit | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M17-T14` | broadcast request | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M18-T26` | (same step as T18 or T22) route contract ends at acceptance | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M18-T27` | route contract requires consumption | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M18-T34` | (same step) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M18-T38` | reader could not print | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M18-T42` | original sender unregistered; or source without original ID | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M19-T02` | destination not ready | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M19-T05` | preparation succeeds | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M19-T21` | contract ends at acceptance | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M19-T22` | contract requires consumption | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M19-T28` | event for a different attempt ID | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M20-T14` | evidence becomes readable: current | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M20-T18` | any repeated event | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M20-T20` | (none) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M21-T10` | adoption commit refused (case revision moved) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M22-T09` | successor lost before forward | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M22-T11` | sender cannot be notified (sender unregistered) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M23-T09` | answer undelivered (dead letter of the answer message) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M24-T04` | registration write refused or unknown | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M24-T06` | the provider reports the named request does not exist | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M24-T16` | P19 elapsed, attempts below P3 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M24-T17` | P19 elapsed, attempts = P3 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M24-T22` | lease ended with no renewal | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M26-T33` | clock K26-4 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M28-T23` | clock K28-4 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M29-T20` | last required receipt of the move | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M29-T21` | clock K29-1 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M29-T24` | commit refused (revision moved) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M30-T03` | identity facts read | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M30-T04` | identity facts read | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M30-T05` | identity facts read | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M30-T08` | clock K30-1 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M31-T06` | clock K31-1 (intent expiry) | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M31-T09` | clock K31-2 (reservation expiry) | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M31-T18` | readback shows a different result than intended | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M31-T20` | commit refused (case revision moved, or the move is no longer legal) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M32-T02` | the same observation again (same occurrence id) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M32-T12` | clock K32-1 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M33-T19` | clock K33-3 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M34-T10` | clock K34-1 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M34-T24` | clock K34-2 | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M35-T27` | any of G35-12 to G35-14 unknown | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M35-T28` | cleanup clock expiry | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M35-T32` | duplicate event ID | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M35-T33` | stale case revision or binding generation; wrong actor; no row | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M35-T34` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M36-T04` | G36-1, G36-2 or G36-3 false | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M36-T05` | acceptance clock expiry (queue unreachable) | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M36-T11` | queue establishes that no declared host can ever take it | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M36-T27` | queue restart | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M36-T28` | guard evidence unknown | Potential local decision or effect condition. Consume the recorded cause or committed evidence. A standalone input event requires an owner and schema. |
| `M36-T29` | duplicate event ID | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M36-T30` | stale placement generation; wrong actor; no row | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M36-T31` | any event, including a late exit or a late heartbeat | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M37-T04` | queue selection over live quotes | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M37-T06` | claim with G37-2, G37-6 or G37-7 false or unknown | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M37-T25` | suspect clock expiry | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M37-T30` | fence clock expiry | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M37-T32` | queue restart | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M37-T35` | duplicate event ID | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M37-T36` | stale generation; second claim for a claimed generation; wrong actor; no row | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M37-T37` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M38-A04` | decision clock expiry | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M38-A08` | every placement of this generation is Released | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M38-A09` | stop requested with no custody | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M38-A10` | stop or restart requested while custody is held | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M38-A18` | duplicate event ID | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M38-P05` | lease renewal due | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M38-P08` | queue unreachable past the agent's fence clock | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M38-P09` | queue unreachable past the agent's fence clock | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M38-P14` | agent process restarts | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M38-P15` | duplicate event ID; stale generation; wrong actor; no row | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M39-T02` | the same, G39-1 false | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M39-T09` | grant clock expiry (the worker did not take the grant) | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M39-T20` | a second grant for a request that holds one | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M39-T21` | guard evidence unknown (measurement old, policy unreadable) | Potential local decision or effect condition. Consume the recorded cause or committed evidence. A standalone input event requires an owner and schema. |
| `M39-T22` | duplicate event ID; stale placement; wrong actor; no row | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M39-T23` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M40-T21` | executor or supervisor restarts with the answer lost | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M40-T22` | a preparation step fails | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M40-T23` | preparation clock expiry | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M40-T25` | guard evidence unknown | Potential local decision or effect condition. Consume the recorded cause or committed evidence. A standalone input event requires an owner and schema. |
| `M40-T26` | duplicate event ID; stale generation; wrong actor; no row | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M40-T27` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M41-T05` | the launch fails before any process exists | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M41-T09` | stop-grace clock expiry | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M41-T12` | G41-5 false: a process of the group is still alive | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M41-T20` | recovery clock expiry | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M41-T21` | drain clock expiry | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M41-T22` | a second stop request | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M41-T23` | guard evidence unknown (process identity unreadable) | Potential local decision or effect condition. Consume the recorded cause or committed evidence. A standalone input event requires an owner and schema. |
| `M41-T24` | duplicate event ID; stale attempt; wrong actor; no row | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M41-T25` | any event, including a late exit code | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M42-T06` | the declared output is absent | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M42-T08` | transfer error, attempts remain | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M42-T11` | integrity check fails | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M42-T13` | retrieval with G42-6 false | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M42-T19` | guard evidence unknown | Potential local decision or effect condition. Consume the recorded cause or committed evidence. A standalone input event requires an owner and schema. |
| `M42-T20` | duplicate event ID; stale attempt; wrong actor; no row | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M42-T21` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M43-T35` | duplicate event id | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M43-T36` | any event with an old batch or membership revision | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M43-T37` | any listed event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M43-T38` | event not listed for the state | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M44-T26` | duplicate event id | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M44-T27` | event with an old group revision | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M44-T28` | listed event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M44-T29` | event not listed for the state | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M45-T28` | duplicate event id | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M45-T29` | event with an old review revision or reviewer generation | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M45-T30` | listed event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M45-T31` | event not listed for the state | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M46-T21` | duplicate event id | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M46-T22` | event with an old finding revision | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M46-T23` | listed event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M46-T24` | event not listed for the state | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M47-T27` | duplicate event id | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M47-T28` | event with an old candidate revision or session generation | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M47-T29` | event not listed for the state | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M48-T29` | duplicate event id | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M48-T30` | event with an old ticket or case revision | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M48-T31` | listed event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M48-T32` | event not listed for the state | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M49-T12` | same | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M49-T23` | duplicate event id | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M49-T24` | event with an old assignment epoch | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M49-T25` | listed event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M49-T26` | event not listed for the state | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M50-T10` | (internal, same step) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M53-T15` | process crash between reservation and dispatch, found at next start | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M53-T16` | process crash after dispatch, found at next start | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M55-T01` | any catalogue event or provider record arriving from the stream's source adapter | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M55-T02` | batch read | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M55-T04` | (per event) | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M55-T07` | (per event) | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M55-T08` | (per event) | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M55-T10` | append transaction failed | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M55-T11` | (per appended event) | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M55-T12` | (per appended event) | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M55-T14` | process interrupted | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M55-T15` | repair read started (M54-T13 or T14) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M55-T22` | stream retired (source removed from the program) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M56-T14` | requester process ended | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M58-T18` | reachability bound elapsed, nothing new | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M58-T31` | any event for this instance | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M59-T26` | repeated event, same event ID | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M59-T27` | event carrying an older request or execution identity | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M59-T28` | any | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M60-T11` | persisted record unreadable after a restart | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M61-T10` | attach bound elapsed with no start, supervisor reports no process | Clock input. Bind the owner's clock, deadline and current generation. A named expiry event or exact existing event mapping is still required. |
| `M61-T33` | repeated event, same event ID; or event for an older placement generation | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M61-T34` | any | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M62-T26` | repeated event, same event ID; or event for another batch or key | Recovery, replay or deduplication input. Bind the original attributable event and attempt. Define a separate recovery event only if the owner establishes a new fact. |
| `M62-T27` | any | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M63-T14` | any event already processed | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M64-T05` | same four | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M64-T06` | same four | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M64-T23` | any sample or publication event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M64-T24` | any event already processed | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M65-T13` | any result | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M65-T20` | any event already processed | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M65-T21` | any | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M66-T19` | any event already processed | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M67-T21` | any event already processed | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M67-T22` | any | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M68-T27` | any event already processed | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M68-T28` | any | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M69-T24` | repeat of an already processed event id | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M69-T25` | any event with a stale request revision | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M69-T26` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M70-T23` | repeat of a processed event id, or stale plan revision | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M70-T24` | any event except T21 | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M71-T22` | concurrent command with the same expected run revision | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M71-T23` | engine interrupted before the commit | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M71-T24` | repeat of a logged event id | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M71-T25` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M72-T05` | any of the T03 events | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M72-T17` | repeat of a logged event id | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M73-T21` | repeat of a processed event id, or stale record revision | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M73-T22` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M74-T28` | repeat of a processed event id, or stale release revision | Candidate authenticated command or control input. Bind the issuer and scope, then select an existing request kind or declare the missing kind. |
| `M74-T29` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M75-T16` | an event that fails G1 (sequence gap or repeat) | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M75-T17` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M75-T18` | a phase code outside 0 to 7 read from storage | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M76-T18` | repeat of a processed event id, or stale run revision | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |
| `M76-T19` | any event | Potential provider evidence or internal transition. The owning machine needs to name the immutable producer fact or classify it as an internal step. |

## Unnumbered output cells

| Draft row | Declared output | Reconciliation |
|---|---|---|
| `M17-T14` | per instance | Expand the per-instance source outputs from each recorded send disposition, retaining the original input identities. |
| `M20-T20` | n/a | Treat n/a as no new event. |
| `M31-T03` | reason carries every false or unknown guard | Carry guard failure reasoning in the refusal or diagnostic record. Demand a separate committed refusal event only if a consumer uses it. |
| `M43-T06` | as T04 | Resolve the reference to M43-T04 and emit E040 only if the exact Board case move has been independently committed. |
| `M44-T22` | as those rows | Resolve the per-member outcome rows in M43/M44. Preserve distinct already-landed and unlanded outcomes. |
| `M44-T23` | as those rows | Resolve the per-member outcome rows in M43/M44. Preserve any original merge receipts across cancellation. |
| `M45-T13` | as those rows | Resolve referenced answer rows into authorized review and findings records. Protect review method, candidate and independent author identity. |
| `M46-T18` | as T17 | Resolve to M46-T17 and preserve the exact finding and observed successor chain. |
| `M65-T16` | none here; the owner emits its own | The view issues no domain fact. The authorized machine and provider own the effect and any resulting event. |

## Reserved slots and source counts

Unallocated E320–E512 positions are E332–E339, E345–E359, E415–E419, E430–E439, E448–E459, E475–E479, E496–E499. These positions have no producer, schema or transition authority.

| Source | Proposals | Disposition trace |
|---|---:|---|
| `5.1-planning-and-authorization` | 12 | E320–E331, each retained provisionally with the row-specific reconciliation above. |
| `5.2-coordination-and-lane-allocation` | 5 | E340–E344, each retained provisionally with the row-specific reconciliation above. |
| `5.3-communication-delivery-decisions` | 20 | E360–E379, each retained provisionally with the row-specific reconciliation above. |
| `5.4-role-execution` | 20 | E380–E399, each retained provisionally with the row-specific reconciliation above. |
| `5.5-implementation-and-builds` | 15 | E400–E414, each retained provisionally with the row-specific reconciliation above. |
| `5.6-review-merge-closure` | 10 | E420–E429, each retained provisionally with the row-specific reconciliation above. |
| `5.7-evidence-and-processing` | 8 | E440–E447, each retained provisionally with the row-specific reconciliation above. |
| `5.8-resource-and-host-operation` | 15 | E460–E474, each retained provisionally with the row-specific reconciliation above. |
| `5.9-measurement-and-views` | 16 | E480–E495, each retained provisionally with the row-specific reconciliation above. |
| `5.10-supporting-workflows-and-qualification` | 13 | E500–E512, each retained provisionally with the row-specific reconciliation above. |

## Completion evidence

- Catalogue cardinality: 319 T3 kinds plus 134 proposal kinds. Event names and numeric IDs are unique in this draft.
- The reconciliation separates vocabulary acceptance from granting a producer role or consumer edge. Retain the source pointer of every corrected identifier.
- Before final publication, the catalogue owner shall align the active SWM-1544 version, finalize referenced owner schemas, resolve proposed consumption and the unnamed triggers with the I-53 machine owners, and obtain independent Quoin assessment on the pinned artifact.
- SWM-1547 uses this trace to verify cross-machine edge sign-off. SWM-1708 binds E378/E379 to the scheduled watcher process.
