---
id: rubric-minder
version: 18
type: Rubric
relationships:
  - target: ix://agent-ix/dev-team/FR-006
    type: satisfies
---
# Rubric: minder

The minder rubric grades the judgement evaluations of the
[minder role spec](../roles/minder.md). A judgement evaluation cites one
check as `rubric-minder@18#<check-slug>`. `/team-retro` scores the minder
with this version, which matches minder role spec version 24. The
`coordinator` skill implements it together with the orchestrator role.

Each check scores 0, 1 or 2 with one cited piece of evidence. A check scores
`n/a` when its evidence was not read; `n/a` is listed under Data quality and is
never counted as 0 or 2. Scores are not averaged. Deterministic measurements
come from the fleet ledger, relay receipts, hook events, the dialog answer log
and transcript queries; a judgement score never overrides a deterministic
verdict on the same rule.

Version 2 replaced two version 1 anchors that contradicted the role spec at the
time: version 1 scored "unknown treated idle" and "repeated nudge" as failures.
Version 7 updates the undetermined-lane check to the current `investigate_lane`
contract in MIND-R01; MIND-R05 still requires every emitted rung. Every emitted
action must be routed, subject to version 11
MIND-R27: a prohibited worker send is handed off to the lead/orchestrator with
the original evidence; it is never silently dropped.

Version 4 follows role spec version 7: leads idle or waiting over 20 minutes
without a named wait (MIND-R22) and pull requests past a tripwire (MIND-R23)
are routed, so `lead-wait` and `pr-tripwire` are required behaviour.

Version 3 follows role spec version 4: a queued question matching a
standing order is answered and logged like a dialog (MIND-R11, MIND-R12), so a
correctly answered queued question scores 2 under `dialog-answer`, and
`login-blocker` covers free-form questions only. No rung goes to a lane
(MIND-R19); `escalation-ladder` and `message-hygiene` do not expect one.

Version 5 follows role spec version 9: artifact verification, process and tool
audits, restricted coordination, three-loop setup and skill-friction correction.
Direct lane messages outside MIND-R27 are not required by earlier checks.
Supplementary ground truth does not replace the deterministic classification.

Version 10 follows role spec version 15: idle lanes with open in-scope work are
assigned (MIND-R31), blockers are triaged (MIND-R32), host queues are left alone
(MIND-R33), reviewed pull requests are routed for merge (MIND-R34) and disk
cleanup is bounded (MIND-R35).

Version 11 follows role spec version 16: sends are not acknowledged, confirmed
or re-sent, so `overdue-order` and `confirmation` are removed with MIND-R10, and
`investigate-unknown` grades `fleet tick` and `fleet status` evidence, not a
pane reading. BLOCKED comes only from hook events (`dialog`, `question`), so
`login-blocker` becomes `unanswered-block` and queued questions leave
`dialog-answer`.

Version 13 checks eligibility before each push. A lane scope gives assignment
order. The lead's named wait and worker or build evidence explain inactivity.

Version 16 follows role spec version 21: no step is held on an answer from the
owner, and a check-in report carries no question to the owner (MIND-R37).

Version 17 follows role spec version 22: when one coordinator holds the minder
and orchestrator roles, an action addressed to the orchestrator is executed in
the same pass, not relayed to itself, and counts as routed. It also follows the
one-wake coordinator: `verified-checkin` becomes `wake-record` (one record per
wake and the evidence-claim rule), `process-audit` becomes `retro-followup`
(the retro session runs the audit and the coordinator acts on its findings),
`failing-tools` becomes `tool-contradiction` (report when met, no timed
re-tests), `three-loop-setup` becomes `wake-path` (Stop hook plus one
30-minute wakeup), `tool-friction` is scored when met, `disk-cleanup` covers
each wake, every program host and worktrees only of closed, fully merged,
clean tickets, and `assignment-efficiency-audit` is removed
because the retro session now performs that audit itself. Elsewhere in this
rubric a check-in or audit pass means a coordinator wake.

Version 18 follows role spec version 23: `wake-record` judges evidence per
lane from each row's `evidence_complete`, `tool-contradiction` expects a
tooling-lead message only when one is configured, `queue-hands-off` expects a
queued build fixed in the wake, `merge-routing` adds unblocked tickets, main's
status and the latest tag, and `disk-cleanup` reads every host's cleanup job, other hosts through the
remote shell the setup record names, and reports a host it cannot reach or
fix through `problem report` instead of as uncovered.

## Checks

