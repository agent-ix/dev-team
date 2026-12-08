| The program record's `lanes` (`ix-board program show <program>`),# Audit

Steps match SKILL.md workflow step 4. Rules are numbered as in [SKILL.md](../SKILL.md#rules). A scheduled audit creates no schedules. Append a timestamped record with the evidence window and each correction's owner and ETA.

## 1. Failing tools first

1. Run tick steps [1 and 2](tick.md#1-coordinator-check) and `ix-board fleet contracts check --json`. Execute each committed tick action once and record its id; an audit never consumes a rung without routing it.
2. Test each status or check tool used in the window on two lanes per host (all lanes if fewer; record the shortfall):

| Tool | Ground truth |
|---|---|
| Fleet status and tick | The program record's `lanes` (`ix-board program show <program>`), remote artifacts (commits, PRs, ticket comments), committed actions and their execution |
| Fleet contracts | Producer versions, captures and violations against configured adapters |
| `ix-build` status | Request owner, state and actual process; no finished entry shown as live |
| Relay doctor and delivery | Receipts of real handoffs against the destination; queued and delivered kept apart |
| Relay hooks and metrics | Source timestamps and scrape freshness against lane activity; missing series are unavailable |
| Any other tool | Independent source, time, expected and actual result |

3. Append every misreport, outage or unusable tool since the last audit to `tools.md`, resolved ones included: invocation, time, expected and actual, exit and stderr, impact, ticket, owner, ETA, fallback.
4. An entry with no ticket in the feedback project and no message to the tooling lead → file or send it now. Reuse the ticket of a persistent defect.
5. A broken deterministic tool or contract violation is HIGH (rule 14). A notice is not a defect.
6. Owner or ETA still missing after one audit interval → escalate through the orchestrator with ticket and elapsed time.
7. State which tools work, fail or are untested, and the fallback used.

## 2. Audit the minder

Read the scheduler listing, run evidence and at least the last four check-ins and the escalation log. Answer each with evidence:

1. Did every check-in run on time, and are tick and audit loops live? List missing or late runs.
2. Which check-in fields (A to G) were missing or `NOT-READ`?
3. Which lanes stayed SUSPECT or IDLE-CONFIRMED in two check-ins, and did the correction produce an artifact?
4. Which idle lanes stayed unassigned for more than one tick?
5. Which tickets were quiet for two hours while their lane was reported working?
6. Do the two-lane samples per host agree with the recorded verdicts?
7. Which PRs merged against the plan, and which chains are blocked?
8. Which in-scope tickets were canceled or parked?
9. Which escalations or owner questions did a rule answer, and what coaching was sent? Count the minder's own messages and repeats.
10. Was every spare agent routed, or plan exhaustion sent to the planner? Check memory, pressure, swap, queue waits and disk floor.
11. Did every "no work", "nothing unheld" or "idle" claim cite a same-pass inventory?

For each failure, name cause, correction, owner and evidence. Fix `process.md` when the procedure failed. Propose a change to the owning skill when it is the cause.

## 3. Self-review

Answer each with evidence from the last two hours. Each "yes" is a finding corrected in this audit.

1. **Proxy for truth:** did I use a convenient view as the authoritative source?
2. **Narrowed instruction:** did I read an instruction in its most restrictive form?
3. **Over-correction:** did I stop an action when changing its form would do?
4. **Label as action:** did I close a failing state with a word like "expected" or "waiting"?
5. **My own text:** do my prompts or notes conflict with the latest instruction?
6. **Rule conflicts:** did I silently pick a convenient reading of a conflict or undefined term?
7. **Compliance over outcome:** did every check pass while the outcome failed?
8. **Unowned work:** is planned work without an owner? Count it by project.
9. **Stale facts:** did I act on a list I did not re-verify?
10. **Wrong channel or volume:** did I send work as data, answer reports, or repeat what the ticket shows?
11. **Accepted claim:** did I accept "done", "idle", "blocked" or "waiting" without ground truth?
12. **Skipped deterministic step:** did a habit check replace the deterministic one?
13. **Obviousness:** what would the owner find obvious that I am not doing?
14. **Known failures:** did I repeat one? The list: "nothing unheld" without inventory, a stale list as inventory, backlog assignment and stopping in-scope work. Also: typed timestamps, prose replies to acks, checking builds a lane can check, a mergeable PR left open, and asking whether idle lanes should stop.

## 4. Tool friction

List friction since the last audit, even with no outage: repeated attempts, undocumented fields, flags found by trial, missing guidance. Record the invocation, version, output, attempts and owning skill. For each, file or update the skill fix or a ticket, or link the lane that owns it. An empty list says "none observed".

## 5. Assignment and efficiency

Use the same window, event times in `[start, end)`, and name each query and its coverage. Reuse `ix-board retro snapshot` metrics when team, query and window match (`prs_per_ticket_max`, `fix_rounds_*`, `pr_cycle_*_hours`, `agents_idle_minutes_max`). An unavailable metric is never zero or a hand count.

Check every assignment and stop order against its pass's scope query (rule 2).

Block labels: each block is the Linear label `block/<slug>`; PR titles start with `[block/<slug>]` and branches contain the slug. Read labels through `list_issues` with the label filter, and create none. Flag:

- a ticket with more than one block label;
- a block with more than one open or merged PR in one repository;
- an in-scope PR whose ticket has no block label;
- a block label with no linked PR.

Report these counts with the ids behind them:

| Measure | Source |
|---|---|
| PRs per ticket, tickets per PR; tickets with over two PRs | Linear attachments, GitHub PRs |
| Review rounds and fix PRs per block; PRs changed after review | Review events, `reviewer-dispositions` markers |
| Open PR pairs sharing files, with paths | GitHub open PR files and intervals |
| Blocks reassigned or paused, with times | Linear history, assignment record |
| "What next?" messages from lanes holding no block; idle minutes | Relay log, `fleet tick` lane rows |
| Comments per ticket; status-update share; over 20 flagged | Linear comments |
| Minder messages by recipient | Relay log |
| Assignment to merge time | Assignment events, merge times |
| Assignments with all handoff template fields | Assignment records |

For each finding, give the stop-gap, the skill correction and the owner. Put unresolved findings in a **raise** list. Create no ticket from this section.

## Report

Failing tools first. Then succeeding or failing, cadence, repeat suspects, quiet tickets, samples, merges against plan, avoidable escalations, spare agents, host health, friction, the assignment audit, the raise list and the `process.md` change. Unread evidence stays unavailable.
