# Fleet coordination model

Role contract and implementation target • 12 December 2026 • Claude and Codex

Check installed capabilities before relying on automatic recovery. [Program setup](../skills/program-setup/SKILL.md#configure-a-request-only-lane) describes role bindings. [Investigate a stopped lead](../docs/stopped-lead.md) covers the evidence and observation steps.

The coordinator should be able to answer three questions from one view. What did we agree to deliver? Which obligations can advance now? Which decisions actually need me?

**Scope is the only declaration of assigned work.** It contains ordered references and an optional description. Finishing work changes progress. It never rewrites the assignment. Remove focus from storage, commands, events, skills and the dashboard. The first ticket conveys order only.

## People, teams and execution

| Concept | Meaning | Relationship |
|---|---|---|
| Program | One authorized workstream with an ordered scope, repositories, roster and policy | Reuse the program record. A coordinator can serve several programs independently. |
| Team | The people and agents serving a program through named roles | Derived from role bindings and the roster. A Linear team is a tracker namespace and can span programs. |
| Domain | An area of engineering responsibility, such as replay, or a service, such as integration | Map to repositories, components and eligible roles. Several lanes may cover one domain. Expertise never grants scope. |
| Role | Duties, allowed decisions and completion rules | One lead may hold several roles. Each decision names the role exercised. |
| Lane | A roster entry for a verified lead address with capabilities, capacity and scope | Address is exactly server:workspace:tab. Keep session identity separate. |
| Session | One live Claude or Codex occupant of a lane | Verify the binding on resume. Retain assignments across restarts. Discard the previous occupant's activity as live evidence. |
| Worker | A coder, reviewer or other subagent dispatched by a lead | Reports through the harness. Has no independent relay address or lane scope. |
| Obligation | A concrete duty inferred from scope, role, policy and evidence | Examples include implement a ticket, review a PR revision, resolve a finding and clean up after merge. |

One lead can act as planner, orchestrator and minder. A single event still produces one decision and one delivery. A host supplies resources. Moving work between hosts changes the verified lane binding or transfers the assignment explicitly.

## Decision rights

| Role | Owns | When it needs help |
|---|---|---|
| Operator | Program mandate, explicit pauses, exceptions and policy changes | Receives decisions requiring human authority |
| Program manager or coordinator | Roster, role bindings, unresolved cross-role decisions and recovery ownership | Routes a missing owner once |
| Planner | Authorized program scope, project activation, plan order, blockers, acceptance and ready inventory | Escalates choices beyond the mandate |
| Orchestrator | Assign, replenish, transfer and release lane scopes within the plan | Requests eligible work from planner when supply runs out |
| Minder | Interprets persistent exceptions, resolves operational blockers and verifies recovery | Routes evidence defects to their source owner |
| Code lead | Advances all assigned obligations, dispatches workers, resolves findings, owns review and merge through closure | Reports a precise external dependency and continues other work |
| Coder | Implementation and focused verification | Returns changes, evidence and remaining risks to lead |
| Independent reviewer | Verdict on the specified change and findings on the ticket | Returns findings to lead. A change author cannot independently approve it. |
| Specialist | Explicit review, integration, research or build service within scope | Returns the requested artifact or decision to the requesting owner |

Coordinator is an accountability role. Bind operational duties explicitly at setup, even when a single chat fills them all. A missing binding is a configuration issue. Never infer authority from a tab name. An integrator may perform a delegated merge under program policy while the code lead remains accountable for closure.

## Authority by domain

| Fact | Authoritative source | Consumers |
|---|---|---|
| Program, role bindings, roster and scope | Existing program and lane records in ix-relay, managed through ix-board | All roles |
| Work hierarchy, project status, blockers, ticket state | Linear, resolved by ix-board with freshness and coverage | Planner, assignment and progress |
| PR revision, checks and merge | GitHub, plus the independent verdict recorded on the ticket | Lead and reviewers |
| Session, pause and delivery | Verified harness and ix-relay records | Routing and recovery |
| Worker execution | Verified harness graph and structured tool directories | Activity and capacity |
| Build admission and leases | ix-build | Capacity and wakeups |
| Derived progress, actionable obligations, exceptions and decisions | One ix-board evaluation shared by hooks, fleet views and coordinator | All clients |
| Process rules and examples | dev-team role specs and skills | Models and evaluation cases |

Keep projections disposable. Persist only facts that cannot be reconstructed, including assignment revisions, outstanding service requests, wake subscriptions, delivery attempts and recovery budgets. A service request links to existing scoped work and names the requested output. It cannot authorize unrelated tickets.

## Scope and ownership

Example lane record, with revision metadata for concurrent writes.

```yaml
program: QSL
lane: luna:QSL:luna-codex-1
revision: 17
scope:
  description: Extract the checker and migrate consumers
  refs: [QSL-4501, QSL-4502, QSL-4503, QSL-4504]
```

1. Expand program references against a timestamped tracker snapshot. Deduplicate by ticket ID in first-occurrence order. Count leaf work once. Report parent gates separately.
2. Validate lane references against the program. Flag mismatches and preserve the evidence. Never silently drop invalid references or substitute a team-wide queue. Missing membership evidence is unknown.
3. Prefer explicit tickets for delivery lanes. Broad references define eligibility for specialist services. For a broad delivery scope, resolve and reserve eligible tickets before dispatch. Show membership additions and removals since the prior snapshot separately from completions.
4. Keep one accountable lead per ticket. When the plan explicitly assigns independent slices of one ticket to multiple lanes, record each slice's owner, output, files, dependencies and acceptance evidence on that ticket. A slice has one implementation owner and uses the same ticket worktree. Reuse the ticket reference in cooperating scopes only where supported. Count the ticket once in program totals and close it only when all slices and residual duties are settled. Review and test requests never transfer implementation ownership. Check overlapping files and shared design decisions before parallel dispatch.
5. All writers use the same validation and expected revision. The orchestrator owns changes by default. A delegated lead can extend its scope only within explicit authority. Transfer ownership atomically. On conflict, reload and re-evaluate. A rejected reservation never authorizes a manual dispatch.
6. A manual assignment persists scope and queues its order together. An approved append persists scope and signals recovery without sending a second order. A manual order carries ticket text within the relay message limit. Read back the authoritative assignment on receipt. Never reassign or send a second order because a receipt is missing. Superseded messages have no effect.
7. Preserve closed tickets until an explicit scope revision. Record scope reductions, cancellations and transfers separately from delivered work. A reopened ticket restores obligations for its current owner or creates an ownership exception.

For an active transfer, freeze new dispatch on the affected ticket and identify the existing worker, worktree, PR and pending reviews. Keep the original owner accountable until the worker reaches a safe handoff or the recipient can adopt that execution. Commit the change of owner and both scope revisions together. If the handoff fails, retain the original assignment and surface the conflict. Never start a second implementation to recover a transfer.

### One assignment order

The planner defines priorities and the orchestrator commits the lane's
ordered ticket references. Use the current scope for every start, including
the first start after a review, transfer or approved append. The delivery
message is a snapshot. A handoff links the scope and describes one block's
boundaries. Its list of tickets closed by the PR describes acceptance only.
An old comment cannot reorder work. A possible competing claim or withdrawal
needs reconciliation before the affected duty can proceed.

## Operating cycle

| Trigger | Deterministic work | Decision left to a person or model |
|---|---|---|
| Program activated | Validate bindings, repositories, scope, active projects and evidence sources | Planner chooses authorized projects and dependency order |
| Work becomes eligible | Compute scoped candidates by stage, dependencies, ownership, overlap and capacity | Orchestrator resolves ambiguous ownership and batches coherent work |
| Assignment accepted by the store | Reserve work, persist revision and notify once | Lead selects implementation approach and dispatches eligible work |
| Work advances | Link worker, branch, PR, review, build and ticket evidence | Lead fixes findings and makes engineering decisions |
| Change merges | Re-evaluate obligations, dependent tickets and released resources | Lead verifies remaining acceptance, tracker updates and cleanup |
| Queue runs low | Offer the next compatible plan items while work continues | Planner resolves missing supply or an unclear priority |
| Recovery fails | Present the exception once with evidence and attempted actions | Minder resolves or routes it |

The planner checks the Linear project **status** at activation and on plan changes. Set authorized active projects to Started and verify the scoped queue. Respect deliberate pauses and future phases. Report a mismatch when planned execution is suppressed. A Started project outside the program supplies zero candidates. Backlog work requiring specification goes to planning.

Evaluate already-owned work before querying fresh starts. An empty ready queue can coexist with reviews, fixes, merges and cleanup. Keep two compatible tickets available per delivery lane where the plan permits. Preserve dependency order, capacity, single-ticket exceptions and coherent Blocks. Never create filler work.

## Fixed approvals

A queue is a planner grant in the revisioned program document. It names an ordered list of ticket IDs, eligible general delivery lanes and an inventory target. Program scope limits the grant. A ready query cannot expand it. A project start has a separate grant.

1. The verified planner approves a fixed list and eligible lanes. Only one grant can cover a given lane or ticket at a time. Default to two actionable tickets per lane. Choose one for serial work.
2. The verified orchestrator enables replenishment. ix-board reads ownership across lanes and skips blocked, claimed, spent and out-of-scope tickets. A later independent ticket may pass a blocked predecessor.
3. ix-relay checks the program and scope revisions, live binding, pauses, outstanding mail and competing ownership before reserving tickets and appending to scope. Keep the old order, description and retained ticket assignment times. Recheck the new scope before waking anyone.
4. Each approved ID can be assigned once under that grant. Removing it from scope cannot replenish it again. Revocation stops future use and preserves work already assigned. Exhaustion calls for one planner decision. Approve a replacement list to admit new work.

The planner may authorize a single project by Linear ID and update stamp. List prerequisite tickets explicitly. Once they complete, the planner's watcher verifies the current project and records a claim before requesting Started. Without prerequisites it can act immediately. A changed project requires fresh approval. Verify the result in Linear before releasing work. Inspect uncertain writes before reauthorization. Revocation cannot undo an in-flight mutation.

## State and stop decisions

Use independent dimensions so a busy lane can still have spare capacity.

| Dimension | Values or calculation |
|---|---|
| Control | Enabled, draining, paused, retired. Draining finishes existing work and receives no additions. |
| Evidence | Fresh, stale, missing or conflicting per source and obligation |
| Ticket outcome | Open, delivered, canceled or unresolved. A merge alone cannot prove delivery. |
| Open obligation | Actionable, executing, waiting on a named event, externally blocked or unknown |
| Capacity | Available, full or unknown for each relevant resource |
| Activity | Existing fleet classification with reason and observation time |

Within one expansion snapshot, total equals delivered plus canceled plus open plus unresolved. Remaining equals open plus unresolved. Show cancellations explicitly. A required cancellation needs an authorized disposition. Report outstanding post-merge duties separately even after tracker closure. Count tickets and obligations separately. A ticket can have several obligations.

Apply the following rules in order to a verified role and assignment. The hook consumes the decision directly. A model-written status line is unnecessary.

| Decision | Condition | Effect |
|---|---|---|
| PAUSED | Operator stop, pause or retired lane | Honor immediately and suppress automatic wakeups |
| CONTINUE | At least one safe, authorized action can advance now | Give one concrete next action even when other work is waiting |
| UNKNOWN | Missing or contradictory evidence prevents a safe decision | Allow turn to end, record a source exception and arrange reconciliation |
| UNASSIGNED | Delivery lane has no assignment | Request allocation once if enabled |
| IN_FLIGHT | Owned work is executing or awaiting a named machine event | Allow stop only with a registered wake path. Repair missing wake coverage or route it once. |
| BLOCKED | All remaining duties need external intervention | Record owner, cause and resumption condition. Route once. |
| AVAILABLE | Specialist queue empty or authorized work released | Subscribe to eligible requests |
| COMPLETE | Assigned delivery outcomes settled and all duties discharged | Allow stop, publish completion and evaluate replenishment |

An operator interrupt always wins. Evaluate roles separately, then combine the results for the session. A lane pause covers every role on that lane. Otherwise any safe action requires CONTINUE. If none exists, retain all role results, register the union of wakeups and surface each unresolved exception once. An empty specialist queue cannot hide a delivery obligation. A lead can complete an assignment while the program remains open.

For example, when one chat holds planner, orchestrator and minder duties, a low queue produces one allocation attempt. If the program has no eligible supply, the planner examines blocked projects. The minder sees an exception only if a recoverable fault persists. The chat never sends messages to itself to switch roles.

## Worker evidence

Claude and Codex supply the parent and child lifecycle. Read the verified graph even when there are no legacy records. With complete native evidence, count each active worker once, including parallel workers on the same ticket. A Started ticket prevents a duplicate start and consumes no worker slot by itself. A resumed child supersedes its previous execution state. A later result can create a new duty.

Derive a ticket from the structured tool directory of a linked Git worktree whose directory and branch identify the same ticket. Keep ambiguous activity unattributed and preserve coverage gaps. Never parse prompts, infer identity from display names or select the first scoped ticket. Missing or partial evidence cannot authorize another start.

A fresh complete graph can retire unmatched historical reports from the live view. The compatibility reader leaves the underlying records intact. Completion frees worker capacity but cannot settle a review, merge or cleanup duty. The lead handles results through the harness. No role writes telemetry, removes child rows, maintains progress counts or schedules a status poll for this purpose.

## Events and recovery

The relay publishes bounded change notices. Each stream ID identifies one observation. The versioned notice carries source, kind, subject, lane or program, capture and observation times, and a revision where available. Omit transcript content, commands and messages. Ordinary tool use creates no coordination notice. A worker tool return triggers inspection and cannot establish the outcome.

The watcher anchors before reading state, groups affected lanes and checks current authority. A program change, reconnect or scheduled reconciliation can require a full pass. The default reconciliation interval is five minutes. External changes can become visible through refresh even without a notification.

Resolve current evidence, including session and assignment revision, before acting on any notice.

| Event | Re-evaluate | Possible effect |
|---|---|---|
| Scope changed or ownership transferred | Both affected lanes, open duties and subscriptions | Cancel obsolete prompts and notify the new owner |
| Project activated, blocker resolved or ticket reopened | Affected work and downstream obligations | Wake eligible owners or request assignment |
| Worker finished, review returned or PR changed | Lead duties against the applicable revision | Route findings or advance the reviewed change |
| Build admitted or finished | Matching lease, job and waiting lane | Resume the specific blocked step |
| Stop attempted | Local lane obligations and current evidence | Continue once with the highest-priority safe action or allow stop |
| Session replaced or source expired | Identity, activity and coverage | Invalidate old observations and restore subscriptions |
| Pause changed | All pending effects for that lane | Suppress or recompute before resuming |
| Scheduled reconciliation | Missed transitions, stale sources and unfulfilled deliveries | Recover gaps through the existing cadence |

Subscribe before yielding and recheck the source version after subscribing. This closes the race where a dependency lands during shutdown. Coalesce simultaneous events per lane. An active lead receives updated evidence at a safe boundary. An idle lead receives one wakeup. A missing session goes to the minder.

Use one shared claim per lane, assignment revision, obligation and actionable transition across Stop, relay and minder. Recheck pause, ownership and session immediately before delivery. A queued message, delivery, acknowledgement and observed progress are distinct outcomes. A repeated event cannot consume a second recovery attempt.

The pilot allows one claim per transition and a ten-second lane cooldown. The key covers program, lane, assignment time for this ticket, ticket, action and subject. Delivery still checks the entire current scope. A duplicate observation or a new session cannot renew it. When the first duty already has a claim, check remaining eligible duties. A failed claim read suppresses the attempt.

## Pilot decision contract

The full state model above describes the roles. The lead guard evaluates a narrower set of observable duties. It accepts a registered lane with explicit ticket references. It checks assignment membership, session, active workers, project status and dependencies. It reports gaps independently from a next action. A lane with a bound role and repository requires a request for the same ticket and assignment revision. A review request also requires an exact linked PR.

| Source | What it establishes | What still needs verification |
|---|---|---|
| Current reviewer or coder returns work | A result on a started ticket warrants inspection | Whether the result is posted and the verdict covers this head |
| Linked GitHub PR with a fresh head | Changes requested, failed checks, potential merge or cleanup | Independent review, targeted checks, owner and acceptance |
| Explicit service or slice request | A particular output belongs to this lane | The request still stands and the queue or PR can advance |
| Ordered assignment with a free slot | An eligible coding start can follow existing duties | File overlap, build admission and current capacity |
| Relay and harness observations | Queue depth, delivery and turn boundaries | Progress on the ticket and disposition of the work |

A check or reconciliation can populate the one-minute GitHub cache. The Stop hook reads it without a fleet or GitHub scan. The watcher reconciles the selected roster at startup and periodically. Lane events trigger a narrower check. An explicit reconciliation can handle an external build, dependency or review change sooner. A missed transition remains observable until the source changes or a later check confirms progress.

### Review and train evidence

A session's execution state and its remaining responsibility can change
independently. An idle lead with a PR awaiting a verdict still owns the
review outcome. An available review lane has no duty until it receives a
matching request. Compare time in the current state with the time of last
verified progress separately. Neither clock alone proves that work stopped.

Use the [existing review comment](functional/FR-017-role-evaluation-records.md#review-data)
and [train intake record](../skills/program-setup/SKILL.md#train-intake).
Reconcile those records against the current assignment and GitHub evidence.
The reviewer and integrator produce the artifacts required by their jobs.
The tools derive changes and handle wake delivery. No extra model-authored
event, duplicate queue or acknowledgement is required.

### Field replays

Use the reported incidents as test inputs. Preserve the original ownership boundaries.

| Incident | Expected decision |
|---|---|
| QSL-4473 receives FAIL on the current head of #5769 while its owner is idle | Check findings for that head, subject to the current assignment and execution guards. A different head or an unmarked comment cannot authorize recovery. |
| QSL-4559 receives READY for draft #5756 | Withhold staging. Only a current, qualified member of a bound train queue can prompt intake. |
| Settle or fix-1 receives a stale NEXT list | Preserve the current lane scope. Recheck contested ownership and continue other eligible duties. |
| QSL-4419 has an unposted result on #5697 and returned work on #5655 | Check the requested PR only. A worker completion cannot authorize a merge. |
| QSL-4462 has findings and QSL-4428 has a failing check | Prefer the unresolved duty within the assignment. Verify the head before acting. |
| QSL-4534 dropped from a batch, QSL-4421 preparation remains, or QSL-4540 has a ready integration batch | Check the outstanding assigned slice or service request. Preserve the original ticket scope. |
| A lane reports READY while a later row is eligible | Select the next authorized row after unfinished work. |
| Queued input during an active turn or QSL-4469 with a quiet branch | Keep activity and progress separate. Never infer idleness from either signal alone. |
| A withdrawal, pause or replacement arrives before wake delivery | Recheck the binding and suppress stale effects. |

## Worked example

At revision 17 the first two tickets are delivered. The third awaits a review and the fourth is independent. One coder slot is free.

```text
2/4 delivered · 2 remaining · 1 review pending · 1 slot free
CONTINUE  Dispatch QSL-4504. Review wake registered for QSL-4503.
```

After dispatch the lead may yield with both wakeups armed. If the reviewer returns findings, wake the lead once. A duplicate callback does nothing. If both changes land but cleanup is outstanding, the next action is cleanup. Once obligations clear, report COMPLETE. Revision 17 still contains all four tickets.

## Acceptance scenarios

Use the December QSL incidents as replay cases. Ticket IDs identify historical examples, never hard-coded policy.

| Input | Required result |
|---|---|
| Team queue offers QSL-1929 outside the initiative | No dispatch. Explain exclusion and show the scoped queue. |
| QSL-4488 is Done with a two-day-old running reviewer report | Flag stale evidence. Check residual duties. Do not count the report as occupied capacity. |
| Five lanes point first to completed tickets | Evaluate the rest of each scope without rewriting any assignment. |
| Two coordinators reserve the same implementation slice | One succeeds. The other sees the owner and recomputes. |
| QSL-4421 has independent extraction, preparation and test slices | Preserve the accountable lead. Reject overlap. Count one ticket and keep it open while any slice remains. |
| Scope changes during implementation | Transfer preserves the worktree and PR. Old prompts cannot start a second worker. |
| One chat holds three coordination roles | One allocation decision, one delivery and no self-directed polling. |
| Manual order exceeds 4,096 bytes | Refuse the order and route the size defect. |
| A dependency lands while six affected leads are asleep | Re-evaluate each. Wake only eligible owners once, respecting pauses. |
| One coder waits and an independent ticket fits | Continue with that ticket. |
| Review queue empty, implementation queue full | Reviewer stays available. No unauthorized coding dispatch. |
| A project is intentionally paused | No auto-activation or assignment. Show the plan impact. |
| Reopened tracker state arrives behind an older cache response | Preserve the newer state or mark uncertainty. Never silently close the ticket again. |
| A replacement session inherits a lane and receives a stale wake | Preserve scope, reject the stale wake and recompute duties. |
| A worker source disappears or the hook repeats without progress | Bound retries, route one exception and continue independent work. |
| A child has no report and a verified ticket worktree | Discover its activity without a model call. |
| Nine tickets are Started and two workers are active on a three-slot lane with complete evidence | Show 2/3 occupied. Exclude all nine tickets from new starts. |
| A child completes, resumes, then finishes another review | Check the latest lifecycle and preserve outstanding verdicts. |
| A new ticket becomes ready after queue approval | Exclude it until the planner approves its ID. |
| An approved append races a queued wake | Defer the append until acknowledgement. Preserve the original claim. |
| Linear times out during activation | Inspect the claimed grant and actual status before any retry. |

## Consolidation and rollout

1. Inventory deployed CLI, plugin, hook and dashboard versions. Trace every writer, reader, scheduler and legacy focus path. Reconcile divergent scope data with the owner before removing old storage. Preserve operator pauses and existing live sessions.
2. Put scope validation, readiness, obligation evaluation and recovery claims in ix-board. Keep durable delivery and verified identity in ix-relay. Extend ix-build only for missing admission or completion evidence. Render the same evaluation everywhere.
3. Align dev-team role specs, skills, handoffs and evaluations together. Remove first-ticket-as-current behavior, separate focus interfaces, team-wide dispatch fallbacks, duplicate timers and model-maintained progress counters. Verify no remaining consumer depends on them.
4. Replay the scenarios, then shadow live decisions without dispatching. Compare proposed actions with actual ownership and available work. Verify the lead role, roster, session and scope for each sample. Record the model and reasoning effort from that lead's turn metadata. Track Luna High and Sol Medium separately from host names and worker models. Count missing model evidence as unknown. Test Claude and Codex hooks separately. Disable effects independently while retaining observations.
5. Compare actionable idle minutes per staffed hour, time from unblock to resumed work, interventions per delivered ticket, stale evidence duration and incorrect nudges. Break down by role, host and model. Exclude authorized pauses and genuine waits. Count unknown coverage separately. Any unauthorized dispatch, duplicate owner or pause violation stops expansion.

Enable automated effects only after the installed tools pass the corresponding replay and live checks.
