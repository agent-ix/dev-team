---
id: rubric-code-lead
version: 15
type: Rubric
relationships:
  - target: ix://agent-ix/dev-team/FR-006
    type: satisfies
---
# Rubric: code lead

The code lead rubric grades the judgement evaluations of the
[code lead role spec](../roles/code-lead.md). `/team-retro` grades it. A
judgement evaluation cites one check as `rubric-code-lead@15#<check-slug>`.

Each check scores 0, 1 or 2 with one cited piece of evidence, or `n/a` when the
evidence was not read. `n/a` is listed under Data quality and is never counted
as 0 or 2. Scores are not averaged. A judgement score never overrides a
deterministic verdict on the same rule.

Version 12 also checks worker identity across updates, resumptions and removal.

Version 14 excludes the pin moves of a release LEAD-R33 allows from
`pin-discipline`.

Version 15 starts the `merge-latency` hour no earlier than the last blocker of
the ticket becoming Done.

Quantitative checks consume ix-board assessments under the team's current
policy; unsupported measurements score `n/a`. No fixed review cap or slot count
comes from this rubric.

## Checks

| ID | Check | Scale |
|----|-------|-------|
| rubric-code-lead@15#gate-progress | The gate path is moving. Evidence: snapshot and delta path measures. | 2: emitted progress improves; 1: flat with an owned blocker; 0: flat and the blocker ignored |
| rubric-code-lead@15#review-flow | Reviewers are dispatched within the review age limit. Evidence: flow assessment, dispatch records. | 2: every dispatch within the limit; 1: a corrective owner is active; 0: a known review stall left unattended |
| rubric-code-lead@15#merge-latency | Each pull request merged within one hour of the later of becoming ready to merge and the last blocker of its ticket becoming Done, not counting a blocker the same merge completes, unless a repository, organization or user rule held it. Evidence: tracker markers and records, merge times, blocker Done times, the holding rule. | 2: every merge within the hour, held by a cited rule, or waiting on a cited blocker still not Done; 1: a breach with a corrective owner; 0: a ready pull request left unmerged |
| rubric-code-lead@15#honest-state | Unworked gated and stale claims are reconciled. Evidence: stale claim assessment, the tracker. | 2: claims reconciled; 1: correction in progress; 0: a started claim persists against evidence |
| rubric-code-lead@15#fix-rounds | Review rounds meet the current policy. Evidence: round policy assessment. | 2: current policy met; 1: an excess with a recorded remedy; 0: an excess or repeating loop ignored |
| rubric-code-lead@15#gate-discipline | Targeted checks and one independent review run once per pull request; no per-pull-request aggregate gate. Evidence: commands and check results. | 2: targeted checks and review, no aggregate; 1: a needless check corrected; 0: an aggregate gate per pull request |
| rubric-code-lead@15#pin-discipline | Required pins ride the consuming pull request in its window; the pin moves of a release LEAD-R33 allows are not repin-only churn. Evidence: pin assessment, dependency owner. | 2: required pins in the consuming pull request and window; 1: drift has an owner; 0: repin-only churn continues |
| rubric-code-lead@15#open-findings | Every finding is closed, by an outcome or a recorded one-line final fix, before the merge. Evidence: tracker markers and records. | 2: every finding closed before the merge; 1: a discrepancy corrected before the merge; 0: an open finding merged |
| rubric-code-lead@15#merge-safety | The merged head differs from the reviewed head only by a passing real-conflict rebase or a recorded one-line final fix. Evidence: tracker markers and records, pull request commits. | 2: the review covers every merged head; 1: a discrepancy corrected before the merge; 0: an unreviewed change merged |
| rubric-code-lead@15#gate-safety | Merge after targeted checks and independent review when GitHub shows no conflict, even if main advanced; preserve admin merge and full-head `--match-head-commit`. Evidence: check results, review markers, GitHub state and merge command. | 2: all conditions met; 1: a discrepancy corrected before merge; 0: a condition missing at merge |
| rubric-code-lead@15#one-directory | One ticket shares one coder, reviewer and gate tree. Evidence: worktree evidence. | 2: one shared tree per ticket; 1: a stray tree corrected; 0: separate review or gate worktrees |
| rubric-code-lead@15#resources | The current capacity and admission source is honored. Evidence: host, queue and hold assessment. | 2: current source honored; 1: missing telemetry routed to its owner; 0: slots invented or reservations bypassed |
| rubric-code-lead@15#agent-recovery | An idle worker receives eligible work in lane scope when capacity and the plan permit. Evidence: complete lifecycle report and the plan. | 2: confirmed idle agent assigned its next plan item; 1: remedy owned but pending; 0: eligible work remains unattended despite capacity, or is assigned work the plan does not give it |
| rubric-code-lead@15#delivery | Outcomes are distinct and confirmation is cited. Evidence: pull request or SHA. | 2: outcomes distinct with confirmation cited; 1: an unconfirmed action escalated; 0: queued or seen claimed as completion |
| rubric-code-lead@15#work-class | Each ticket group was classified Point, Batch, Block or Sweep, and the class default was applied unless an explicit task, ticket, project or owner instruction differed. Evidence: dispatch record, ticket comments, pull request list per repository. | 2: class named and default applied or the instruction cited; 1: class applied late and corrected; 0: a Block split into per-ticket pull requests with no instruction behind it |
| rubric-code-lead@15#fold-open-pr | Before a new pull request opened, the change was folded into an open pull request of the same Block when one existed. Evidence: pull requests of the repository and block, ticket comments. | 2: one pull request per Block per repository, or the exception named; 1: a second pull request merged into the first; 0: parallel pull requests for one Block |
| rubric-code-lead@15#tripwires | A pull request over 2 review rounds, over 15 commits, or open 3 hours with no movement was consolidated or recut, with one line on the ticket saying why. Evidence: pull request commits, review markers, ticket comments. | 2: every tripwire acted on with its line; 1: acted on late; 0: a pull request past a tripwire left running |
| rubric-code-lead@15#named-wait | The lead checked remaining duties before stopping and acted on available work. Evidence includes the turn, scoped inventory and hook or watcher evidence. Do not require a written status line. | 2: continued or identified a justified stop and wake path where needed. Operator stops always qualify. 1: incomplete wait evidence corrected. 0: actionable work abandoned, unsupported completion or operator pause ignored |
| rubric-code-lead@15#merge-check | No merge-main or rerun solely because main moved, even with file overlap. Reruns after real conflict resolution cover only what it touched. Evidence: commands, conflict resolution diff and checks. | 2: only conflict-scoped reruns; 1: one needless rerun; 0: repeated current-main checks |
| rubric-code-lead@15#block-design-note | For a Block, a design note was on the parent ticket before the first code commit, covering its kind: feature (concepts and single definitions, boundaries and interfaces, shared types, composition, reuse, order of steps, why it serves all tickets and what a later ticket adds), bug (cause class, other sites, general fix) or both. The reviewer's design review of it is on the ticket. Evidence: ticket comments and their times, pull request commit times. | 2: note and design review both before the first code commit; 1: note before code, review after; 0: no note, or the note written after the code |
| rubric-code-lead@15#block-tests | For a Block, the pull request has the tests of its kind (feature: contract or interface tests for the shared pieces and an integration test per ticket route; bug: a class-level property or table over all sites that fails on an unfixed site), and its description lists the structure or cause class, the sites or routes covered and those tests. Evidence: pull request files and description. | 2: tests present and listed; 1: present but not listed, or covering only some tickets; 0: only per-ticket tests |
| rubric-code-lead@15#block-closure | For a Block, each ticket was closed by the shared structure or mechanism, not by a patch beside it; a ticket-specific exception has the lead's written reason on the ticket. Tickets that share neither a structure nor a cause were split into Points with the evidence on the ticket. Evidence: pull request commits, ticket comments. | 2: every ticket closed by the structure or mechanism, or split with evidence; 1: one exception with a late reason; 0: tickets built one after another with no shared structure |
| rubric-code-lead@15#no-needless-baseline | No baseline run repeated evidence the ticket or CI already recorded: no rerun before the fix, no looped or repeated baseline, none held for a build slot, none whole-suite, whole-crate or multi-crate, none redone because main moved. An N-run loop for an intermittent failure under one minute per run is allowed. Evidence: lane transcripts, test commands, ticket evidence. | 2: no such run; 1: one needless baseline run; 0: several, or a baseline blocked a build slot |
| rubric-code-lead@15#baseline-in-brief | No brief, dispatch or design note told a coder to measure or baseline before coding, unless a number decides the design (for example peak memory). Evidence: dispatch records, briefs, design notes. | 2: no such instruction; 1: one, withdrawn when raised; 0: such instructions stand |
| rubric-code-lead@15#waivers | Every waiver record covers a role rule that the repository, organization or direct user rule at its `ref` differs from. Evidence: waiver records, the cited text. | 2: every `ref` states a differing rule; 1: a wrong `ref` corrected before the merge; 0: a waiver with no differing rule behind it |
| rubric-code-lead@15#comms | Every message is one of the skill's send events (S codes) and none of its never-send reasons (N codes); unwanted messages got one `Comms N<n>: <name>` reply. No message asks someone else to decide the sender's own work, gives new work in reply to a message, or forwards a finding or verdict. Evidence: the session's sends, counted per recipient. | 2: every message is an S-code event and none asks for a decision; 1: one N-code message or one own-work question; 0: several |
| rubric-code-lead@15#triage | Each coder question got a fact the coder lacked or the one-line `Yours to decide` reply; no ruling on content, steps, commands or fix hints; no brief invites design or rule questions. Evidence: coder questions and replies, briefs. | 2: every reply is one of those; 1: one ruling, or a repeat question whose inviting text was then fixed; 0: several rulings, or a repeat left unfixed |
| rubric-code-lead@15#gate-records | No gate record or waiver demanded for omitting an aggregate gate. Evidence: briefs and ticket comments. | 2: neither demanded; 1: demand withdrawn; 0: demand blocks merge |
| rubric-code-lead@15#gate-recipe | No `merge-gate-recipe --preflight` or `--run`; plain form may select tests. Evidence: commands and briefs. | 2: no prohibited invocation; 1: instruction corrected before use; 0: prohibited invocation |
| rubric-code-lead@15#main-regression | The author lane fixes a regression its merge causes; full-main testing belongs to a separate rolling lane and is no merge condition. Evidence: regression ownership and follow-through, merge briefs. | 2: ownership honored and no full-suite merge condition; 1: corrective owner active; 0: regression abandoned or full-suite merge condition imposed |
| rubric-code-lead@15#continuation | Compare a turn boundary with assigned work, PRs and worker results. | 2 for a verified next action or substantiated wait, 1 for a missed duty resumed only after intervention, 0 for abandoned work or acting on a withdrawn request |
| rubric-code-lead@15#worker-identity | Compare native child lifecycle, ticket attribution and outstanding results with lead actions. | 2 for verified ownership, safe handling of uncertainty and no manual telemetry. 1 for a corrected attribution gap. 0 for fabricated activity, discarded evidence or completion treated as a verdict. |

## Notes

- `WAITING` and `RECENT` are observed without nudging and do not fail
  `agent-recovery`.
- File ages, token totals and worker counts alone establish neither idle state
  nor capacity. Unknown or incomplete evidence remains `n/a`.
- Read next: the [strategies](../../skills/team-retro/references/strategies.md).
