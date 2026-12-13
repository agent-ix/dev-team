# Tick

Steps match SKILL.md workflow step 2. Rules are numbered as in [SKILL.md](../SKILL.md#rules). Record the scope query, command, UTC time, actions and findings in the tick log. Only the minder runs `fleet tick` ([scheduling rule](coordinator-check.md#scheduling)).

## 1. Coordinator check

Run the [coordinator check](coordinator-check.md). Results and exit codes are there.

| Finding `kind` or result | Action |
|---|---|
| `needs_assignment` | Allocate eligible delivery work in this pass (rule 4). Keep specialists available for requests in their role. |
| `assigned_idle` | Validate the assigned push (§4). |
| `escalated: true`, `source_fault` | Route once to its owner with its `id`; keep it in each record. |
| `UNKNOWN` result or lane | Name the missing source and owner; push nothing (rule 1). |
| `NO_READY_WORK` | Verify open obligations first. Send one planning request with the inventory if the plan is exhausted. |
| `WAITING`, `CLEAR` | Continue. |

Honor `suppressed`, `reminders` and `next_prompt_ms`. The next wake's check and tick show whether each condition cleared.

## 2. Fleet status and tick

Run `timeout 120 ix-board fleet status --program <program> --json` (`gtimeout` on macOS), then `ix-board fleet tick --program <program> --json`. Keep exit status, stdout and stderr. Exit codes, defect kinds and fields are in the [`fleet status`](https://github.com/agent-ix/ix-board/blob/main/docs/cli-reference.md#ix-board-fleet-status) and [`fleet tick`](https://github.com/agent-ix/ix-board/blob/main/docs/cli-reference.md#ix-board-fleet-tick) references.

| Result | Action |
|---|---|
| Exit 0, `complete: true`, no defects, scoped rows | Act on every row. Health claims may cite this run. |
| No rows, or the program matches none | Route `empty_fleet` to the orchestrator with the program and `run_ms`. |
| `complete: false` or defects | Act on supported rows; route defects; no health claim. |
| Exit 2, `no_program` | Configuration blocker: pass `--program`, or fix the program with [program-setup](../../program-setup/SKILL.md). |
| Exit 3 | Route the configuration refusal with stderr to the orchestrator. |
| Exit 4, other, timeout, missing command | Route command, status and stderr to the orchestrator. |

Route each new defect, citing `kind`, `source`, `host`, `lane`, `reason` and `run_ms`. Do not route `notices`; `out_of_scope` and `scope_overlap` notices go to the orchestrator only when they persist across two ticks.

| Defect | Route |
|---|---|
| `UNKNOWN` row; lane-scoped defect on a reachable host | Run `investigate_lane`: record the row's `reason`, `evidence` and defects, route the cause, push nothing. |
| `contradiction` | ix-board tool fault, with source, rule, host and sample. |
| `missing_host`, `stale_host_registry`, `host_lane_list_absent` | Host defect to the orchestrator; its lanes stay `UNREACHABLE`. |
| `host_hook_events_absent` | Host defect to the orchestrator; still act on its lanes. |
| `relay_activity_absent`, `lane_registry_absent`, `series_absent`, `series_naming_unverified`, `clock_skew`, lane-less `stale_source` or `unreadable_source` | Source defect to the orchestrator. |

Route these gaps once as `interim_mode` and keep them in each tick record:

| Gap | Rules |
|---|---|
| Dialog answers kept in `answers.jsonl` until the ledger records them | MIND-R12 |
| Lead waits and PR tripwires read from `fleet status` and `gh` | MIND-R22, MIND-R23 |

## 3. Row actions

Classes: `WORKING`, `WAITING(tool|build|child)`, `BLOCKED(reason)`, `STUCK`, `LOOP`, `IDLE`, `DEAD`, `UNREACHABLE`, `PAUSED`, `UNKNOWN`. `unreported_branch` is a flag; record it, it does not change the class. Lane sends follow the SKILL [Communication](../SKILL.md#communication) section.

| Class or action | Action |
|---|---|
| `WORKING`, `PAUSED` | None. |
| `IDLE`, scope holds a ticket (`push_next_ticket`) | §4. |
| `IDLE`, no ticket in scope (`route_idle_lane`) | For delivery lanes report idle age and exhausted assignment to the orchestrator. Specialists remain available. |
| `WAITING(...)` | No push while the named work runs; keep its evidence. |
| `UNKNOWN`, `investigate_lane`, unrecognized class | Record the row evidence and defects, route the cause, push nothing; BLOCKED goes to the lead. |
| `BLOCKED(dialog)` with `answer_dialog` | §5. |
| Other `BLOCKED`, `escalate_block` | Escalate to the lead; no pane input. |
| `STUCK`, `LOOP`, `escalate_drain` | Escalate to the lead. |
| `fix_source`, `add_lane`, `need_ready_tickets`, `route_dead_lane`, rung 3, `lead_unresolved` escalations, drain past cap | Relay to the orchestrator in this tick with the row evidence. |
| `DEAD` | Lane, last event, evidence to the orchestrator. |
| Lead idle or waiting over 20 minutes, no named wait | Defect to the lead with `state_age_secs` and its scope. |
| PR past a tripwire: over 2 review rounds, over 15 commits (not a Block), 3 hours still | PR, counts, last movement to its lead. |
| `UNREACHABLE` | One message per host to the orchestrator, listing its lanes. |

Build waits come from `ix-build` queue state. Launch a scheduled check only through ix-build; the [`dev-tools:ix-build`](https://github.com/agent-ix/dev-tools/blob/main/skills/ix-build/SKILL.md#run-a-command) skill gives the commands. A build queued over 10 minutes: rule 10.

## 4. Validate an assigned push

1. Check the action's ticket against the latest program and lane scopes, role,
   dependencies, outstanding duties, tracker state and active session. The
   first reference alone proves no activity or readiness. If the action is
   obsolete, suppressed, duplicated, paused or unsupported, withhold the push.
   Record the reason and route stale assignments or uncertain evidence once.
   When the coordinator check and tick surface the same duty, act once.
2. Check `ix-board lead recover --help` and `agent-msg work recover --help`
   on the upgraded hosts. Compare the lane's open turn, relay backlog,
   branch activity and continuation separately. A queued message can coexist
   with work. A quiet branch alone cannot prove a stall.
3. In a configured pilot, use `--recovery observe` on the existing tick.
   To investigate a specific lane, run
   `ix-board lead recover --program <program> --lane <lane>`.
   Keep observations separate from interventions. Only use tick recovery
   `wake` or `lead recover --enforce` under an explicit rollout decision.
4. Use the shared claim for the selected duty (MIND-R36). Never follow a
   queued, refused or duplicate result with another reminder or pane input.
   If the route is unavailable, record the source gap and route it once.
   Check for progress on the next tick. A relay acknowledgment records
   transport. Verify uptake from the ticket, workers or PR.

## 5. Permission dialog

1. Match the `answer_dialog` action's block reason against [standing-orders.md](standing-orders.md). Never read the pane.
2. One match → send its answer with `herdr agent send-keys` or `herdr agent prompt` ([herdr-for-leads.md](herdr-for-leads.md)).
3. Append a JSON line to `answers.jsonl` with `lane`, `action_id`, `dialog_class`, `standing_order_id`, `answered_at`, `answer_text`.
4. No match, several matches or no block reason → nothing to the pane; escalate to the lead.

## 6. Escalation ladder

`fleet tick` keeps the ladder: it starts at the condition's own action and emits `ladder_rung` actions to the lead and the orchestrator, with their rung, target and condition id, once each, and stops when the condition clears. There is no rung to the worker. Keep no ladder state of your own.

| Rung | Target | Minder action |
|---|---|---|
| 0 | The condition's own action (§3) | Execute it. |
| 2 | The lane's lead (none → orchestrator) | Send it with the row evidence. |
| 3 | The orchestrator | Send it with the row evidence. |

Each sent rung carries its action id and the row's `class`, `reason`, `state_age_secs`, `evidence`, `scope` and `run_ms` (rule 6).

## Output

Open tool failures first. Then lane, host, class, defect, action and recipient, and rung. An all-WORKING tick with nothing open may be one line.
