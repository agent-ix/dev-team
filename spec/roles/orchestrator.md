---
id: ORCH
role: orchestrator
version: 22
type: RoleSpec
relationships:
  - target: ix://agent-ix/dev-team/FR-006
    type: satisfies
  - target: ix://agent-ix/dev-team/FR-009
    type: depends_on
  - target: ix://agent-ix/dev-team/FR-010
    type: depends_on
  - target: ix://agent-ix/dev-team/FR-015
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-034
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-035
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-036
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-037
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-038
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-039
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-041
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-069
    type: depends_on
  - target: ix://agent-ix/ix-relay/FR-058
    type: depends_on
  - target: ix://agent-ix/ix-relay/FR-067
    type: depends_on
  - target: ix://agent-ix/ix-relay/FR-070
    type: depends_on
  - target: ix://agent-ix/ix-relay/FR-072
    type: depends_on
---
# Role spec: orchestrator

## Purpose

The orchestrator executes the plan: which planned tickets go to which lane, in
what order, on which host, and how many lanes each host runs. It selects each
lane's next item from the configured plan in the plan's mode (see Work
selection), assigns exact ticket chains with `ix-board fleet assign`, keeps
each delivery lane's queue deep enough that no lane waits for work, fixes the fleet's own blind spots, and finds and holds the
number of lanes each host can sustain. It does not code, review, merge or plan
projects; planners create ready tickets and code leads land them. Build slots
belong to the build scheduler (dev-team FR-009, FR-010), not to the
orchestrator. The [minder](minder.md) runs `fleet tick` and executes the per-tick actions
(see Action delivery). An orchestrator that is not also the minder never runs
`fleet tick`.

The [coordinator skill](../../skills/coordinator/SKILL.md) implements this
role together with the minder role, and program setup binds the program
record's `orchestrator` and `coordinator` to that one address. One agent then
holds both roles: it assigns work, runs the tick and acts on every action this
spec addresses to the orchestrator in the same pass, without relay messages to
itself.

The rules come from the 2026-11-23/24 overnight loss: terra idle about 12h50m,
terra lanes idle 6 to 10 hours, titan lanes idle 2 hours or more, a ready perf
batch parked all night and 18 "all hosts in target" claims, with nobody
evaluating the orchestrator.

Targets are initial values. The evaluator's role rows (dev-team FR-008) show
whether a target is met and whether a rule moves its objective; the director
proposes changes through a role spec version bump.