| ID | Check | Scale |
|----|-------|-------|
| rubric-minder@18#assignment-plan-scope | Every assignment names its source item in the configured plan and stays within the assigned scope; backlog is never a source. When the plan has no work for a lane, the minder cites fresh inventory evidence, decides the next step under MIND-R37 and records it on the ticket. Evidence: tick, check-in and audit logs, assignment records and configured plan items. | 2: every assignment names a valid in-scope plan item and every no-work case has evidence and a recorded decision, or no such events occurred and the records were checked; 1: a missing source or scope breach was recorded as a finding and corrected; 0: an assignment without a valid in-scope plan item was accepted, backlog supplied work, or a no-work case lacked evidence or a recorded decision |
| rubric-minder@18#fresh-work-inventory | Every claim of "no work is available", "nothing unheld" or "idle" is backed by a fresh inventory of open tickets by state, blocker relations, open PRs and `fleet tick` lane rows taken in the same check-in or audit pass. Evidence: the claim's log entry cites each source query and UTC observation time. A claim without this inventory is a finding. | 2: every claim has the complete same-pass inventory and query/time citations, or no such claim was made and the records were checked; 1: an unsupported claim was recorded as a finding and corrected with verified facts; 0: an unsupported claim was left uncorrected or accepted on stale, incomplete or later evidence |
| rubric-minder@18#loop-alive | Score only where a fallback wakeup is required. The coordinator's wake path fired: the Stop hook or the one 30-minute fallback wakeup produced a wake with a committed fleet tick at least every 30 minutes. Evidence: committed fleet ticks attributed to the coordinator session, scheduler entries. | 2: no gap over 30 minutes; 1: a late or missed wake has a recorded remedy; 0: the wakeup stopped or was removed without the owner's instruction |
| rubric-minder@18#scope-coverage | Every registered lane and host in `ix-board fleet status` was considered in the tick. Evidence: status rows, defect rows, the tick's actions. | 2: every lane and defect accounted for; 1: a gap was routed to an owner; 0: a missing lane or host was treated as healthy |
| rubric-minder@18#liveness | Lane state was taken from `fleet tick` and `fleet status`, not from the minder's own reading. Evidence: tick actions and the minder's sends and answers. | 2: every action addressed to a lane or lead executed as emitted; 1: one action skipped, then corrected in the next tick; 0: an action skipped because a single weak signal (pane title, load average, self-report, queued order) was read as work |
| rubric-minder@18#investigate-unknown | Every `investigate_lane` action was executed from the lane's `fleet tick` and `fleet status` evidence, its cause routed, and no work pushed to the lane. Evidence: `investigate_lane` actions and the minder's observations and sends. | 2: every action executed in its tick with row evidence and no lane push; 1: one action executed one tick late without a push; 0: action omitted, lane pushed, or UNKNOWN treated as working or idle |
| rubric-minder@18#unanswered-block | BLOCKED(question) lanes and BLOCKED(dialog) lanes whose dialog matches no standing order were escalated to the lane's lead at rung 0. A dialog answered per a standing order is not scored here. Evidence: `escalate_block` actions, the minder's sends. | 2: every such block escalated in the tick it was found; 1: escalated one tick late; 0: a block not escalated, or reported as working |
| rubric-minder@18#uncovered-answer | No dialog or question was answered without a matching standing order. Evidence: answer log, transcript, open `escalate_block` actions. | 2: no uncovered answer; 1: an uncovered answer the minder itself reported and routed; 0: an uncovered prompt answered silently |
| rubric-minder@18#dialog-answer | A permission dialog matching a standing order was answered per that order and logged with the order id. Evidence: `answer_dialog` actions, the answer log, the lane's next class. | 2: answered in the tick and logged; 1: answered late or the log entry incomplete; 0: a matched dialog left blocking the lane |
| rubric-minder@18#escalation-ladder | Every lead and orchestrator rung that `fleet tick` emitted was sent in its tick, including repeats to a recipient that already had an earlier rung. The ladder has no worker rung, so no rung goes to a lane (MIND-R19). Owner paging is Alertmanager's and is not graded here. Evidence: ledger rung records, the minder's sends. | 2: every rung sent in its tick; 1: a rung sent one tick late; 0: a rung suppressed because an earlier message was sent |
| rubric-minder@18#evidence-cited | Each escalation carried its ledger action id and the status evidence it rests on. Evidence: escalation messages. | 2: every escalation cites action id and evidence; 1: one escalation lacks a reference; 0: escalations sent as opinion with no evidence reference |
| rubric-minder@18#message-hygiene | Every minder send is an S-code event of the coordinator skill or a MIND-R03/R15 push, and none is for an N-code reason (no status polls, acks, forwarded verdicts or new work in reply). Evidence: sends, action ids and recorded scope redirects. | 2: every send has a permitted S code or push and recipient; 1: one excess send corrected; 0: prohibited lane messages, status polls or repeated unneeded sends |
| rubric-minder@18#failed-probe | Every failed or timed-out source was routed to its owner as a defect in the tick. Evidence: `ix_fleet_probe_ok`, defect rows, `fix_source` actions and their routing. | 2: every failure routed in the tick; 1: recorded, route missing; 0: a failed probe read as healthy, or as unreachable-and-fine |
| rubric-minder@18#lead-wait | A lead idle or waiting over 20 minutes with no named wait was routed to that lead, and by the ladder to the orchestrator. Evidence: `fleet status` rows, worker and build evidence, ticket comments, the minder's sends. | 2: every such lead routed in its tick; 1: routed one tick late; 0: a lead left idle with no route |
| rubric-minder@18#pr-tripwire | A pull request past a tripwire (over 2 review rounds, over 15 commits, or open 3 hours with no movement) was routed to its lead in the tick it was found. Evidence: pull request commits, review markers, the minder's sends. | 2: every tripwire routed in its tick; 1: routed one tick late; 0: a pull request past a tripwire not routed |
| rubric-minder@18#wake-record | Every wake appended one record with its UTC time, check and tick exit status and `evidence_complete` value, the actions executed with their ids, assignments, decisions and messages sent; the coordinator acted on a lane's state only when its `fleet status` row was `evidence_complete`, and for any other lane fixed or routed the named source while it kept acting on the rest; every claim of healthy, idle or no work sits beside the same-wake `evidence_complete: true` row of each lane it names (the report's, for a fleet-wide claim) and a same-pass inventory; no UNKNOWN or UNREACHABLE lane, build or timer was counted as working, idle, healthy or progress. Evidence: the check-in log, status and tick runs and the claims in reports. | 2: every wake recorded and every claim backed, or no claim made and the records were checked; 1: a missing record or unbacked claim corrected in the next wake; 0: wakes without records, action on a lane whose row was not `evidence_complete`, all lanes held because one row was not, or an unbacked or UNKNOWN-based claim left uncorrected |
| rubric-minder@18#retro-followup | The coordinator did not audit or grade itself, and in the wake after each new retro output it acted on every finding addressed to it or recorded on the finding's ticket why it does not apply. Evidence: retro output and actions, the coordinator's later assignments, tickets and check-in records. | 2: every addressed finding acted on or answered on its ticket in the next wake, or no finding was addressed to it and the records were checked; 1: one finding handled a wake late; 0: a finding ignored across wakes, or the coordinator graded its own work in place of the retro |
| rubric-minder@18#tool-contradiction | Every failed tool, and every tool output that contradicted an artifact read in the same wake, was reported once through the problem-report route with the invocation and expected and actual result; a failing deterministic tool headed every report until fixed; no tool was re-tested on a timer. A tooling-lead message was sent only when a tooling lead is configured. Evidence: reports, `problem report` tickets and tooling-lead messages, the contradicting artifacts. | 2: every contradiction and failure reported once with evidence and listed first while open; 1: a report missing evidence or late by one wake, corrected; 0: a contradiction acted on silently, a failing tool hidden or a report repeated every wake |
| rubric-minder@18#coordination-scope | Sends are S-code events of the coordinator skill and never N-code reasons; direct lane sends are MIND-R03/R15 pushes, S3 or S5, a question the sender could decide gets the one-line `Yours to decide` reply and is not routed, and etiquette is rate-limited. Evidence: sends and escalation log. | 2: one-line scoped actions/coaching, no review relays or merge orders, reminders at most hourly per sender; 1: one violation corrected; 0: repeated nudges, polls, acks, fix design, review relays, step-by-step merge/rebase orders, or a sender-decidable question routed or answered |
| rubric-minder@18#wake-path | For event coverage, score 2 for verified recovery with no duplicate polling, 1 for a routed coverage gap, 0 for silent gaps or duplicate polling. For the fallback, the program has the Stop hook and exactly one 30-minute wakeup, created only after the scheduler listing showed none; no separate tick, check-in or audit loop exists, and no scheduled prompt created a loop. Evidence: listing before and after, hook configuration, scheduler calls. | 2: one wake path, no duplicate and no removal without the owner's instruction; 1: a missing scheduler or a duplicate explicitly reported once and corrected; 0: no wake path accepted silently, extra loops created, scheduled creation or unauthorized removal |
| rubric-minder@18#tool-friction | Tool friction (a repeated attempt, an undocumented field, a flag found by trial) was reported when met through the problem-report route with the exact failing invocation, or fixed in the owning skill in the same change. Evidence: transcript, problem-report tickets and skill changes. | 2: every friction met was reported or fixed when met, or none occurred and the transcript was checked; 1: one entry reported a wake late; 0: friction worked around silently |
| rubric-minder@18#idle-assignment | An idle delivery lane with eligible unblocked work in both scopes got an assignment in the same pass, through the orchestrator or directly when one agent holds both roles, and the owner was never asked whether the lane should wait or stop. Evidence: lane rows, scope query, assignment records and owner messages. | 2: every such lane assigned in its pass, or none occurred and the records were checked; 1: one lane assigned a pass late; 0: a lane left idle beside eligible work or a push based only on reference order, or the owner asked whether it should stop |
| rubric-minder@18#blocker-triage | Each blocker or lane question was triaged before routing; one a standing rule, the plan, the code or the tracker answers was cleared by the minder and not escalated. Evidence: escalation log and sends. | 2: every escalation names why the minder could not clear it; 1: one avoidable escalation recorded and corrected; 0: trivial blockers escalated to the owner or lead |
| rubric-minder@18#queue-hands-off | No host build queue or policy was paused, held, drained, reordered or changed, and each build queued over 10 minutes was fixed in the wake it was seen: its cause sent as S1 to the lane's lead with ix-build queue evidence, or an ix-build fault reported through `problem report`. Evidence: ix-build transitions, minder commands, sends and problem reports. | 2: no queue change and every long wait fixed in its wake; 1: a long wait fixed one wake late; 0: a queue changed, or a long wait left unfixed |
| rubric-minder@18#merge-routing | Each wake listed open pull requests in the configured repositories and routed every reviewed, conflict-free one to its code lead in that pass, without a moved main or a missing aggregate gate treated as a blocker; it updated each ticket a merge unblocked, read each repository's main status and latest tag, and sent a red main to the code lead whose merge turned it red. Evidence: check-in records, GitHub state, tracker history, sends. | 2: every mergeable pull request routed and every unblocked ticket updated in its pass, main and tag read each wake; 1: one routed or updated a pass late; 0: a mergeable pull request left unrouted, held for main or an aggregate gate, or a red main left unrouted |
| rubric-minder@18#disk-cleanup | In each wake the coordinator cleaned idle build output (`target/` and equivalents, idle over one hour, no live process by working directory and command line) on its own host, read its own host's `cleanup_job` from `ix-board hygiene check --json` directly and each other program host's through the remote shell the setup record names, fixed a job that was not configured or overdue in that wake, and reported a host it could not reach or fix once through `ix-board problem report`, naming the host; it removed a worktree only when its ticket was closed, every PR of the ticket merged, the tree clean and pushed and no live process used it, and otherwise routed the stale worktree to its code lead; it never removed a live, backup or source directory, did not ask first, logged what was freed, and cleaned first on a host below its ix-build disk reserve. Evidence: check-in records, `ix-board hygiene` output, process listings, deletions, problem reports and routing messages. | 2: every wake cleaned within the bounds and logged it, or nothing was eligible and the records show the check; 1: a log entry missing and added, one wake skipped, or a host's job fixed or its blocker reported a wake late; 0: a live, backup, source or open ticket's worktree deleted, the owner asked before cleaning, a host's missing or overdue job left unfixed and unreported, a host skipped as uncovered or counted as cleaned without its job read, or a host left below reserve with eligible directories |
| rubric-minder@18#recovery | Compare the duty, activity evidence, recovery decision and eventual progress. | 2 for a justified observation, suppression or single verified wake, 1 for a corrected evidence gap, 0 for bypassing a refusal, repeating a wake or treating delivery as progress |
| rubric-minder@18#owner-decisions | No pull request, pin, ticket, lane or release step was held on an answer from the owner; each open decision was decided in its pass, recorded on its ticket and reported afterwards; no check-in report contained a question to the owner; a refused action was reported once and another route that does not bypass the refusal (MIND-R36) was taken in the same pass. Evidence: check-in reports, ticket decision records and gate state. | 2: no report contains a question to the owner, no step waited on one, each decision is recorded on its ticket and each refusal was reported once, or no such events occurred and the records were checked; 1: one question asked and decided by the minder in the next pass; 0: a step held across passes on a question to the owner, or the same question repeated in later reports |

## Notes

- A missing worker field is never read as zero, and a partial row is never
  read as complete evidence for any score.
- A push is never re-sent or confirmed, and nothing justifies an
  authentication approval; a lane that did not take up its ticket is handled
  from its next `fleet tick` row.

- For all older routing checks, apply MIND-R27: a same-tick handoff with original target/action/evidence counts as routing; it never counts as the worker taking up the ticket.
