# Tick

Steps match SKILL.md workflow step 2. Rules are numbered as in [SKILL.md](../SKILL.md#rules). Record the scope query, command, UTC time, actions and findings in the tick log.

## 1. Coordinator check

Run `ix-board coordinator check --program <program> --json --timeout 30s`. Results and exit codes are in the [coordinator check](../../program-manager/references/coordinator-guard.md) reference.

| Finding `kind` or result | Action |
|---|---|
| `needs_assignment` | Get the lane its next in-scope ticket in this pass (rule 4). |
| `assigned_idle`, `stale_order` | Push or re-send the assigned ticket (§4). |
| `escalated: true`, `source_fault` | Route once to its owner with its `id`; keep it in each record. |
| `UNKNOWN` result or lane | Name the missing source and owner; push nothing (rule 1). |
| `NO_READY_WORK` | Wait for the next wake; send one planning request with the inventory. |
| `WAITING`, `CLEAR` | Continue. |

Honor `suppressed`, `reminders` and `next_prompt_ms`. Verify each action on the next wake from lane focus or artifacts. The Stop hook never runs `fleet tick`.

## 2. Fleet status and tick

Run `timeout 120 ix-board fleet status --json` (`gtimeout` on macOS), then `ix-board fleet tick --json`. Keep exit status, stdout and stderr. Exit codes, defect kinds and fields are in the [`fleet status`](https://github.com/agent-ix/ix-board/blob/main/docs/cli-reference.md#ix-board-fleet-status) and [`fleet tick`](https://github.com/agent-ix/ix-board/blob/main/docs/cli-reference.md#ix-board-fleet-tick) references.

| Result | Action |
|---|---|
| Exit 0, `complete: true`, no defects, scoped rows | Act on every row. Health claims may cite this run. |
| No rows, or scope matches none | Route `empty_fleet` to the orchestrator with scope and `run_ms`. |
| `complete: false` or defects | Act on supported rows; route defects; no health claim. |
| Exit 3 | Route `[fleet]` config refusal with stderr to the orchestrator. |
| Exit 4, other, timeout, missing command | Route command, status and stderr to the orchestrator. |

Route each new defect, citing `kind`, `source`, `host`, `lane`, `reason` and `run_ms`. Do not route `notices`.

| Defect | Route |
|---|---|
| `UNKNOWN` row; lane-scoped defect on a reachable host | Run `investigate_lane`: read the pane, record it, push nothing. |
| `contradiction` | ix-board tool fault, with source, rule, host and sample. |
| `missing_host`, `stale_host_registry`, `host_lane_list_absent` | Host defect to the orchestrator; its lanes stay `UNREACHABLE`. |
| `host_hook_events_absent` | Host defect to the orchestrator; still act on its lanes. |
| `relay_activity_absent`, `lane_registry_absent`, `series_absent`, `series_naming_unverified`, `clock_skew`, lane-less `stale_source` or `unreadable_source` | Source defect to the orchestrator. |

Route these gaps once as `interim_mode` and keep them in each tick record:

| Gap | Rules |
|---|---|
| Ladder state kept in `ladder.jsonl` until the ledger holds it | MIND-R04, MIND-R05 |
| Dialog answers kept in `answers.jsonl` until the answer log exists | MIND-R12 |
| Escalations carry a condition key until ledger action ids exist | MIND-R16 |
| Lead waits and PR tripwires read from `fleet status` and `gh` | MIND-R22, MIND-R23 |

## 3. Row actions

Classes: `WORKING`, `WAITING(tool|build|child)`, `BLOCKED(reason)`, `STUCK`, `LOOP`, `IDLE`, `DEAD`, `UNREACHABLE`, `UNKNOWN`. `stale_order` and `unreported_branch` are flags; record them, they do not change the class. Lane sends follow the SKILL [Communication](../SKILL.md#communication) section.

| Class or action | Action |
|---|---|
| `WORKING` | None. |
| `IDLE`, list not empty | §4; nothing while this minder's order is inside its deadline. |
| `IDLE`, empty list (`route_idle_lane`) | Lane, idle age, empty list to the orchestrator. |
| `WAITING(...)` | No push while the named work runs; keep its evidence. |
| `UNKNOWN`, `investigate_lane`, unrecognized class | Read the pane, record it, push nothing; BLOCKED goes to the lead. |
| `BLOCKED(dialog)`, queued question matching a standing order | §5. |
| Other `BLOCKED`, unmatched dialog | Escalate to the lead; no pane input. |
| `STUCK`, `LOOP`, `escalate_drain` | Escalate to the lead. |
| `fix_source`, `add_lane`, `need_ready_tickets`, `route_dead_lane`, rung 3, `lead_unresolved` escalations, drain past cap | Relay to the orchestrator in this tick with the row evidence. |
| `stale_order: true` | Re-send the order with its `--expect-ticket`. |
| `DEAD` | Lane, last event, evidence to the orchestrator. |
| Lead idle or waiting over 20 minutes, no named wait | Defect to the lead with `state_age_secs` and focus. |
| PR past a tripwire: over 2 review rounds, over 15 commits (not a Block), 3 hours still | PR, counts, last movement to its lead. |
| `UNREACHABLE` | One message per host to the orchestrator, listing its lanes. |

Build waits come from `ix-build` queue state. Launch a scheduled check only through ix-build; the [`dev-tools:ix-build`](https://github.com/agent-ix/dev-tools/blob/main/skills/ix-build/SKILL.md#run-a-command) skill gives the commands. A build queued over 10 minutes: rule 10.

## 4. Push the next ticket

1. Take the first ticket on the lane's assignment list; do not reorder it. No list reader → source defect naming the lane.
2. `agent-msg send --order --expect-ticket <TICKET> <lane> "Take up <TICKET>: <text reference>."`
3. Confirmed only when a later `fleet status` focus equals `<TICKET>` by the deadline. Receipts are not confirmation.
4. Unconfirmed at the deadline → re-send that tick. Re-send unconfirmed → escalate to the lead.

## 5. Dialog or queued question

1. `herdr [--machine M] agent read <pane>` → match against [standing-orders.md](standing-orders.md).
2. One match → send its answer with `agent send-keys` or `agent prompt`.
3. Log it: `ix-board fleet answer-log record --lane <lane> --action <id> --class <class> --order <SO-id>`, answer on stdin. Without that command, append a JSON line to `answers.jsonl` with `lane`, `action_id`, `dialog_class`, `standing_order_id`, `answered_at`, `answer_text`.
4. No match, several matches, or login, usage-limit or credential prompt → nothing to the pane; escalate to the lead.

## 6. Escalation ladder

A lane condition from §2 to §5 starts a ladder in the tick it is found. Key it by lane, class and ticket in `ladder.jsonl`. Conditions with no lane are routed each tick and climb no ladder.

| Rung | When | Recipient |
|---|---|---|
| 0 | First tick | The action's target (§3) |
| 1 | After 1 interval | The lane; skipped while BLOCKED |
| 2 | After 2 intervals | The lane's lead (none → orchestrator) |
| 3 | After 3 intervals | The orchestrator |

Send each rung even if the recipient had an earlier one (rule 6). The ladder ends when the condition clears. Each escalation carries its condition key and the row's `class`, `reason`, `state_age_secs`, `evidence`, `focus` and `run_ms`.

## Output

Open tool failures first. Then lane, host, class, defect, action and recipient, rung, and order confirmation (`confirmed by focus <TICKET>` or `unconfirmed`). An all-WORKING tick with nothing open may be one line.
