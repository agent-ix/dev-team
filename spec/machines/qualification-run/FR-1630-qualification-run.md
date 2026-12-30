---
id: FR-1630
title: Qualification and conformance run
type: FR
relationships:
  - type: references
    target: ix://agent-ix/dev-team/M76
  - type: references
    target: ix://agent-ix/dev-team/qualification_run_subject
---

# FR-1630: Qualification and conformance run

## Description

M76 governs one conformance run by a declared repository assurance suite. Dev-team owns the common machine and the shared generator contract. The participating suite owns its run, fixture evidence and original result. The run binds one exact assessment plan and revision, the governed subject and revision, and an immutable machine bundle, implementation commit, fixture set and shared generator revision. Add a participating suite by publishing its definition and compatible pinned adapter. The same machine applies to every eligible suite.

The [typed machine](machine.md) binds FR-020 at `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. This specification uses the Quire types at `e8dc67c2fc852e5a40e6972e90e30474cb48d043` and the SWM-1546 catalogue and E318 owner binding at dev-team `0ea393ba6971de36369be536a97f395d90fb2421`. Quoin's published E280–E283 v1 remain pinned at `fa595338e719f35f3466c38bc396540b53190ac9`. The E282 v2 owner binding is pinned at Quoin `93bbc0e626676e4114598429a3c373dfff2d4758`. M75's typed monitor and D-123 disposition are at Runtime `cf4a3ec1b6244c8d1566f34bebe943d60d36c7f5`. [E282 v1 owner declaration](https://github.com/agent-ix/quoin/blob/fa595338e719f35f3466c38bc396540b53190ac9/spec/events/E282.md) · [E282 v2 owner declaration](https://github.com/agent-ix/quoin/blob/93bbc0e626676e4114598429a3c373dfff2d4758/spec/events/E282.md)

## Authority and evidence

The repository suite admits the exact M70 agreement and the pinned supervisor policy in the same protected decision. E280 describes a proposed scope. Only a qualified E281 identifies the agreed plan revision and required conformance method for this candidate. Before allocating the durable run ID, verify the exact original monotonic start and derive its absolute run deadline in the declared supervisor clock domain. Persist the original deadline, generation, clock policy and run ID together. An existing attempt is resolved by its original ID. A new run has a fresh identity and explicit pins.

| Guard | Required authoritative readback | Unverified result |
|---|---|---|
| G1 | Quoin E281 and the original M70 plan agree on plan ID and revision, subject and revision, required conformance, participants and machine scope. The exact supervisor generation and pinned duration policy yield a verified original absolute monotonic run deadline. | No new run. Name the missing plan, clock or policy evidence and its owner. |
| G2 | The original exact model, implementation, generator, fixture and suite revisions resolve to the admitted immutable sources and still apply to this run. | Hold on unreadable pins. A verified move follows the pin-change row and preserves the original revision. |
| G3 | A complete manifest relates each in-scope row, guard, actor, clock and required named trace to its generated cases. File, model and stable row identities are pinned. | Keep Defined. Record missing, duplicate or unbound generation evidence. |
| G4 | The suite proves the exact fixture and adapter allowlist, controlled resources and isolated provider boundary independently of the candidate. Each command is in the declared qualification or analysis authority class. | Do not start. A verified isolation breach is recorded and reported to the appropriate Board or Runtime divergence owner. |
| G5 | M75 observation or fault names the exact original run, case, fixture execution and source sequence and joins a matching case manifest. | Retain the attributable diagnostic and keep any uncovered case as missing evidence. It contributes no positive coverage. |
| G6 | Every generated case has a recorded terminal observation or explicit not-run reason. Seal all original observations and provenance under the original run revision. | Preserve execution custody until the observation set can be sealed or a qualified interruption applies. |
| G7 | All generated cases ran and were compared, including required negative and unknown paths. | Coverage remains incomplete. |
| G8 | Every required comparison binds the original model row and expected and actual decision, named refusal where applicable, state, effects and events with complete evidence attribution. | The missing attribution remains visible. An independent attributable mismatch on another row remains decisive. |
| G9 | Every required guard/control case has the expected declared result, including each negative control's expected rejection or counterexample. | Qualification cannot pass. |
| G10 | The supervisor reads the original winning interruption committed against the comparison journal, or proves that the exact original clock has elapsed. For run-deadline expiry, the same protected compare proves that no eligible on-time original comparison exists. | Hold the original run and fixture custody with `qualification_deadline_unresolved` when the clock or comparison journal is unavailable or conflicting. |
| G11 | The Assurance Owner compares the exact current run revision, frozen verdict, scope, pins, limits and outcome evidence. The authenticated `m76.result_ready` E001 fact proves cleanup or authorized transfer of this run's isolated fixture custody. | Hold the frozen verdict and original recovery lookup with `qualification_result_unresolved` and the exact missing evidence. |
| G12 | The original comparison record contains at least one attributable mismatch of decision or named refusal, state, effects or events against its exact pinned row or trace. | Inspect only an available sealed comparison. An unreadable original cannot establish absence of mismatch. |
| G13 | The current authoritative supervisor journal for the exact run and generation proves absence of a committed fence. Compare that journal read and the expected current run revision in the same protected admission before preparation, execution start or observation sealing. | Hold with `qualification_fence_unresolved` on stale, unavailable or conflicting evidence. A verified winning fence blocks admission with `qualification_fenced`, including before E512 is delivered. |

## Transitions

The [typed machine](machine.md) is the binding for departures and guards. Defined is entered by the authenticated E281 admission in T01. E280 has no run-creation effect (T02). A verified unpinned preparation or isolation failure keeps Defined (T04/T05). M76 records isolation incidents and supplies them to the existing E211 owner. The harness never fabricates that owner's event.

| Row | Transition and trigger | Recorded effect |
|---|---|---|
| T03 | Defined → Prepared, E316, G2–G4 and G13 | Verify the generated exact case and fixture manifests. Bind preparation once under the current unfenced journal cut. |
| T06 | Prepared → Executing, E511, G2, G4, G13 and the verified unelapsed original deadline | Bind the original start and exact fixture allowlist. Compare the current run revision, unfenced journal and current supervisor time before admitting execution. Run only the declared qualification-scoped operations. |
| T07/T08 | Executing → Executing, exact E305–E315, G5 | Retain original observations and faults for their exact case, including qualified readback after the fence. Faults can leave an explicit incomplete case. Readback preserves the fence and supplies no new fixture or execution authority. Duplicate readback adds no coverage. |
| T09 | Executing → Comparing, E317, G6 and G13 | Seal the attributable observation, fault, and not-run manifest under the current unfenced journal cut. |
| T10 | Comparing → Passed, original on-time E318, G7–G9 and verified absence of G12 | Commit the verdict to the exact original comparison. |
| T11 | Comparing → Failed, original on-time E318, G12 | Commit every attributable mismatch. A verified mismatch is decisive when an unrelated row or negative control is incomplete. |
| T12 | Comparing → Inconclusive, original on-time E318, no attributable mismatch in the available sealed comparison and an unmet G7, G8 or G9 | Commit the missing coverage, attribution or negative-control evidence. A wholly unreadable comparison holds Comparing. |
| T13 | Defined, Prepared or Executing → Inconclusive, E283 supersedes the same plan revision | Preserve the original pinned run, attributable partial evidence and cleanup custody. A sealed comparison can retain its original historical scope, and M70 checks current applicability separately. |
| T14 | Prepared or Executing → Inconclusive, E001 verifies an applicable pin has moved | Bind the original observed old and new revisions. Retain the original run and disclose the interruption. A comparison reads only the previously sealed original inputs. |
| T15 | Defined, Prepared, Executing or Comparing → Inconclusive, E512, G10 | Project the winning independent interruption or commit the qualified expiry. Retain the original fence and fixture custody until independently settled. When a qualified on-time seal committed first, recover its E318 and preserve the existing disposition. |
| T16 | Passed, Failed or Inconclusive → Recorded, E001 `m76.result_ready`, G11 | The Assurance Owner atomically compares the run revision and settled evidence and commits the frozen result, fixture disposition and one original E319 outbox occurrence. |
| T17 | Passed, Failed or Inconclusive, result-ready E001 with unverified G11 | Hold the frozen result and name the missing evidence. |
| T18/T19 | Exact replay, original E319 readback, stale input or new event after Recorded | Read the committed record and original E319 without another effect or publication. Refuse changed content, stale writes and fresh post-terminal mutations. A rerun requires a new identity. |

## Wire and evidence bindings

Keep the published wire versions and schemas. The [comparison record](comparison-record.md) supplies the extra draft fields by exact typed readback, selected by the common envelope's evidence references and the original run subject and revision.

| Event | Published logical payload | Required source join |
|---|---|---|
| E316 | `model:ModelRevision`, `source_revision:SourceRevision`, `fixtures:FixtureSetRef` | Original prepared run, sealed manifest and isolation. |
| E317 | `run:QualificationRun`, `cases:QualificationCaseRef[]`, `recorded_observations:EvidenceRef[]` | Original sealed case outcomes, order and reasons for any unrun case. |
| E318 v1 | `expected_moves:TransitionId[]`, `actual_moves:TransitionId[]`, `coverage:Coverage` | Original immutable comparison record with exact rows, outcomes, pins, scope and negative controls. Array summaries preserve their original order and cannot establish a verdict by themselves. |
| E318 v2 | Exact run, plan and subject pins, model, implementation, generator, fixtures, `comparator_cut`, `row_results`, `negative_controls`, `coverage`, `outcome` and `evidence` | The canonical dev-team codec binds the original sealed E317 and generated case and control manifest. Use the existing row evidence and authenticated comparator cut to verify expected and actual decision or named refusal, as well as state, effects and events. |
| E001 `m76.result_ready` | Published E001 `fact_key`, `value`, `revision`, `coverage` | The owning source adapter reports the original cleanup or transfer receipt readback under the exact [run fact contract](subject.md). This fact supplies evidence to the Assurance Owner's separately authorized compare. |
| E319 | `outcome:Outcome`, `limits:QualificationLimit[]`, `evidence_references:EvidenceRef[]` | The original Assurance Owner outbox receipt binds the recorded result, plan and subject, pins, original comparison or interruption, and cleanup or transfer receipt. Consumers project that original receipt. |
| E511 | `run:QualificationRun`, `case_count:Count` | Verified exact prepared fixture set and generated case count. |
| E512 | `run:QualificationRun`, `cause:Reason`, `deadline:DeadlineRef` | Original interruption or monotonic expiry, with exact generation and deadline identity. |
| Quoin E282 v1 | `required_method:ReviewMethod`, `evidence:EvidenceRef[]` | Quoin's M70 joins the original E319 to the exact plan ID/revision, subject ID and revision, required method, model and implementation pins and outcome before qualifying assessment evidence. |
| Quoin E282 v2 | `review_proof` or `qualification` as declared in the published Quoin owner binding | For a result backed by a sealed comparison, Quoin reads the original E319 outcome, limits and evidence and resolves the exact authenticated E318 comparator cut. For any mismatch used to assess fit, Quoin independently joins its expected and actual result, transition row and generated case to the pinned manifest and the required method of the exact M70 plan and subject revisions. M76 supplies the immutable original evidence and Quoin determines the method disposition. |

For E282 v2, D-125 makes a Failed run adverse for a required method only when at least one attributable mismatch is independently proved in its exact scope. A verified out-of-scope failure is insufficient, and unknown applicability holds classification. A current Passed supplies credit with verified sufficient fit. A proved inadequate fit is insufficient and unknown fit holds. An exact Inconclusive with its authenticated E318 supplies insufficient evidence. A stale result remains attributable history. M70 owns the assessment decision, M02 the design approval, and Board M47 the protected merge decision. An unrelated successful run cannot satisfy a failed or unqualified required method.

T15 can record an Inconclusive E319 without E318. M76 binds that result to the original E512, the winning journal admission and fence, and authoritative proof that no eligible comparison exists. The readback matches the exact run, plan revision, subject revision and required method. A Quoin reader that qualifies this interruption-only branch can classify the proved result only as insufficient. Unreadable or conflicting proof holds. The pinned Quoin reader at `93bbc0e626676e4114598429a3c373dfff2d4758` requires an exact E318 and holds on an interruption-only result until Quoin qualifies its companion guard. The existing evidence references carry the M76 result and its original source receipts.

The suite pins its comparison wire profile at admission. Version 1 preserves the original move summary and readback of the authenticated sealed comparison record. Version 2 uses the existing comparator cut and row evidence references for the exact declared and observed decision or refusal. Authoritative coverage of the exact case can prove that a required refusal was absent. Unreadable evidence leaves that comparison unresolved. An independently attributable mismatch yields Failed despite other unresolved comparisons. Replay preserves the original wire version and evidence.

## Clocks and custody

The participating suite pins a versioned policy with finite positive `heartbeat_interval_ms`, `heartbeat_timeout_ms`, and `run_deadline_ms`. Require `heartbeat_interval_ms < heartbeat_timeout_ms` and a timeout inside the declared run bound. The suite owner declares the policy values per capability and fixture class. Missing, unrepresentable or unapproved values prevent admission at E281. No machine-wide duration is inferred from a previous run.

The harness supervisor owns both clocks in its declared monotonic domain. The run deadline starts at original admission. Heartbeat starts at verified execution start and renews only on original verified progress from the same supervisor and run generation. Recovery uses the original deadline identity. Qualified T14 cancels applicable clocks for that run. The supervisor records E512 for an exact authenticated interruption or elapsed bound.

The comparator records the seal tick through the original supervisor clock domain, deadline identity and generation. A seal strictly before the deadline is on time. Equality or any later tick is expired, matching the E511 unelapsed check. The supervisor commits an independent interruption and its fence against the same protected journal revision used for seal admission. Whichever qualified operation commits first owns the cut. A committed interruption bars a later seal even when E512 is delayed. An earlier observed interruption time cannot displace a qualified seal already committed on that cut. E512 reads the original winning interruption admission and fence.

T03, T06 and T09 use that authoritative fence and the current run revision in their own protected admission. The projected phase can lag the fence. Exact original observations and separately authorized cleanup, transfer or result readback keep their existing scope and custody when preparation, execution or sealing is blocked.

For run-deadline expiry, the controller rereads the same journal. An exact eligible on-time seal preserves Comparing until the original E318 is read and settled, including when E512 arrives first. When the journal proves no eligible on-time seal, the supervisor may settle expiry and fence the run once, with that absence still protected by the same compare. A locally missing or delayed E318 is insufficient evidence of absence. An unavailable or conflicting original clock, seal, interruption or fence readback holds with `qualification_deadline_unresolved`. Fence and fixture cleanup retain their original identities on recovery.

After the frozen outcome is known, the owning source adapter reads back the exact fixture cleanup or authorized transfer and reports it through E001. The Assurance Owner compares the expected run revision and that complete evidence, then commits the result, fixture disposition, Recorded phase and one stable E319 outbox occurrence in the same transaction. Publisher recovery reads the committed outbox and uses that occurrence. E319 readback by M76 or an external consumer has no result-writing effect. Quoin controls its separate E282 issuance.

## Generator and qualification boundary

D-124 places one shared versioned Rust generator contract beside Quire/Quoin. Each suite pins its release, module definitions and exact machine corpus. Generation uses the immutable row and guard identifiers. Positive cases exercise an applicable row. False and unknown cases exercise each declared guard disposition. Replay, stale revision, unauthorized actor, missing row, terminal, exact clock and invariant cases exercise their named contracts. Pin exact end-to-end trace definitions as ordered row sequences. Coverage counts a row only when all required cases are recorded or its absence has an explicit disposition. The latter cannot contribute to a Passing result.

Distinguish a controlled synthetic rehearsal from a replay of attributable historical evidence. An historical gap remains missing. A synthetic fixture must identify what it replaces and which source claims it cannot establish. A required live claim cannot be satisfied by a synthetic pass. Fixtures and probes may inspect their own controlled source and must never acquire operational factory move authority. E2 in the old checklist is a trace property measured from a genuine recorded execution. Record its source coverage and elapsed intervals rather than treating it as a simulated transition.

The draft checklist A1–A3 binds M25/M26/M27 startup, hooks and resume with M24/M16 custody. B1–B4 binds M30 refusal, M29 continuation and M11/M48 multiple-candidate outcomes. C1–C6 binds M24/M36 waits and wakes, M26/M29 turn continuity and M50 source reads. D1–D2 binds M30 guarded Stop over M11/M06 work. E1 binds M49 settlement and M11/M29 next work. The suite translates the named assertions to exact row and trace identities at the pinned corpus revision. The checklist supplies trace coverage and cannot itself authorize a work or release decision.

## D-123 and the pinned baseline

The documented row mismatch belongs to M75-T17. The Runtime baseline at `a4644e99579eac0e77d2ea2356d76338a174e18a` sends observations after Complete to Held. It keeps Held in the same phase without returning the declared terminal refusal. The M75 contract retains the sealed phase and refuses a fresh terminal observation. M76-T11 records the Complete state change and the Held missing-refusal case as attributable failures on that baseline. M76 Recorded separately refuses fresh post-terminal inputs. Qualification preserves the observed differences and requires a separately pinned conformance rerun after an implementation change.

## Acceptance criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1630-AC-1 | Each of the eight declared states has a reachable witness. Each nonterminal state has an authorized progress or interruption path, and Recorded is immutable. | Quire extraction and bounded FSL |
| FR-1630-AC-2 | A frozen run binds exact repositories, candidates, source revisions, declared generated coverage and isolated fixtures. No hypothesis or missing observation enables an operational effect or Passing verdict. | Typed guards, FSL and scope review |
| FR-1630-AC-3 | Attributable mismatch overrides unrelated incomplete evidence. Without mismatch, incomplete coverage or a negative-control miss yields Inconclusive. A complete matching required set yields Passed. | Bounded FSL and negative controls |
| FR-1630-AC-4 | E319 and the independent Quoin E282 readback preserve exact provenance, outcome and plan coverage. A Failed required run rejects only the exact affected assessment scope. | Dependency and evidence review |
| FR-1630-AC-5 | The recorded result preserves exact original effects, declared clocks, cleanup ownership and synthetic or historical limits. A stale result or replay cannot produce a new durable outcome. | Typed record and FSL |

## Existing behavior and implementation mapping

Keep the Board lead evaluator and Runtime qualification, replay and performance harnesses as attributable controlled inputs. Retain the current dev-team conformance behavior as platform evidence with declared ownership. Use the shared generator to replace duplicated handwritten case selection where its formal coverage qualifies. Keep the customer-rescue replay in its own analysis scope. The catalogue wire schemas, protected authorities and team workflow remain independent of test outcomes. T3 §9 maps the existing checks to bounded qualification, source readback, assessment and replay. This change specifies those boundaries and the later generator contract.

## Dependencies

M76 depends on the [common operating contract](ix://agent-ix/dev-team/FR-020) and the [event catalogue](ix://agent-ix/dev-team/FR-1546) at the revisions named above. [M75](ix://agent-ix/ix-runtime/M75) owns the original sandbox facts. Quoin owns [E281](ix://agent-ix/quoin/E281), [E282](ix://agent-ix/quoin/E282) and [E283](ix://agent-ix/quoin/E283) and the assessment scope that selects their use. M02 design approval and M70–M72 assessment, audit and baseline sources can consume scoped results through their own requirements. Each participating repository supplies its declared pinned suite, original verifier and controlled evidence store.
