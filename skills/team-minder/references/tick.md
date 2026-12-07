# Five-minute tick (MIND-R01–R23)

First run the [coordinator guard](../SKILL.md#coordinator-guard) step. Keep its
findings and suppression state with this tick's evidence. Continue this
committing tick procedure; the Stop adapter does not run it.

The configured plan is the scope file and the lanes' `agent-msg work scope` (see the [program settings table](../../program-setup/SKILL.md#where-each-setting-lives)), including the configured ix-board focus when that is the assigned scope; apply the [scope definition and query rules](../SKILL.md#invocation-and-configuration). Never hard-code focus or initiative names.

Check every assignment in this pass before sending or routing it: it must name a ticket in that scope and cite fresh structured scope query evidence. A stop order names the ticket, its relation to the scope and the reason for stopping; an outside-scope claim explains why with query evidence. Unavailable membership is not proof of exclusion. An assignment without its in-scope source ticket, or an unsupported stop order, is a finding; backlog is never a source. Record the ticket, scope query output, command, UTC observation time and any finding in the tick log. If no scope is set, or no ticket in it is available for a lane, report that to the owner with the query output, any configuration/query failure and a fresh same-pass inventory of open tickets by state, blocker relations, open PRs and lane panes; never fill the lane from outside the scope. Capacity and queue targets apply within the assigned scope.

Record capacity separately from activity. `FULL` means configured coder slots per lane are staffed and per-host CPU/memory targets are met; `UNDER` means safe capacity is unused while the plan has items no lane holds or useful host load can be added; `IDLE` means capacity is available without assigned work/load. In the same tick, ensure `UNDER` and `IDLE` lanes receive their next item from the plan through the orchestrator and route host under-use for correction. Preserve ORCH-R03's minimum of two queued tickets per lane. Missing targets/evidence remain `UNKNOWN`.

### 1. Read fleet status

Run `ix-board fleet status --json` under a 120s timeout (`timeout 120`, `gtimeout 120` on macOS) and keep its exit status, stdout and stderr. Run `ix-board fleet tick --json` and execute its committed actions. These tools are the classification and action source; supplementary verification follows [checkin.md](checkin.md), never a silent replacement (MIND-R08, MIND-R24, MIND-R26).

| Result | Meaning | Action |
|---|---|---|
| 0, `complete: true`, no defects, with scoped rows | Complete evidence; notices may be present | Act on every row. Health claims may cite this run. |
| 0 with no rows, or a scope that matches no row | Scoped coverage unavailable | Route an `empty_fleet` defect to the orchestrator with the scope and `run_ms` (MIND-R02). |
| Any exit with `complete: false`, defects or unavailable scoped evidence | Partial evidence; exit 0 is possible | Act only on supported evidence and route defects (step 2). Do not make health claims. |
| 3 | `[fleet]` configuration refused | Route to the orchestrator as a defect with stderr (MIND-R02). |
| 4, other, timeout, or command missing | No rows | Route to the orchestrator as a defect with the command, status and stderr (MIND-R02). The installed `ix-board` must provide `fleet status` (FR-034) and `fleet tick` (FR-038). |

A quiet report is never health (MIND-R02). The `hosts` summary counts `UNREACHABLE` lanes as not working. `UNKNOWN` is never `IDLE`; inspect its pane first and emit or execute `investigate_lane`. Never push work to an unknown lane. `STALE-ORDER` is the `stale_order` flag on a row, not a class. A contradiction is a fleet tool fault: report it on the project, not as a lane fault. Only `defects` affect row trust; `notices` describe known permanent or informational states and do not make the run incomplete.

### 2. Route every defect

Route each new `defects` condition to its owner (MIND-R02). Retain every
unresolved defect in the tick record, including suppressed re-notifications.
Cite `kind`, `source`, `host`, `lane`, `reason` and `run_ms` (MIND-R16).

| Defect | Action |
|---|---|
| `UNKNOWN` row or a lane-scoped evidence defect on a reachable host | Execute `investigate_lane`: inspect the pane first, record what it shows, and never push work. A contradiction is reported as an ix-board project tool fault, not as a lane fault (MIND-R01, MIND-R02). |
| `missing_host`, `stale_host_registry`, `host_lane_list_absent` | Route to the orchestrator as a host defect. Its lanes stay `UNREACHABLE`; they are handled through the host defect, not as idle lanes (MIND-R02). |
| `host_hook_events_absent` | Route to the orchestrator as a host defect. The host is reachable, so its lanes are still acted on by class in step 3 (MIND-R02, MIND-R09). |
| `relay_activity_absent`, `lane_registry_absent`, `series_absent`, `series_naming_unverified`, `clock_skew`, and `stale_source` or `unreadable_source` naming no lane | Route to the orchestrator as a source defect (MIND-R02). |

Do not route `notices` as defects. A `contradiction` defect is a fleet tool fault and is reported against the ix-board project with its source, rule, host and bounded sample; it does not make the lane itself faulty.

A persistent defect keeps its existing ticket and owner. Honor the shared
coordinator suppression state before re-notifying; new observation timestamps
do not create a new condition. Deliver each distinct committed fleet action or
ladder rung once (MIND-R05). A guard cooldown never consumes its initial send.

Route the remaining interim gaps once as `interim_mode` (MIND-R02), retain them
in every tick record, and honor shared suppression before re-notifying:

| Gap | Rule not yet met | Producer |
|---|---|---|
| Ladder state in `~/.local/state/dev-team/<program>/ladder.jsonl`, not the ledger | MIND-R04, MIND-R05 | SWM-255 |
| Dialog answers in `~/.local/state/dev-team/<program>/answers.jsonl`, not the answer log | MIND-R12 | SWM-258 |
| Escalations carry a condition key, not a ledger action id | MIND-R16 | SWM-255 |
| Lead waits and PR tripwires are read from `fleet status` and `gh`, not emitted by `fleet tick` | MIND-R22, MIND-R23 | none yet (file a ticket with the first routed instance) |

### 3. Act on every row

Apply MIND-R27 to every proposed send: direct lane messages are limited to ownership conflicts, criterion changes, cross-repository ordering and a 60-minute no-artifact stall. Route other pushes, resends, wait/tripwire defects and worker rungs to the configured lead or orchestrator with the original target and evidence. Standing-order dialog answers remain governed by MIND-R11–R14; blocked lanes receive no relay input. Record the scope redirect, preserving the action id.

Execute the action for every row before the next tick, even if your own reading suggests the lane is working (MIND-R09).

When a lane reports waiting for build admission, use the shared `ix-build`
queue state as the source of that wait. If a scheduled check must be launched,
use the PATH `cargo` shim or
`ix-build run --class <must-fix|point|block|periodic> -- cargo ...`.
Admission charges each lease cap against the sum of active lease caps and the
configured memory budget in `lease_accounted` mode. Do not launch a competing
Cargo command through a project wrapper. Never pause, hold, drain, reorder or
change a host queue or its policy. A build queued over 10 minutes is a blocker.
Route it in this tick to its lane (MIND-R33). The lane resubmits it smaller
(fewer units, less memory or another class) or on a host with capacity.

The status classes are `WORKING`, `WAITING(tool|build|child)`, `BLOCKED(reason)`, `STUCK`, `LOOP`, `IDLE`, `DEAD`, `UNREACHABLE` and `UNKNOWN(reason|contradiction)`. `stale_order` and `unreported_branch` are separate flags; neither changes the class.

Record `unreported_branch` with the lane evidence in the tick report. The flag does not itself change the class or authorize a push.

| Class or action | Action |
|---|---|
| `WORKING` | None. |
| `IDLE` with a remaining ticket on its assignment list | The turn is closed and all work facts are known. Push the next ticket (step 4) (MIND-R03). If this minder's own order to the lane is still inside its ack deadline, push nothing; step 4.3 and 4.4 handle it (MIND-R10). |
| `IDLE` with an empty assignment list (`route_idle_lane`) | Route to the orchestrator with the row evidence: lane, idle age, empty list (MIND-R18). Assignment is the orchestrator's. |
| `WAITING(tool)`, `WAITING(build)`, `WAITING(child)` | No push. Keep the named active work and its evidence in the report. WAITING has no time limit while the tool, build or child work is verifiably running. |
| `UNKNOWN(reason|contradiction)` or lane-scoped evidence defect / `investigate_lane` | Inspect the pane first, record the observation, and never push work. When the lane class is BLOCKED, `investigate_lane` is addressed to its lead. |
| `BLOCKED(dialog)`, or `BLOCKED(question)` whose evidence shows `ix_fleet_lane_blocked{reason=queued_question}`, matching a [standing order](standing-orders.md) | Answer per the order and log it (step 5) (MIND-R11, MIND-R12). |
| `BLOCKED(question)` with relay reason `question` (free-form), `BLOCKED(login)`, `BLOCKED(usage_limit)`, or a dialog or queued question with no matching order | Escalate to the lane's lead with the reason (MIND-R13). Send no input to the pane (MIND-R14). |
| `STUCK`, `LOOP` | Escalate to the lane's lead (MIND-R04). |
| `escalate_drain` action (a lane still draining after the drain cap) | Send it to the lane's lead with the action row evidence (MIND-R20). |
| An action the orchestrator executes: `fix_source`, `add_lane`, `need_ready_tickets`, `route_dead_lane`, `route_idle_lane`, a ladder rung 3, `escalate_drain` past the cap, or `escalate_stuck`, `escalate_stale_pr` or `escalate_drain` with reason `lead_unresolved` | Send it to the orchestrator as a relay message in the tick it is emitted, with the action row evidence. The orchestrator never runs `fleet tick`, so this message is its only copy of the action (MIND-R21). |
| `stale_order: true` | Re-send the unconfirmed order with its `--expect-ticket` (MIND-R10); this flag does not change the lane class. |
| `DEAD` (`route_dead_lane`) | Route to the orchestrator with the row evidence: lane, last event, evidence (MIND-R17). |
| A lead idle or waiting more than 20 minutes with no named wait (build slot, review or decision in its `focus` or latest ticket comment) | Send it to that lead as a defect with the row evidence (`state_age_secs`, `focus`); it then climbs the ladder to the orchestrator (MIND-R22). |
| A PR past a tripwire: more than 2 review rounds, more than 15 commits (not a Block), or open 3 hours with no movement (from `gh pr view` and the ticket's review markers) | Send it to the PR's lead as a tripwire with the PR, counts and last movement; the lead consolidates or recuts (MIND-R23). |
| `UNREACHABLE` | Escalate to the orchestrator: host unreachable, listing every `UNREACHABLE` lane of that host with its row evidence, one message per host, whether or not a host defect row exists this tick (MIND-R02). |

Send no relay message to a `BLOCKED` lane; a standing-order answer through herdr is the only input it gets (MIND-R19).

A row with an unrecognized class is undetermined: inspect the pane first and do not push; follow the action emitted by `fleet tick` without re-deriving the class (MIND-R01). Each lane action starts at rung 0 of the escalation ladder (step 6).

### 4. Push the next ticket

1. Take the first ticket on the lane's assignment list (ix-relay FR-072), which the orchestrator writes. Do not reorder, add or remove entries (MIND-R03). If no reader for the list is installed, or it fails, route that as a source defect to the orchestrator, naming the idle lane (MIND-R02, MIND-R18).
2. Subject to MIND-R27, send it as an order naming that ticket (MIND-R03, MIND-R15); otherwise hand off to the lead/orchestrator without changing the queue:
   `agent-msg send --order --expect-ticket <TICKET> <lane> "Take up <TICKET>: <text reference>."`
3. The order is confirmed only when the lane's `focus` in a later `fleet status` equals `<TICKET>` by the order's deadline. `Queued`, `Delivered` and `Acted` receipts are not confirmation (MIND-R10).
4. An order unconfirmed at its deadline (`AckExpired`, or `Acted` with another focus) is re-sent in the tick the deadline passes; a re-sent order unconfirmed at its deadline is escalated to the lead (MIND-R10).

### 5. Answer a dialog or queued question

1. Read the lane's dialog or queued question with `herdr [--machine M] agent read <pane>` and match it against [standing-orders.md](standing-orders.md). Reading it to match an order is not a liveness probe (MIND-R08).
2. Exactly one order matches: send its answer with `herdr [--machine M] agent send-keys` or `agent prompt` as the order states (MIND-R11).
3. Record the answer in the same tick (MIND-R12): `ix-board fleet answer-log record --lane <lane> --action <id> --class <class> --order <SO-id>` with the answer on stdin. Until that command is installed (SWM-258), append one JSON line to `~/.local/state/dev-team/<program>/answers.jsonl` with `lane`, `action_id`, `dialog_class`, `standing_order_id`, `answered_at` and `answer_text` (the order's configured answer only).
4. No order matches, more than one matches, or the screen is a login, usage-limit or credential prompt: send nothing to the pane and escalate to the lead (MIND-R13, MIND-R14).

### 6. Escalation ladder

Only a lane condition from steps 2 to 5 starts a ladder, in the tick it is first found. A condition with no lane (a source or host defect, `empty_fleet`, `interim_mode`) is routed by step 2 every tick it persists and climbs no ladder (MIND-R02). Key a lane condition by lane, class and ticket, and keep its start time in `~/.local/state/dev-team/<program>/ladder.jsonl` until the SWM-255 ledger holds the action id and rungs (an `interim_mode` gap, step 2).

| Rung | When | Recipient |
|---|---|---|
| 0 | First tick | The action's own target, per step 3 |
| 1 | First tick at or after 1 interval | The worker (the lane); skipped while the lane is `BLOCKED` (MIND-R19) |
| 2 | First tick at or after 2 intervals | The lane's lead |
| 3 | First tick at or after 3 intervals | The orchestrator |

Route each rung in its tick through the MIND-R27 recipient constraint (MIND-R04). Send it even when the same recipient already had an earlier rung or message about the condition (MIND-R05). The ladder ends when the condition clears. A lane with no configured lead skips to the orchestrator. The minder reports missing scope or no available in-scope ticket to the owner with scope query evidence as required above. Apart from these scope reports, the minder never messages the owner; owner paging remains Alertmanager's (MIND-R04).

Every escalation carries its condition key and the `fleet status` evidence: row `class`, `reason`, `state_age_secs`, `evidence`, `focus` and `run_ms`, or the defect row (MIND-R16).


## Tick output

Put any open deterministic-tool failure at the top, with HIGH, ticket, owner/ETA and labelled fallback (MIND-R26). Then report lane, host, class, defect or notice, action/recipient, rung and order confirmation (`confirmed by focus <TICKET>` or `unconfirmed`), plus each defect and route. An exit-0 all-WORKING report with no open ladder or tool failure may be one line.
