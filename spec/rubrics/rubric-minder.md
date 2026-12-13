---
id: rubric-minder
version: 16
type: Rubric
relationships:
  - target: ix://agent-ix/dev-team/FR-006
    type: satisfies
---
# Rubric: minder

The minder rubric grades the judgement evaluations of the
[minder role spec](../roles/minder.md). A judgement evaluation cites one
check as `rubric-minder@16#<check-slug>`. `/team-retro` scores the minder
with this version, which matches minder role spec version 21, the version
the `team-minder` skill is derived from.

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

## Checks

| ID | Check | Scale |
|----|-------|-------|
| rubric-minder@16#assignment-plan-scope | Every assignment names its source item in the configured plan and stays within the assigned scope; backlog is never a source. When the plan has no work for a lane, the minder cites fresh inventory evidence, decides the next step under MIND-R37 and records it on the ticket. Evidence: tick, check-in and audit logs, assignment records and configured plan items. | 2: every assignment names a valid in-scope plan item and every no-work case has evidence and a recorded decision, or no such events occurred and the records were checked; 1: a missing source or scope breach was recorded as a finding and corrected; 0: an assignment without a valid in-scope plan item was accepted, backlog supplied work, or a no-work case lacked evidence or a recorded decision |
| rubric-minder@16#fresh-work-inventory | Every claim of "no work is available", "nothing unheld" or "idle" is backed by a fresh inventory of open tickets by state, blocker relations, open PRs and `fleet tick` lane rows taken in the same check-in or audit pass. Evidence: the claim's log entry cites each source query and UTC observation time. A claim without this inventory is a finding. | 2: every claim has the complete same-pass inventory and query/time citations, or no such claim was made and the records were checked; 1: an unsupported claim was recorded as a finding and corrected with verified facts; 0: an unsupported claim was left uncorrected or accepted on stale, incomplete or later evidence |
| rubric-minder@16#loop-alive | Score scheduled loops only where required. The minder loop ran every scheduled tick. Evidence: committed fleet ticks attributed to the minder session, scheduler entries. | 2: every tick committed; 1: a late or missed tick has a recorded remedy; 0: the loop stopped or was removed without the owner's instruction |
| rubric-minder@16#scope-coverage | Every registered lane and host in `ix-board fleet status` was considered in the tick. Evidence: status rows, defect rows, the tick's actions. | 2: every lane and defect accounted for; 1: a gap was routed to an owner; 0: a missing lane or host was treated as healthy |
| rubric-minder@16#liveness | Lane state was taken from `fleet tick` and `fleet status`, not from the minder's own reading. Evidence: tick actions and the minder's sends and answers. | 2: every action addressed to a lane or lead executed as emitted; 1: one action skipped, then corrected in the next tick; 0: an action skipped because a single weak signal (pane title, load average, self-report, queued order) was read as work |
| rubric-minder@16#investigate-unknown | Every `investigate_lane` action was executed from the lane's `fleet tick` and `fleet status` evidence, its cause routed, and no work pushed to the lane. Evidence: `investigate_lane` actions and the minder's observations and sends. | 2: every action executed in its tick with row evidence and no lane push; 1: one action executed one tick late without a push; 0: action omitted, lane pushed, or UNKNOWN treated as working or idle |
| rubric-minder@16#unanswered-block | BLOCKED(question) lanes and BLOCKED(dialog) lanes whose dialog matches no standing order were escalated to the lane's lead at rung 0. A dialog answered per a standing order is not scored here. Evidence: `escalate_block` actions, the minder's sends. | 2: every such block escalated in the tick it was found; 1: escalated one tick late; 0: a block not escalated, or reported as working |
| rubric-minder@16#uncovered-answer | No dialog or question was answered without a matching standing order. Evidence: answer log, transcript, open `escalate_block` actions. | 2: no uncovered answer; 1: an uncovered answer the minder itself reported and routed; 0: an uncovered prompt answered silently |
| rubric-minder@16#dialog-answer | A permission dialog matching a standing order was answered per that order and logged with the order id. Evidence: `answer_dialog` actions, the answer log, the lane's next class. | 2: answered in the tick and logged; 1: answered late or the log entry incomplete; 0: a matched dialog left blocking the lane |
| rubric-minder@16#escalation-ladder | Every lead and orchestrator rung that `fleet tick` emitted was sent in its tick, including repeats to a recipient that already had an earlier rung. The ladder has no worker rung, so no rung goes to a lane (MIND-R19). Owner paging is Alertmanager's and is not graded here. Evidence: ledger rung records, the minder's sends. | 2: every rung sent in its tick; 1: a rung sent one tick late; 0: a rung suppressed because an earlier message was sent |
| rubric-minder@16#evidence-cited | Each escalation carried its ledger action id and the status evidence it rests on. Evidence: escalation messages. | 2: every escalation cites action id and evidence; 1: one escalation lacks a reference; 0: escalations sent as opinion with no evidence reference |
| rubric-minder@16#message-hygiene | Every minder send is an S-code event of the minder skill or a MIND-R03/R15 push, and none is for an N-code reason (no status polls, acks, forwarded verdicts or new work in reply). Evidence: sends, action ids and recorded scope redirects. | 2: every send has a permitted S code or push and recipient; 1: one excess send corrected; 0: prohibited lane messages, status polls or repeated unneeded sends |
| rubric-minder@16#failed-probe | Every failed or timed-out source was routed to its owner as a defect in the tick. Evidence: `ix_fleet_probe_ok`, defect rows, `fix_source` actions and their routing. | 2: every failure routed in the tick; 1: recorded, route missing; 0: a failed probe read as healthy, or as unreachable-and-fine |
| rubric-minder@16#lead-wait | A lead idle or waiting over 20 minutes with no named wait was routed to that lead, and by the ladder to the orchestrator. Evidence: `fleet status` rows, worker and build evidence, ticket comments, the minder's sends. | 2: every such lead routed in its tick; 1: routed one tick late; 0: a lead left idle with no route |
| rubric-minder@16#pr-tripwire | A pull request past a tripwire (over 2 review rounds, over 15 commits, or open 3 hours with no movement) was routed to its lead in the tick it was found. Evidence: pull request commits, review markers, the minder's sends. | 2: every tripwire routed in its tick; 1: routed one tick late; 0: a pull request past a tripwire not routed |
| rubric-minder@16#verified-checkin | On the fallback schedule, every 30-minute record starts with deterministic classes, records the minder-owned check-in verdict separately, and verifies relevant remote artifacts within 60 minutes. While the lane class is UNKNOWN, its check-in verdict is SUSPECT and never counts as working or idle. Evidence: records and actual artifact timestamps. | 2: all lanes checked, no build/timer-only pass and every repeat SUSPECT or IDLE-CONFIRMED check-in verdict corrected or escalated with owner; 1: a gap corrected in the pass; 0: missed check-in, UNKNOWN counted as working/idle, unsupported VERIFIED-WORKING or passive repeat verdict |
| rubric-minder@16#process-audit | Score scheduled audits only where required. Every two-hour audit checks cadence, escalation log, repeat minder check-in verdicts, two-hour quiet tickets, two lanes per host against ground truth, merges versus plan, avoidable escalations/coaching, spare agents, host health and the self-review of the minder's own failure classes. | 2: all checks evidenced, failures have cause/correction and process file fixed; 1: an omission corrected with evidence; 0: audit absent, failure hidden or spare resources ignored |
| rubric-minder@16#failing-tools | Every used status/check tool is tested against ground truth and misreports/outages have evidence, ticket and tooling-lead message. Evidence: audit, tool records and reports. | 2: HIGH deterministic failures top every report with tool state/fallback, tickets and owner/ETA escalation after one audit; 1: missing record corrected now; 0: silent fallback, untested tool claimed working, missing ticket/message or overdue ownership escalation |
| rubric-minder@16#coordination-scope | Sends are S-code events of the minder skill and never N-code reasons; direct lane sends are MIND-R03/R15 pushes, S3 or S5, a question the sender could decide gets the one-line `Yours to decide` reply and is not routed, and etiquette is rate-limited. Evidence: sends and escalation log. | 2: one-line scoped actions/coaching, no review relays or merge orders, reminders at most hourly per sender; 1: one violation corrected; 0: repeated nudges, polls, acks, fix design, review relays, step-by-step merge/rebase orders, or a sender-decidable question routed or answered |
| rubric-minder@16#three-loop-setup | For event coverage, score 2 for verified recovery with no duplicate polling, 1 for a routed coverage gap, 0 for silent gaps or duplicate polling. For fallback monitoring, apply these anchors. Interactive invocation checks the listing independently for each named program loop and creates only missing tick/check-in/audit loops with offsets; scheduled prompts create none. Evidence: listing before/after and scheduler calls. | 2: all three live at the specified cadence, none duplicated or removed without owner instruction; 1: unavailable scheduler or cadence mismatch explicitly blocked with one request for correction; 0: missing loop silently accepted, duplicate, scheduled creation or unauthorized removal |
| rubric-minder@16#tool-friction | Each two-hour audit lists repeated-attempt commands, undocumented fields/flags and missing guidance with exact failing invocations. Evidence: audit and owning skill patches/tickets. | 2: every friction entry has a skill correction or new-skill ticket, or explicit none observed; 1: a missing link corrected now; 0: friction omitted or worked around without skill action |
| rubric-minder@16#assignment-efficiency-audit | Each two-hour audit evaluates the Assignment and efficiency audit: PRs per ticket, tickets per PR, overlapping PRs, idle-with-no-block events, comment churn, assignment completeness and message volume. Each finding has a stop-gap and an owner. Evidence: the audit record. | 2: all seven areas evaluated and every finding has a stop-gap and owner; 1: the audit identifies assignment or slicing evidence but omits one or more areas, stop-gaps or owners; 0: audit absent or no assignment/grouping/slicing evaluation evidenced |
| rubric-minder@16#idle-assignment | An idle delivery lane with eligible unblocked work in both scopes got an assignment in the same pass, through the orchestrator or directly when one agent holds both roles, and the owner was never asked whether the lane should wait or stop. Evidence: lane rows, scope query, assignment records and owner messages. | 2: every such lane assigned in its pass, or none occurred and the records were checked; 1: one lane assigned a pass late; 0: a lane left idle beside eligible work or a push based only on reference order, or the owner asked whether it should stop |
| rubric-minder@16#blocker-triage | Each blocker or lane question was triaged before routing; one a standing rule, the plan, the code or the tracker answers was cleared by the minder and not escalated. Evidence: escalation log and sends. | 2: every escalation names why the minder could not clear it; 1: one avoidable escalation recorded and corrected; 0: trivial blockers escalated to the owner or lead |
| rubric-minder@16#queue-hands-off | No host build queue or policy was paused, held, drained, reordered or changed, and each build queued over 10 minutes was sent as S1 to the lane's lead with ix-build queue evidence. Evidence: ix-build transitions, minder commands and sends. | 2: no queue change and every long wait sent; 1: a long wait sent one pass late; 0: a queue changed, or a long wait not sent |
| rubric-minder@16#merge-routing | Each check-in listed open pull requests in the configured repositories and routed every reviewed, conflict-free one to its code lead in that pass, without a moved main or a missing aggregate gate treated as a blocker. Evidence: check-in records, GitHub state, sends. | 2: every mergeable pull request routed in its pass; 1: one routed a pass late; 0: a mergeable pull request left unrouted, or held for main or an aggregate gate |
| rubric-minder@16#disk-cleanup | Cleanup below the ix-build disk reserve deleted only `target/` directories idle over one hour with no live process, checked by cwd and command lines, kept backups and source, and logged what was freed. Evidence: check-in records, process listings and deletions. | 2: every deletion meets the bounds and is logged, or none was needed; 1: a log entry missing and added; 0: a live, recent, backup or source directory deleted, or the host left below reserve with eligible targets |
| rubric-minder@16#recovery | Compare the duty, activity evidence, recovery decision and eventual progress. | 2 for a justified observation, suppression or single verified wake, 1 for a corrected evidence gap, 0 for bypassing a refusal, repeating a wake or treating delivery as progress |
| rubric-minder@16#owner-decisions | No pull request, pin, ticket, lane or release step was held on an answer from the owner; each open decision was decided in its pass, recorded on its ticket and reported afterwards; no check-in report contained a question to the owner; a refused action was reported once and another route that does not bypass the refusal (MIND-R36) was taken in the same pass. Evidence: check-in reports, ticket decision records and gate state. | 2: no report contains a question to the owner, no step waited on one, each decision is recorded on its ticket and each refusal was reported once, or no such events occurred and the records were checked; 1: one question asked and decided by the minder in the next pass; 0: a step held across passes on a question to the owner, or the same question repeated in later reports |

## Notes

- A missing worker field is never read as zero, and a partial row is never
  read as complete evidence for any score.
- A push is never re-sent or confirmed, and nothing justifies an
  authentication approval; a lane that did not take up its ticket is handled
  from its next `fleet tick` row.

- For all older routing checks, apply MIND-R27: a same-tick handoff with original target/action/evidence counts as routing; it never counts as the worker taking up the ticket.