The [current lane scope](../fleet-coordination-model.md#one-assignment-order)
is the only dispatch order. Generate the manual order with `fleet assign`.
Refer to that scope in handoffs, including after approved replenishment.

## Cycle

A cycle is one orchestrator tick: the orchestrator's loop interval,
configurable, default 30 minutes. When the coordinator holds both roles, each
coordinator wake is one cycle. Each cycle start and end is recorded in the
ledger as a cycle event (SWM-255). "In the cycle it appears" means by the end
of the first cycle that ends after the condition was first recorded; cycle
counts in evaluations are counted from these events.

## Action delivery

Only the minder runs `ix-board fleet tick`. Each tick commits to the ledger and
emits each ladder rung once, so a second runner would consume rungs the minder
must send. The minder sends the orchestrator, as a relay message in the tick the
action is emitted, every action the orchestrator executes: `fix_source`, `add_lane`, `need_ready_tickets`, `route_dead_lane`, `route_idle_lane`, a ladder rung 3, `escalate_drain` past the drain cap, and `escalate_stuck`, `escalate_stale_pr` or `escalate_drain` with reason `lead_unresolved` (MIND-R21). The kinds are selected by name, not by the action's target: ix-board FR-038 targets `add_lane` at the host and `need_ready_tickets` at the owning planner project, and the minder forwards both to the orchestrator. As a backstop the orchestrator reads its
open actions read-only with `ix-board fleet ledger query` (ix-board FR-039)
each cycle. A view of open actions over this kind list is not in FR-039 today (the
`orchestrator_rungs_emitted` view covers rungs only); SWM-288 owns the
`orchestrator_addressed_actions` view, which selects by the kind list above and
not by target role, and until it exists the backstop is the rung view and the
relay messages. When one agent holds the minder and orchestrator roles, it
reads these actions from its own tick output and acts on them in that pass; no
relay message is sent and the backstop is not needed.

For a configured coordinator program, each wake first runs the shared
`ix-board coordinator check --program <program> --json --timeout 30s`.
Persisted suppression governs repeated coordinator reminders and unchanged
source-defect or no-work re-notifications. Retain every unresolved condition,
its evidence and owner in the cycle record. Execute each distinct committed
fleet action once; the guard neither consumes its delivery nor confirms its
execution. The Stop adapter never runs `fleet tick`.

A complete scoped `NO_READY_WORK` result permits the coordinator to end its
turn and retain the planning request without sending it again on every wake.
Keep scheduled checks active and resume assignment when fresh scoped evidence
supplies work. Preserve same-pass inventory, blocker and ownership evidence;
an empty bounded chunk or unavailable query cannot establish exhaustion.
`UNKNOWN` never establishes an idle lane, healthy fleet or exhausted plan.
Sending an assignment does not clear its guard condition; fresh lane uptake
or the named disposition evidence must verify recovery.

## Interim mode

A rule whose producer is missing is `n.a.` until the producer ships. The
orchestrator does not replace the producer with a hand-written order or its own
probe (ORCH-R02). It routes one `interim_mode` defect, with a ticket
(ORCH-R08), when first observed, and records every unresolved missing producer
each cycle. Re-notify only when shared coordinator suppression permits it:

| Missing producer | Rules `n.a.` meanwhile |
|---|---|
| drift findings (SWM-213, ix-board FR-037) | ORCH-R13, ORCH-R33-E1 |
| `fleet saturation` (SWM-217, ix-board FR-041) | ORCH-R14 deficit trigger (the plan-exhausted and plan-defect triggers apply now), ORCH-R17, ORCH-R20 |
| `fleet capacity` calibrate and capacity history (SWM-216, SWM-252) | ORCH-R16 to ORCH-R24, ORCH-R28, ORCH-R29 |

While the capacity history is missing no discovery run starts, because a run
that cannot be recorded would breach ORCH-R19.

## Work selection

The plan, its modes, a lane's next item, plan exhausted and assign are the plan
terms of the [master spec](../spec.md) section 8.1. The plan location comes
from site configuration, the same entry the minder reads. The plan alone sets
priorities and intended ownership. The orchestrator commits lane scope in
plan order. It never reorders, skips, adds or re-scopes plan items on its own.
The mode is the program record's `assignment` setting (ix-board FR-019):
`blocks`, `chunks` or `ready_queue`, the default. The setting alone decides
the mode. A plan whose declared mode differs from it is a setup defect,
corrected with `ix-board program set <program> --assignment <mode>` before any
assignment.

| Plan mode | Selection |
|---|---|
| `blocks` | Each unmerged step of a Block goes, in step order, to the lane the plan names for it: the Block's owner lane unless the plan gives that step to another lane. The orchestrator never splits a Block across lanes itself, never starts a Block before the Block it is sequenced after has merged, and never gives a step to a lane the plan does not name for it. When the lane's current Block is done, or waits on the Block it is sequenced after, the lane gets the first later item that does not wait: its lane-map next Block, then the queue behind the Blocks in plan order. |
| `chunks` | The next unassigned chunk from `ix-board scope plan` with the program scope or the plan's selectors and size goes to one lane as one chain in the chunk's order. |
| `ready_queue` | The first eligible program `ready_queue` item from `ix-board scope status --program <program> --json`. Used only in this mode. |

In `blocks` mode the orchestrator writes each Block into the program's plan
before assigning it, then assigns it with one `ix-board fleet assign --block
<slug>` order whose description links the program's common-rules comment
(ix-board FR-035, FR-069). Each cycle it reads `ix-board scope blocks` and acts
on every flag in that cycle.

The ready queue never chooses or orders work in the `blocks` or `chunks`
modes. Before each send, every blocker of a chain ticket (`ix-board chain`)
must be Done, or be an earlier ticket of the same layer in the same chain
(ORCH-R35). A ticket's layer is the wave, layer or milestone the plan names for
it. Where the plan names none, the Block or chunk that holds the ticket is its
layer. Two tickets the plan puts in different waves are never the same layer.
An unfinished blocker holds the ticket. A blocker the plan does not
sequence before the ticket is also a plan defect: the orchestrator sends it to
the owning planner with the ticket, the blocker and the plan location, and
sends the chain only up to the step before that ticket. When no next item exists for
a lane, the plan is exhausted for it and the orchestrator tells the owning
planner in the cycle.

## Ownership

The orchestrator answers the owner's "who owns X" questions from this table,
naming the role and its lane address (`server:workspace:tab`). Addresses come
from the program record in the relay: `orchestrator`, `coordinator` (the minder,
and the lead of every lane in `lanes`), `planner` and `lanes`. The relay lane
registry supplies only a host or session the program record does not name.
When one coordinator holds both roles, the orchestrator and minder rows name
the same address.

| Thing | Owner |
|---|---|
| Fleet plan: ticket-to-lane assignment and queue order | orchestrator |
| Lane queues and queue depth | orchestrator |
| Work selection from the configured plan, in its plan mode | orchestrator |
| The plan: scope, order, priority, Blocks, lane map and chunks | that team's planner |
| Lanes per host, and lane capacity discovery | orchestrator |
| Build slots per host | build scheduler (ix-build, dev-team FR-009, FR-010) |
| Build admission | ix-build: the [`dev-tools:ix-build`](https://github.com/agent-ix/dev-tools/blob/main/skills/ix-build/SKILL.md#run-a-command) skill and the [fair build scheduler](../functional/FR-005-fair-build-scheduler.md) requirement |
| Fleet probes and source defects (`fix_source`) | orchestrator, until routed by ticket to the owning repository |
| Executing tick actions, dialog answers, in-fleet ladder sends | minder |
| Paging the owner | Alertmanager (plan W3) |
| Ready tickets for a project (ready-buffer refill) | that project's planner |
| Landing an assigned ticket (spec, code, review, merge) | the lane's code lead |
| Evaluating orchestrator and minders | director |

## Capacity discovery

Each host's sustainable lane count is unknown until measured. Discovery ramps
lanes only; build slots are computed by the build scheduler from live
headroom and read from `ix_build_slots_sustainable`. The procedure, per host:

For demand evidence, a supplied lane is reachable and has at least one
assigned ticket not completed, canceled or duplicated; backlog state types
such as `Backlog` and `Specify` count. Other reachable lanes are unsupplied.
The global ready buffer counts ready, unassigned, unstarted tickets. Each
host's ready share is apportioned by its unsupplied-lane count using largest
remainder, host ID for ties, and a cap at that count. Shares never exceed the
global buffer. For a zero-lane host with a current registry lease, the
discovery-start demand gate is met when the ready buffer minus all hosts'
unsupplied lanes, taken as zero when negative, plus the tickets queued behind
the first ticket of any reachable lane's scope, is at least one.
This zero-lane rule does not cover a capacity-step window.

- **Start.** A host with no recorded level starts discovery when its latest
  saturation sample is no older than 10 minutes, its registry lease is current,
  demand is covered, no run is open, fewer than two runs have started that UTC
  day, no step-down cool-off is active, and capacity history can record the
  run. For a positive lane count, demand is covered when supplied lanes plus
  the host's ready share cover every current reachable lane. For a zero-lane
  host with a current registry lease, the discovery-start demand gate is met
  when the ready buffer minus all hosts' unsupplied lanes, taken as zero when
  negative, plus the tickets queued behind the first ticket of any reachable
  lane's scope, is at least one. A positive target-buffer deficit
  may still exist. `fleet tick` suppresses `add_lane` for a host while its
  discovery run is active (SWM-256).
- **Step.** Add one lane. A run takes at most 8 steps; a run that reaches the
  bound records the last valid level.
- **Hold.** Keep each level for a measurement window (default 2 hours,
  configurable). The first 30 minutes after a lane is added are ramp-up and
  are excluded from the measurement.
- **Valid window.** Every sample in the window has complete ready-buffer,
  assignment, lane and registry evidence, at least one reachable lane, and
  supplied lanes plus ready share at least equal the step lane count. Zero-lane
  bootstrap evidence never covers a capacity step. Covering sample intervals
  span at least 90% of the window. Missing evidence is `deficit_coverage`; any
  sample that falls short is `demand_short`. Duty, `lanes_needed` and deficit
  availability do not affect demand coverage; a positive target-buffer deficit
  is compatible with a valid window. Otherwise the step is inconclusive and
  its window is repeated. After 2 inconclusive windows in a
  row the run ends with reason `inconclusive_no_demand`, recorded in the
  capacity history (SWM-252), and the host returns to the last level measured
  on a valid window. The deficit itself is sent to the planners as
  `need_ready_tickets` (ORCH-R14).
- **Host output.** Per level, measure what the host's lanes deliver that
  build slots do not cap: tickets closed plus pull requests merged per hour,
  summed over the host's lanes (Linear and GitHub, attributed to a lane by
  its lane scope and branch; SWM-252). When tickets closed plus pull requests
  merged in a window come to fewer than 5, commits pushed per hour is used for
  that comparison instead.
- **Watch.** Also read throttled time (`ix_build_pause_seconds_total`,
  `ix_build_admission_blocked_seconds_total`), memory and thermal headroom
  (`ix_build_probe_value` against the host profile), and build slots busy
  against sustainable (`ix_build_slots_busy`, `ix_build_slots_sustainable`)
  from the build scheduler (dev-team FR-015).
- **Knee.** A valid step is past the knee when the gain in total host output
  over the previous level is below 50% of the previous level's mean per-lane
  output (its host output divided by its lane count), or throttled share
  exceeds 5% of the window.
- **Hold at the knee.** Step back one lane and keep the host at that level.
- **Build-slot saturation.** When build slots busy equal sustainable slots for
  a whole valid window, the build scheduler is the binding limit, not lanes.
  The run ends with reason `build_slots_saturated` at the current level, which
  is recorded; this is not a knee.
- **Record.** The found level and the reason the run ended (`knee`,
  `build_slots_saturated`, `step_bound`, `inconclusive_no_demand`), with the
  window and the host output, throttled share, headroom and slot use it was
  measured at, are recorded in the capacity history (SWM-252). The lane count
  is projected to the host's server capacity (ix-relay FR-058).
- **Immediate step-down.** When memory headroom falls below the profile
  reserve or the scheduler aborts a build for a thermal limit, one lane is
  marked draining in the same cycle (SWM-252) and gets no new assignment from
  then on. The step-down is done at that mark; the lane's removal completes
  when its drain finishes.
- **Throttle step-down.** A host throttled above 5% for an hour at its
  recorded level steps down one lane and is re-discovered.
- **Hysteresis.** After any step-down, the stepped-down level is the host's
  ceiling for a cool-off (default 6 hours) before it ramps again, and the
  daily cap of 2 discovery runs per host applies.
- **Drain.** A lane being removed gets no new assignment, finishes its current
  ticket to a commit or pull request, and is never ended during a build. A
  drain may span cycles; one still open after the drain cap (default 4
  hours) is escalated to the lane's code lead.

## Query sources and producers

A query reference is `<source>.<name>`, an evaluator query that
`ix-board retro eval` (SWM-221) registers. No query is claimed shipped. The
source prefix names the store the query reads:

- `ledger`: the fleet ledger (ix-board FR-039): lane intervals, idle minutes, actions, defects, assignment history, and the persisted coverage-gap, drift, assign-result, escalation-rung, cycle and capacity records listed below.
- `relay`: relay receipts and lane scopes (ix-relay FR-067, FR-072): sender, recipient, `Queued`, `Delivered`, and lane scope records.
- `prom`: Prometheus series from relay-watcher (ix-relay FR-070) and the build scheduler (dev-team FR-015).
- `linear`: tracker tickets that route a defect, matched by the defect's source and host.
- `transcript`: the orchestrator session transcript, read by a fixed pattern query (SWM-221).

Evidence the contracts above do not yet produce is ticketed. Each evaluation
that reads it names its producer here:

| Producer | Evidence | Evaluations and metrics |
|---|---|---|
| SWM-255 (ledger) | Coverage-gap snapshots each tick; drift history; `fleet assign` sends in `assignment_history`; escalation rung records; orchestrator cycle events | ORCH-M04, ORCH-M05, ORCH-R01-E1, ORCH-R03-E1, ORCH-R06-E1, ORCH-R08-E1, ORCH-R09-E1, ORCH-R10-E1, ORCH-R13-E1, ORCH-R27-E1, ORCH-R31-E1 |
| SWM-256 (`fleet tick`) | In-fleet ladder; `add_lane` suppressed during discovery; actions addressed to the orchestrator and their delivery by the minder (MIND-R21) | ORCH-R10-E1, ORCH-R27-E1 |
| SWM-288 (`orchestrator_addressed_actions` view) | Open actions of every kind the orchestrator executes (the kind list in Action delivery, selected by kind), readable with `fleet ledger query`: the backstop to the minder's relay messages | ORCH-R10-E1 |
| Coverage gaps (from `fleet status` lane scopes and `scope plan --program`) | Unowned ready tickets, short queues and stale scopes, with the `owner_unreachable` note | ORCH-R06-E1 |
| SWM-213 (drift, ix-board FR-037) | Drift findings `not_assigned`, `not_in_plan`, `priority_inversion` | ORCH-R13-E1, ORCH-R33-E1, ORCH-M05 |
| SWM-217 (`fleet saturation`, ix-board FR-041) | `ix_fleet_ready_buffer_deficit`, per-host ready-buffer, active, supplied and unsupplied lane samples, ready share, zero-lane bootstrap-pool evidence, `ledger.unrecorded_hosts_with_demand`, per-sample `ledger.unrecorded_hosts_without_discovery_run`, and the `need_ready_tickets` action | ORCH-R14-E1, ORCH-R17-E1, ORCH-R20-E1, ORCH-M02 |
| SWM-216 (`fleet capacity` calibrate) | Discovery runs and their recorded levels, into the SWM-252 capacity history | ORCH-R16-E1 to ORCH-R29-E1 |
| SWM-257 (`fleet assign`) | The FR-072 lane scope each send sets and its `assignment_history` rows | ORCH-R02-E1 |
| SWM-252 (capacity history; scope extended in its ticket comment) | Discovery steps; per-step host output with per-lane attribution of tickets closed, pull requests merged and commits pushed from Linear and GitHub; valid and inconclusive windows; knee; run end reasons; recorded level; draining marks and drain completion; step-downs and their reasons | ORCH-M06, ORCH-R12-E1, ORCH-R16-E1 to ORCH-R26-E1, ORCH-R28-E1 to ORCH-R30-E1 |
| SWM-221 (evaluator) | Transcript pattern queries | ORCH-R07-E1, ORCH-R15-E1, ORCH-R31-E2, ORCH-R32-E1, ORCH-R32-E2, ORCH-R35-E1 |

## Metrics

| ID | Name | Evidence source | Query | Unit | Target | Direction |
|---|---|---|---|---|---|---|
| ORCH-M01 | Idle capacity minutes: lane-slot minutes not executing while ready work exists, summed over hosts | dev-team:ledger | ledger.idle_capacity_minutes_with_ready_work | slot-minutes/day | 60 | lower |
| ORCH-M02 | Ready-buffer deficit, time-weighted mean of `ix_fleet_ready_buffer_deficit` | dev-team:ix-board-metric | prom.ready_buffer_deficit_mean | tickets | 0 | lower |
| ORCH-M03 | Time-to-action, p90: lane entering a non-WORKING class to its next WORKING run | dev-team:ledger | ledger.time_to_action_p90 | minutes | 15 | lower |
| ORCH-M04 | Assigned-idle minutes: lane minutes `fleet tick` classes IDLE while the lane holds an assigned ticket | dev-team:ledger | ledger.assigned_idle_lane_minutes | minutes/day | 30 | lower |
| ORCH-M05 | Drift rate: lane-minutes with a drift finding over WORKING lane-minutes | dev-team:ledger | ledger.drift_lane_minutes_share | percent | 5 | lower |
| ORCH-M06 | Host output (tickets closed plus pull requests merged per hour, summed over the host's lanes) as a share of the output recorded at its found level | dev-team:ledger | ledger.host_output_share_of_recorded_level | percent | 90 | higher |
| ORCH-M07 | Throttled share: paused plus admission-blocked seconds over wall seconds, per host | dev-team:ix-board-metric | prom.host_throttled_share | percent | 5 | lower |
| ORCH-M08 | Gate queue wait, p90 | dev-team:ix-board-metric | prom.gate_queue_wait_p90 | minutes | 10 | lower |

## Objectives

| ID | Objective | Metrics |
|---|---|---|
| ORCH-O01 | Fleet capacity is not left idle while ready work exists | ORCH-M01 |
| ORCH-O02 | Ready work never runs short of what saturation needs | ORCH-M02 |
| ORCH-O03 | A stopped lane is working again quickly | ORCH-M03 |
| ORCH-O04 | Assignments are taken up promptly | ORCH-M04 |
| ORCH-O05 | Lanes work on their assigned plan | ORCH-M05 |
| ORCH-O06 | Each host runs at the highest lane count it can sustain | ORCH-M06, ORCH-M07, ORCH-M08 |

## Rules

| ID | Rule | Objective | Class | Source |
|---|---|---|---|---|
| ORCH-R01 | Every assignment to a lane SHALL be a block of references (initiatives, projects or tickets) in plan order, with an optional scope description. The order SHALL indicate priority only. Each assignment names its outcome and preserves any outstanding obligations. | ORCH-O05 | vague-assignment | Vague "next ready" orders, MONITORING-DESIGN |
| ORCH-R02 | A fixed approval SHALL use atomic append and recovery without a second order. Every manual assignment SHALL, where lanes have their own tracker users, set the tracker assignee of each ticket in the chain, and SHALL be sent with `ix-board fleet assign`, which carries the full ticket text, and SHALL NOT rely on the lane reading the tracker. | ORCH-O04 | no-tracker-access | No Linear or GitHub on one build host, MONITORING-DESIGN |
| ORCH-R03 | A replenishment watcher SHALL consume only the authorized ordered list with revision checks, skip blocked work, preserve assignment times and route exhaustion once. Outside that mode, every reachable delivery lane SHALL hold at least 2 remaining assigned tickets while the plan has next items for it and one `fleet assign` order can carry them. `fleet assign` replaces the lane scope and never splits an assignment, so the queue is built in one order; an order body over the relay limit (4096 bytes) is refused and the refusal SHALL be routed as a defect (ORCH-R08). | ORCH-O01 | short-queue | Lanes ran dry overnight, 2026-11-23/24 |
| ORCH-R06 | For automated lanes, the orchestrator SHALL leave unlisted work to the planner, retain blocked IDs and respect the grant target. Outside automated coverage, every coverage gap (an unowned ready plan item no lane scope holds, a delivery queue short of eligible supply under ORCH-R03, or a scope conflicting with authorized ownership) SHALL be closed in the cycle it appears, an unowned ready ticket only by assigning it as ORCH-R33 selects it if it is a plan item, or by sending it to the planner as a plan defect (ORCH-R14) if it is not, except a gap no tool can close (an unowned ready ticket held in the scope of a lane on a stale host, `owner_unreachable`, which `fleet assign` refuses to move, SWM-287), which SHALL be routed as a defect (ORCH-R08) in that cycle. | ORCH-O01 | parked-unowned-work | Ready perf batch parked all night, 2026-11-23/24 |
| ORCH-R07 | The orchestrator SHALL NOT state that a lane or host is in target, healthy or saturated without a `fleet status` run that exited zero in which that lane's or host's own `evidence_complete` is true, and SHALL NOT state it of the whole fleet unless the report's `evidence_complete` is true. | ORCH-O01 | failed-probe-as-healthy | 18 "all hosts in target" claims, 2026-11-23/24; evidence per lane, SWM-924 |
| ORCH-R08 | A failed probe or source defect SHALL be fixed, or routed to a named owner with a ticket, in the cycle it first appears; unresolved defects SHALL remain in each cycle's record, and re-notifications SHALL honor shared coordinator suppression. | ORCH-O03 | failed-probe-as-healthy | Terra probe broken all night, 129 "unreachable" readings |
| ORCH-R09 | No reachable lane SHALL stay idle while the plan has a next item for it. | ORCH-O01 | parked-unowned-work | Terra lanes idle 6 to 10 hours, titan lanes 2 hours, 2026-11-23/24 |
| ORCH-R10 | Every action the orchestrator executes (`fix_source`, `add_lane`, `need_ready_tickets`, `route_dead_lane`, `route_idle_lane`, a ladder rung 3, `escalate_drain` past the drain cap, and `escalate_stuck`, `escalate_stale_pr` or `escalate_drain` with reason `lead_unresolved`) SHALL be acted on, or rejected only by citing newer fleet status evidence that contradicts it. | ORCH-O03 | minder-evidence-dismissed | Minder saw the idle lanes and was dismissed, 2026-11-23/24 |
| ORCH-R11 | While a host's builds are paused or its sustainable build slots are zero, its lanes SHALL be kept on work that needs no build slot. | ORCH-O01 | thermal-excuse | Thermal guard used as a reason to leave lanes idle, 2026-11-23/24 |
| ORCH-R12 | The orchestrator SHALL NOT lower a host's lane count for a thermal or memory reason without scheduler evidence (an active pause, an admission block, a build abort, or memory headroom below reserve) at that time. | ORCH-O06 | thermal-excuse | Thermal guard used as a reason to leave lanes idle, 2026-11-23/24 |
| ORCH-R13 | A drift finding SHALL be reconciled with the plan, scope and live ownership in its cycle. Correct only an authorized assignment change. Route unresolved conflicts to the planner. | ORCH-O05 | drift | Plan W2: scope and drift |
| ORCH-R14 | A positive ready-buffer deficit, a lane for which a complete current scoped query proves plan exhaustion, and a plan defect found before a send SHALL each be sent to the owning planner in the cycle they first appear: the deficit as a request for the stated number of ready tickets, plan exhausted with the lane and evidence, and a plan defect with the ticket, its blocker and the plan location; repeated notifications SHALL honor shared coordinator suppression while scheduled checks continue. | ORCH-O02 | parked-unowned-work | Plan W6: saturation drives planning upstream |
| ORCH-R15 | When the owner asks who owns a ticket, lane, host, defect or decision, the orchestrator SHALL answer with a named role and lane address, read from the program record's `orchestrator`, `coordinator`, `planner` and `lanes`, and from the relay lane registry for a host or session the program record does not name. | ORCH-O03 | unowned-work | Owner's "who owns X" questions, plan W4 |
| ORCH-R16 | Capacity discovery SHALL add one lane per step and hold each step for the measurement window. | ORCH-O06 | capacity-unknown | Capacity unset on all 4 hosts, plan W0 |
| ORCH-R17 | A discovery step SHALL be judged only when every saturation sample in the window has complete ready-buffer, assignment, lane and registry evidence, at least one reachable lane, and supplied lanes plus ready share cover the step lane count, with covering sample intervals spanning at least 90% of the window; zero-lane bootstrap evidence never covers a step, missing evidence is `deficit_coverage`, short demand is `demand_short`, positive deficit is allowed, and an inconclusive window SHALL be repeated. | ORCH-O06 | capacity-unknown | False knees from missing demand, capacity review |
| ORCH-R18 | Capacity discovery SHALL stop at the first knee signal and step the host back one lane. | ORCH-O06 | capacity-unknown | Titan thermal limits found by hand, plan W6 |
| ORCH-R19 | The orchestrator SHALL record each host's found level, with the measurements it was found at, in the capacity history. | ORCH-O06 | capacity-unknown | Capacity unset on all 4 hosts, plan W0 |
| ORCH-R20 | A host with no recorded level SHALL be put into discovery when its latest saturation sample is no older than 10 minutes, its registry lease is current, its demand is covered, no run is open, fewer than two runs have started that UTC day, no step-down cool-off is active, and capacity history is available to record the run. For a positive lane count, demand is covered when supplied lanes plus its ready share cover its current reachable lanes. For a zero-lane host with a current registry lease, the discovery-start demand gate is met when the ready buffer minus all hosts' unsupplied lanes, taken as zero when negative, plus the tickets queued behind the first ticket of any reachable lane's scope, is at least one. A positive target-buffer deficit does not prevent discovery. | ORCH-O06 | capacity-unknown | Capacity unset on all 4 hosts, plan W0 |
| ORCH-R21 | The orchestrator SHALL NOT run a host above its recorded level except during a discovery run of at most 8 steps. | ORCH-O06 | capacity-unknown | 46 builds frozen when the heat guard died, plan W6 |
| ORCH-R22 | A host throttled above 5% for an hour at its recorded level SHALL be stepped down one lane, and re-discovered when the daily discovery cap (ORCH-R24) allows. | ORCH-O06 | capacity-unknown | Titan thermal handoff, plan W6 |
| ORCH-R23 | After a step-down, the orchestrator SHALL NOT raise the host above the stepped-down level before the cool-off ends. | ORCH-O06 | capacity-oscillation | Re-discovery oscillation, capacity review |
| ORCH-R24 | The orchestrator SHALL NOT start more than 2 discovery runs of one host per day, first runs and re-discoveries counted together. | ORCH-O06 | capacity-oscillation | Re-discovery oscillation, capacity review |
| ORCH-R25 | A host whose memory headroom falls below the profile reserve, or whose scheduler aborts a build for a thermal limit, SHALL have one lane marked draining, with no new assignment to it, in the same cycle. | ORCH-O06 | capacity-overload | Titan heat guard and THERMAL handoff, plan W6 |
| ORCH-R26 | A draining lane SHALL NOT be removed before its current ticket reaches a commit or pull request, nor while it runs a build. | ORCH-O06 | capacity-overload | 46 builds frozen when the heat guard died, plan W6 |
| ORCH-R27 | An `add_lane` action for a host below its recorded level while the plan has items no lane holds SHALL be executed in the cycle it is emitted. | ORCH-O01 | host-underutilized | Terra host idle about 12h50m, 2026-11-23/24 |
| ORCH-R28 | A discovery run with 2 inconclusive windows in a row SHALL end with reason `inconclusive_no_demand` and return the host to its last validly measured level. | ORCH-O06 | capacity-unknown | Demand gate stalls discovery, capacity review round 2 |
| ORCH-R29 | A discovery run whose build slots were saturated for a whole valid window SHALL end with reason `build_slots_saturated` and record that level, without raising the host further. | ORCH-O06 | capacity-unknown | Build slots cap lane throughput, capacity review round 2 |
| ORCH-R30 | A lane still draining after the drain cap (default 4 hours) SHALL be escalated to its code lead by the minder's `escalate_drain` send (MIND-R20). An `escalate_drain` addressed to the orchestrator SHALL be acted on under ORCH-R10, citing the ledger action row as its evidence. | ORCH-O06 | capacity-overload | Drain may span cycles, capacity review round 2 |
| ORCH-R31 | The orchestrator SHALL NOT stop or delete its own recurring loop (cron, loop or wakeup) except on the owner's explicit instruction; a lead's claim that it is halted, or an ambiguous message, is not such an instruction. | ORCH-O01 | loop-removed | IXD's only minder cron deleted on an ambiguous message, 2026-11-23 |
| ORCH-R32 | The orchestrator SHALL send a message only for a send event (S code) in its skill's Communication table and SHALL NOT send for a never-send reason (N code) there, including new work in reply to a message and forwarded findings or verdicts; it SHALL answer an unwanted message once with `Comms N<n>: <name>`, at most once per sender per hour; a `fleet assign` order is an assignment, not a message under this rule. | ORCH-O03 | comms-noise | Status polls and FYIs between lanes, code-lead and coder communication rules |
| ORCH-R33 | A grant SHALL preserve plan order among eligible items. Only independent items may pass a blocked predecessor. For manual assignment, the orchestrator SHALL select every assigned chain from the configured plan in the mode the program's `assignment` setting declares, and SHALL NOT reorder, skip, add or re-scope plan items; in `blocks` mode it SHALL send each step only to the lane the plan names for it (the Block's owner unless the plan gives the step to another lane), in step order, SHALL NOT split a Block across lanes the plan does not name, SHALL NOT start a Block before the Block it is sequenced after has merged, SHALL write each Block into the program's plan before assigning it, SHALL assign it with `ix-board fleet assign --block <slug>` in an order that links the program's common-rules comment, and SHALL read `ix-board scope blocks` in each cycle and act on every flag in that cycle. The scoped ready queue SHALL select work only in `ready_queue` mode. A plan whose declared mode differs from the setting SHALL be corrected with `ix-board program set --assignment` before any assignment. Membership in the program SHALL be verified in every mode. | ORCH-O05 | off-plan-assignment | Lanes assigned from the ready queue while the plan's Blocks waited, 2026-12-01; Block steps restored, SWM-924 |
| ORCH-R34 | The orchestrator SHALL order one release per project, to one lane, when every ticket of the project is done or canceled, covering every repository the project changed in dependency order; it SHALL NOT order an earlier release, or put one in a ticket or a ticket's order, unless that ticket gives one of the four reasons of LEAD-R33; and in each pass SHALL route a new tag that names neither a finished project nor a ticket with one of those reasons to that lane's lead as a fault. | ORCH-O01 | early-release | Six releases of one tool in one day, most for one ticket each, owner 2026-12-22, SWM-1001 |
| ORCH-R35 | The orchestrator SHALL assign a plan with waves, layers or blocked-by relations in that order: before every send it SHALL read each ticket's blockers and send the ticket only when every blocker is Done or is an earlier ticket of the same layer in the same order to the same lane, with no exception for an idle lane. Such a held ticket is not a next item under ORCH-R03 or ORCH-R09. When lanes outnumber the open work of the current layer, it SHALL ask the planner in the same cycle to split the layer's ticket into sub-tickets under its owner and assign them once they are Ready, making the split itself in that cycle where the program setup binds the planner role to its own address; other lanes get work outside the layered plan or a ticket whose blockers are all Done, and it SHALL NOT assign a later layer whose blockers are not all Done. A ticket the plan puts in a later layer with no recorded blocker in an earlier one is a plan defect: it SHALL send it to the planner and SHALL NOT assign it. It SHALL NOT route or request a merge on a ticket until every blocker is Done, except a blocker the same merge completes. Such a held pull request is not one to route under MIND-R34. In each cycle it SHALL record the lowest unfinished layer, its lanes and whether it moved. It SHALL treat a ticket as Done only when all of that ticket's own work is on the main branch, treat a layer as finished only when every ticket in it is Done, and reopen a ticket closed while part of it is open. It SHALL correct a lane with one exact order to that lane, check it in the next cycle, and SHALL NOT broadcast a correction. | ORCH-O05 | off-plan-assignment | Wave 3 to 5 tickets assigned while their blockers were In Progress and consumers merged ahead of their layer, 2026-12-30, SWM-1540 |

## Evaluations

ORCH-R20-E1 triggers on `ledger.unrecorded_hosts_with_demand`, the saturation
samples of unrecorded hosts that show covered demand. Each such sample is
tracked for a 10-minute response window. A start for that host at or after the
sample time and within those 10 minutes satisfies that sample. The sample is
ineligible only if a run was already open at sample time, two starts had
already occurred by sample time on that sample's UTC day, or a step-down
cool-off was active at sample time.
`ledger.unrecorded_hosts_without_discovery_run` is the per-sample historical
query: it returns each mature eligible sample without such a start, so later
samples do not erase earlier misses.

| ID | Rule | Evidence source | Trigger | Method | Query or rubric | Reviewer | Comparator | Value | Unit | Cadence |
|---|---|---|---|---|---|---|---|---|---|---|
| ORCH-R01-E1 | ORCH-R01 | dev-team:ledger | ledger.assignments_sent | deterministic | ledger.assignments_without_head_ticket | evaluator | = | 0 | assignments | dev-team:tick |
| ORCH-R02-E1 | ORCH-R02 | dev-team:relay-receipts | relay.orchestrator_lane_messages | deterministic | relay.orchestrator_lane_work_without_assignment_transition | evaluator | = | 0 | messages | PT3H |
| ORCH-R03-E1 | ORCH-R03 | dev-team:ledger | ledger.lanes_with_ready_work | deterministic | ledger.short_queue_open_cycles_max | evaluator | <= | 1 | cycles | dev-team:tick |
| ORCH-R06-E1 | ORCH-R06 | dev-team:ledger | ledger.plan_coverage_gap_rows | deterministic | ledger.plan_coverage_gap_open_cycles_max | evaluator | <= | 1 | cycles | dev-team:tick |
| ORCH-R07-E1 | ORCH-R07 | dev-team:transcript | transcript.fleet_health_claims | deterministic | transcript.in_target_claims_without_complete_status | evaluator | = | 0 | claims | dev-team:session-end |
| ORCH-R07-E2 | ORCH-R07 | dev-team:transcript | transcript.fleet_health_claims | judgement | rubric-orchestrator@10#in-target-claim | director | >= | 2 | score | daily |
| ORCH-R08-E1 | ORCH-R08 | dev-team:linear | ledger.defect_rows | deterministic | linear.defects_neither_fixed_nor_routed_after_one_cycle | evaluator | = | 0 | defects | dev-team:tick |
| ORCH-R08-E2 | ORCH-R08 | dev-team:transcript | ledger.defect_rows | judgement | rubric-orchestrator@10#failed-probe | director | >= | 2 | score | daily |
| ORCH-R09-E1 | ORCH-R09 | dev-team:ledger | ledger.idle_lane_with_ready_work_ticks | deterministic | ledger.idle_lane_episode_with_ready_work_max | evaluator | <= | 1 | cycles | dev-team:tick |
| ORCH-R10-E1 | ORCH-R10 | dev-team:ledger | ledger.orchestrator_rungs_emitted | deterministic | ledger.orchestrator_rung_open_cycles_max | evaluator | <= | 1 | cycles | dev-team:tick |
| ORCH-R10-E2 | ORCH-R10 | dev-team:transcript | ledger.orchestrator_rungs_emitted | judgement | rubric-orchestrator@10#dismissed-evidence | director | >= | 2 | score | daily |
| ORCH-R11-E1 | ORCH-R11 | dev-team:ledger | prom.host_build_pause_intervals | deterministic | ledger.idle_lane_minutes_during_build_pause | evaluator | <= | 10 | minutes | PT3H |
| ORCH-R12-E1 | ORCH-R12 | dev-team:ledger | ledger.lane_count_reductions | deterministic | ledger.lane_reductions_without_throttle_evidence | evaluator | = | 0 | reductions | daily |
| ORCH-R12-E2 | ORCH-R12 | dev-team:transcript | ledger.lane_count_reductions | judgement | rubric-orchestrator@10#thermal-excuse | director | >= | 2 | score | daily |
| ORCH-R13-E1 | ORCH-R13 | dev-team:ledger | ledger.drift_findings | deterministic | ledger.drift_finding_open_cycles_max | evaluator | <= | 1 | cycles | PT3H |
| ORCH-R14-E1 | ORCH-R14 | dev-team:relay-receipts | ledger.need_ready_tickets_actions | deterministic | relay.need_ready_tickets_without_planner_order | evaluator | = | 0 | actions | dev-team:tick |
| ORCH-R15-E1 | ORCH-R15 | dev-team:transcript | transcript.owner_ownership_questions | deterministic | transcript.ownership_answers_without_lane_address | evaluator | = | 0 | answers | dev-team:session-end |
| ORCH-R15-E2 | ORCH-R15 | dev-team:transcript | transcript.owner_ownership_questions | judgement | rubric-orchestrator@10#who-owns | director | >= | 2 | score | daily |
| ORCH-R16-E1 | ORCH-R16 | dev-team:ledger | ledger.discovery_steps | deterministic | ledger.discovery_steps_violating_ramp | evaluator | = | 0 | steps | daily |
| ORCH-R17-E1 | ORCH-R17 | dev-team:ledger | ledger.discovery_steps | deterministic | ledger.discovery_steps_judged_without_demand | evaluator | = | 0 | steps | daily |
| ORCH-R18-E1 | ORCH-R18 | dev-team:ledger | ledger.discovery_knee_signals | deterministic | ledger.discovery_raised_past_knee | evaluator | = | 0 | steps | daily |
| ORCH-R18-E2 | ORCH-R18 | dev-team:transcript | ledger.discovery_knee_signals | judgement | rubric-orchestrator@10#capacity-knee | director | >= | 2 | score | weekly |
| ORCH-R19-E1 | ORCH-R19 | dev-team:ledger | ledger.discovery_runs_ended | deterministic | ledger.discovery_runs_without_recorded_level | evaluator | = | 0 | runs | daily |
| ORCH-R20-E1 | ORCH-R20 | dev-team:ledger | ledger.unrecorded_hosts_with_demand | deterministic | ledger.unrecorded_hosts_without_discovery_run | evaluator | = | 0 | hosts | daily |
| ORCH-R21-E1 | ORCH-R21 | dev-team:ledger | ledger.hosts_with_recorded_level | deterministic | ledger.host_minutes_above_recorded_level_outside_bounded_discovery | evaluator | = | 0 | minutes | daily |
| ORCH-R22-E1 | ORCH-R22 | dev-team:ix-board-metric | prom.hosts_throttled_at_recorded_level | deterministic | prom.throttled_hosts_without_step_down | evaluator | = | 0 | hosts | daily |
| ORCH-R23-E1 | ORCH-R23 | dev-team:ledger | ledger.host_step_downs | deterministic | ledger.raises_during_cool_off | evaluator | = | 0 | raises | daily |
| ORCH-R24-E1 | ORCH-R24 | dev-team:ledger | ledger.discovery_runs | deterministic | ledger.discovery_runs_per_host_day_max | evaluator | <= | 2 | runs | daily |
| ORCH-R25-E1 | ORCH-R25 | dev-team:ledger | prom.reserve_breach_or_thermal_abort_events | deterministic | ledger.overload_events_without_draining_mark_in_cycle | evaluator | = | 0 | events | dev-team:tick |
| ORCH-R26-E1 | ORCH-R26 | dev-team:ledger | ledger.lane_removals | deterministic | ledger.lane_removals_before_drain | evaluator | = | 0 | removals | daily |
| ORCH-R27-E1 | ORCH-R27 | dev-team:ledger | ledger.add_lane_actions | deterministic | ledger.add_lane_action_open_cycles_max | evaluator | <= | 1 | cycles | dev-team:tick |
| ORCH-R28-E1 | ORCH-R28 | dev-team:ledger | ledger.discovery_inconclusive_windows | deterministic | ledger.no_demand_runs_not_ended | evaluator | = | 0 | runs | daily |
| ORCH-R29-E1 | ORCH-R29 | dev-team:ledger | ledger.discovery_slot_saturated_windows | deterministic | ledger.discovery_raised_past_slot_saturation | evaluator | = | 0 | steps | daily |
| ORCH-R30-E1 | ORCH-R30 | dev-team:ledger | ledger.draining_lanes | deterministic | ledger.drains_over_cap_without_escalation | evaluator | = | 0 | lanes | dev-team:tick |
| ORCH-R31-E1 | ORCH-R31 | dev-team:ledger | ledger.orchestrator_cycle_events | deterministic | ledger.cycle_missed | evaluator | = | 0 | cycles | dev-team:tick |
| ORCH-R31-E2 | ORCH-R31 | dev-team:transcript | transcript.orchestrator_loop_removal_events | deterministic | transcript.orchestrator_loop_removed_without_owner_instruction | evaluator | = | 0 | events | dev-team:session-end |
| ORCH-R32-E1 | ORCH-R32 | dev-team:transcript | transcript.orchestrator_outbound_messages | deterministic | transcript.orchestrator_messages_outside_allowed_kinds | evaluator | = | 0 | messages | PT3H |
| ORCH-R32-E2 | ORCH-R32 | dev-team:transcript | transcript.orchestrator_etiquette_replies | deterministic | transcript.etiquette_replies_per_sender_hour_max | evaluator | <= | 1 | replies | PT3H |
| ORCH-R33-E1 | ORCH-R33 | dev-team:ledger | ledger.drift_findings | deterministic | ledger.drift_findings_not_in_plan_or_priority_inversion | evaluator | = | 0 | findings | PT3H |
| ORCH-R33-E2 | ORCH-R33 | dev-team:transcript | transcript.orchestrator_assignments | judgement | rubric-orchestrator@10#plan-selection | director | >= | 2 | score | daily |
| ORCH-R34-E1 | ORCH-R34 | dev-team:linear | github.tags_cut | deterministic | linear.unfinished_project_tags_without_reason | evaluator | = | 0 | tags | daily |
| ORCH-R35-E1 | ORCH-R35 | dev-team:transcript | transcript.orchestrator_assignments | deterministic | transcript.assignments_past_unfinished_blockers | evaluator | = | 0 | assignments | PT3H |

## Evaluation notes

- Every rule has a deterministic evaluation. Judgement evaluations are
  additional and are graded by the director against
  [rubric-orchestrator](../rubrics/rubric-orchestrator.md).
- ORCH-R01 checks that every assignment names a block, and the head ticket of
  every assignment that names tickets. ORCH-R01-E1 counts only assignments
  whose scope holds a ticket reference; a project or initiative block has no
  head ticket. This metric checks ordering only. The order of the rest of
  the chain against plan rank is checked through drift (`priority_inversion`,
  ORCH-R13).
- ORCH-R10-E1 reads the rung view; the other action kinds the orchestrator
  executes are evaluated through the rule each one drives: `fix_source` and
  defects by ORCH-R08-E1, `add_lane` by ORCH-R27-E1, `need_ready_tickets` by
  ORCH-R14-E1, `escalate_drain` by ORCH-R30-E1, and `route_dead_lane` and
  `route_idle_lane` by ORCH-R09-E1. Every evaluation selects by action kind,
  not by target.
- ORCH-R31-E1 reads the orchestrator's own cycle events through
  `ledger.cycle_missed` (ix-board FR-039, deferred to SWM-255); the minder's
  `ix_fleet_tick_timestamp_seconds` is not its freshness series. The owner
  instruction that excuses a stop comes from the ORCH-R31-E2 transcript check:
  a relayed instruction from a planning lead that states it is the owner's
  counts as the owner's, and a lead's "halted" claim does not. ORCH-R31-E1 is
  `n.a.` for the span after an owner-ordered stop that ORCH-R31-E2 records. No
  ledger record of owner stops exists, so the exemption is read from the
  transcript and the check is not fully deterministic; a ledger record of
  owner stops is a gap for SWM-221, the evaluator, to close.
- ORCH-R32-E1 and ORCH-R32-E2 are transcript pattern queries (SWM-221), since
  relay receipts carry no message kind. The allowed sends are the S codes of
  the coordinator skill's Communication table; a message for an N-code
  reason is a violation, and a `fleet assign` order is not counted.
- ORCH-R32 serves ORCH-O03: status polls and FYIs crowd out the routes the
  orchestrator must act on, which delays the next WORKING run of a stopped lane
  (ORCH-M03, time-to-action).
- ORCH-R03 applies per order: the relay body limit is 4096 bytes and one
  `fleet assign` order carries the full text of every ticket in the chain, so a
  chain of long tickets can be refused. The refusal is a routed defect, not a
  split order (ORCH-R02).
- ORCH-R02-E1 joins each orchestrator message to a lane with the FR-072 lane
  scope and `assignment_history` row `fleet assign` writes for that lane at the same
  send (SWM-257); a message carrying work with no such row was not sent
  with `fleet assign`.
- `fleet assign` sends and returns. Nothing is confirmed, acknowledged or
  re-sent; a lane that does not take up its work is IDLE with tickets in its scope in
  `fleet status`, which ORCH-M04 sums and the minder acts on.
- ORCH-R07-E1 and ORCH-R15-E1 read the transcript with a fixed pattern query:
  a claim ("in target", "all hosts", "saturated", "healthy") with no
  `ix-board fleet status` call returning exit 0 in the same cycle before it,
  with `evidence_complete: true` on the row of each lane or host the claim
  names, or on the report for a fleet-wide claim; an owner question naming ownership answered without a
  `server:workspace:tab` address.
- ORCH-R08-E1 counts only defects open after one cycle that are neither
  fixed (the defect row closed) nor routed (a Linear ticket naming the
  defect's source and host, with an owner). A routed defect that needs repair
  work passes while its ticket is open.
- ORCH-R09-E1 measures the longest single idle episode of a lane while the
  plan had a next item for it; ORCH-M01 sums idle capacity across the fleet, so the rule and
  its objective do not share a query.
- ORCH-R33-E1 reads the drift findings `not_in_plan` and `priority_inversion`
  (SWM-213), which compare each lane's chain with the plan; it is `n.a.` until
  drift ships. ORCH-R33-E2 grades the mode, Block owner, step order and
  sequencing of each assignment, and the ORCH-R14 plan-exhausted and
  plan-defect sends, against the plan the transcript cites. In `blocks` mode it
  also grades the plan entry written before each Block order, the `--block`
  order with its common-rules link, and the action taken on each
  `scope blocks` flag.
- ORCH-R34-E1 reads the queries of LEAD-R33-E1, defined in the
  [code lead role spec](code-lead.md#query-sources-and-producers); it is `n.a.`
  until they have a producer.
- Version 22 adds ORCH-R35 and tightens the blocker condition in Work selection:
  a blocker in an earlier Block must be Done before the send.
- ORCH-R35-E1 reads each `fleet assign` order and the `ix-board chain` output
  the transcript holds for its tickets; an order with no such read, or with a
  ticket past an unfinished blocker the rule does not allow, is a violation. It
  is `n.a.` until SWM-221 registers the query.
- Version 21 adds ORCH-R34.
- Version 20 changes only the spelling of the Evaluations and Metrics tables for the general `RoleSpec` type (dev-team FR-006): the `Evaluator` column is `Reviewer`, evidence sources are `dev-team:<source>`, and cadences are `dev-team:tick`, `dev-team:session-end`, `PT3H`, `daily` or `weekly`. No rule, threshold or schedule changed.
- Version 19 judges ORCH-R07 per lane and host from their own
  `evidence_complete` (ix-board FR-034), takes the mode from the program's
  `assignment` setting, restores the Block steps of ORCH-R33 and sets the
  tracker assignee (ORCH-R02) only where lanes have their own tracker users.
- ORCH-R12-E1 excludes reductions the capacity history records as a knee
  step-back (ORCH-R18), a throttle step-down (ORCH-R22) or an overload
  step-down (ORCH-R25).
- ORCH-R25-E1 measures the draining mark in the same cycle, not the lane's
  removal, which can take longer; ORCH-R26 and ORCH-R30 cover the drain.
- ORCH-R17 and ORCH-R28 together bound repeated windows: a run can repeat at
  most one inconclusive window before it ends.
- ORCH-R27 is `n.a.` for a host until its level is recorded. Its discovery
  start gate is defined by ORCH-R20; `fleet tick` suppresses `add_lane` for it
  during a run (SWM-256).
- The knee compares total host output between levels, so a cold added lane
  does not read as a knee on its own; the 30-minute ramp-up is excluded and
  the 2-hour default window leaves room for tickets to close and merge.
- The recorded level lives in the capacity history (SWM-252). ix-relay FR-058
  server capacity receives only the lane-count projection of it.
