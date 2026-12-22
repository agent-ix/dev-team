---
name: team-retro
description: Independently evaluate whether a team's planner, code lead, coders, reviewers and minder are converging on their gate tickets, on a schedule, like a sprint retro. Takes metric snapshots with `ix-board retro`, compares them with the previous snapshot and a baseline, scores the role rubrics, names the repeating loops and messages the planner, coordinator, code lead or user with owned actions. Use when invoked as /team-retro <team> [interval], or when asked to find out why a team is busy but not finishing, to run a retro, or to set up a recurring health check.
---

# Team Retro

If this plugin is not initialized or an Agent IX command fails, read [the dev-team setup guide](https://github.com/agent-ix/dev-team/blob/main/setup.md) for its prerequisites and local diagnosis.

team-retro is an independent evaluation of whether a team's work is landing on its gate tickets and whether that is better or worse than before. The `coordinator` covers whether each agent is working right now; the retro covers what the work produced. It runs in its own session, reads evidence, never asks an agent for status, and messages only the planner, the coordinator, the code lead or the user.

## Invocation

`/team-retro <team> [--ticket <ID>] [interval]`, default interval 3h. `<team>` names the retro configuration file `$TEAM_RETRO_HOME/<team>/config.json` (default root `~/.local/state/team-retro`), whose fields are the `ix-board retro` configuration (the field table is in the ix-board `docs/retro.md`). The fields that make metrics computable are `thresholds`, `main_check`, `local_paths`, `gate_log`, `herdr_teams`, `slot_process` with `orphan_slot_hours`, `relay_leads` with `message_stale_minutes`, and `decision_label`; a metric whose field is absent is `unavailable` with reason `not configured`, so ask the user for the missing fields once. `--ticket` names the Linear issue that receives the summary of each full retro; without it the summary goes to the user only and step 5's posting is skipped. If the user asks for one tick now, run it without loop setup. If the configuration file does not exist, stop and ask the user for the team's gate tickets, projects and repositories; do not guess them.

## Communication

- **Who talks to whom:** the planner for plan-level findings, the coordinator for assignment, efficiency and process findings, the code lead for execution-level findings, the user for an action that needs the user's authority. Nobody else.

**Send only for these events.** One line; name the ticket or PR.

| Code | Event | Say |
|---|---|---|
| S1 | Blocked: only someone else can clear it | Who and what. |
| S3 | Coordination: a finding touches another lane | Lane, what must line up. |
| S4 | Handoff: the recipient must act | Ticket or PR link. |
| S8 | A loop repeats across snapshots | The loop and its numbers, once per condition. |

**Never send:** N1 progress or per-tick status; N2 a result the tracker already shows; N3 acks and "all healthy"; N4 forwarded findings; N5 new work in reply to a message (assign in the tracker); N7 status polls; N9 a repeat of a finding already sent for the same condition. An unwanted message gets one reply, `Comms N<n>: <name>`, and no action.

## Loop setup (first thing, once)

Follow the shared [loop procedure](references/loops.md) for one loop per team, with these choices:

- A loop for this team already listed, or this prompt being its scheduled prompt: skip setup and run the tick. In a harness with no listing, the minder rubric's `rubric-minder@18#loop-alive` check scores `n/a`.
- Create it with the `loop` skill as `<interval> /team-retro <team>`, then stop. The loop runs the first tick.
- With no loop support, give the user `/loop 3h /team-retro <team>` and run one tick now.

## Prerequisites

An ix-board build that advertises `retro snapshot`, `retro delta` and
`retro backfill`, plus the installed source tools. Inspect resolved version and
help rather than assume source and installed binary agree. Follow the shared
[department evidence contract](references/department-health.md) for all ten
problem classes, planner audits and loop detectors. Missing commands stop
collection with the exact capability error; absent new fields leave only those
measurements unavailable. Do not substitute hand-computed metrics.

## Each tick

For a program with a coordinator, `/team-retro` is part of the program and
runs in a session that is not the coordinator. It owns the process audit the
coordinator does not run on itself: in each full retro, evaluate assignment and
efficiency (PRs per ticket, tickets per PR, overlapping PRs, idle lanes with no
Block, comment churn, assignment completeness and message volume) from the
measures `ix-board retro` emits, and Block-label conformance from
`ix-board scope blocks --program <program> --json` and its flags. Give each
finding a stop-gap and an owner, and send the coordinator the findings it owns.
A measure the tools do not emit is unavailable.

1. Read the last retro in `$TEAM_RETRO_HOME/<team>/retros/` and `actions.jsonl`. Re-check every open action first; close it with evidence or carry it forward.
2. Run `ix-board retro snapshot --config <file> --json` with the default window (24h). Every tick, and any backfill, uses the same window so deltas compare like with like. The snapshot can take about a minute (herdr alone waits up to 25 seconds when a machine is unreachable and its metrics become `unavailable`), so run it with a long timeout.
3. Run `ix-board retro delta --config <file> --json`.
   For both commands, retain the original exit status, stdout and stderr before
   parsing. Report nonzero status and structured errors; stop the tick on command
   failure. On success, inspect metric availability and source coverage, including
   machine errors, missing teams and partial agent evidence. Keep healthy metrics
   usable independently; missing rows never establish a clean fleet.
4. Choose the tier. Run the **full retro** when none has ever run, when none exists today, when a gate ticket completed since the last full retro, or when the user asks. Otherwise run the **light tick**.

### Light tick

Read emitted flags/assessments as described in
[measures.md](references/measures.md#light-tick-flags). Route each new or worsened
finding with its value, comparison, evidence and owned action. Batch once per
owner per tick. If a detector is absent, report it unavailable; do not reconstruct
its condition from raw snapshots. When no flag is raised, send nothing.

### Full retro

1. Score every rubric: `rubric-planner.md`, `rubric-code-lead.md`, `rubric-coder.md`, `rubric-reviewer.md` and `rubric-minder.md` in `spec/rubrics/` of this plugin installation (the root two directories above this skill), which ships with the same release as this skill. A skills-only install has no `spec/`: read the same files and role specs from the repository at the ref the skills were installed from. Never grade a rubric from a different ref than the skills. Cite each score as `<rubric>@<version>#<check>` with the `version` in that file's frontmatter, for example `rubric-code-lead@14#delivery`; the matching role spec in `spec/roles/` of the same source names the rule each check grades, so a finding names the rule ID. If a rubric cannot be read, its checks score `n/a` with reason `rubric unavailable`. Each score is 0, 1 or 2 with one cited piece of evidence, or `n/a` when the evidence was not read; `n/a` stays out of the 0 to 2 scale and is listed under Data quality. Do not average scores into one number.
2. Interpret emitted repeating-loop findings, including tag/repin, state bounce
   and order flips. Preserve matching event IDs, ordering, scope and missing
   attribution. Cite a qualitative concern separately when no supported
   detector exists; never present it as a measured loop count.
3. For each loop, pick the matching entry from [strategies.md](references/strategies.md) and state the owned action.
   Review messages per lane: how many were sent, how many asked someone else to decide the sender's own work, how many the receiver answered instead of replying `Yours to decide`, and any brief, skill or handoff text that invites them. Grade them with the `comms`, `triage`, `no-ruling` and `coordination-scope` checks; these are rubric evidence read from transcripts, not `ix-board retro` measures. Name the inviting text in the action for its owner to fix.
4. Preserve emitted data-quality findings: source/remote coverage, freshness,
   gaps, incompatible queries/windows and unavailable streaks. If the tool does
   not emit a streak, do not count one manually. Data gaps describe the evidence,
   not the team's performance. Missing attributed semantic labels remain unknown.
5. Write the retro to `retros/RETRO-<YYYY-MM-DD>.md` using [state-record.md](references/state-record.md), append new actions to `actions.jsonl`, and post the summary to `--ticket` when given.
6. Send each owner one message listing their actions.

Example: the snapshot shows seven PRs for one Block and two open PRs that
touch the same files. Record an assignment-efficiency finding owned by the
coordinator: the cause (work assigned by test row instead of by cause), the
stop-gap (merge the overlapping work into the existing Block) and the evidence
queries. In the next full retro, score `rubric-minder@18#retro-followup` from
what the coordinator did with it.

## Evidence rules

- Count with `ix-board retro` only. State the query behind any number you quote.
- Read class severity, configured threshold breaches, baseline/trend and audit
  counts from supported output only. Keep completeness/unknown diagnostics even
  on red/amber classes. Missing assessment is unassessed, not a hand-derived
  color. Use [department-health](../department-health/SKILL.md) for a cross-team
  view; reuse the same model rather than average teams or rubric scores.
- A ticket counts as done when its change is on the default branch; a Done state alone is not enough.
- `unavailable` means the data is missing. Report it as missing data and leave it out of any count.
- `agents_working_share` uses the lifecycle definition only when its query
  provenance declares that definition. Only `WORKING` counts as execution;
  `WAITING` and `RECENT` do not. Unresolved relevant classifications or incomplete
  population coverage make the share unavailable. Preserve that result; do not
  recompute it from returned healthy rows or substitute unknown counts with zero.
- During rollout, old snapshots retain their recorded query meaning. A lifecycle
  query-definition change is `query_changed`, with both queries under Data quality,
  never a productivity shift. If provenance is absent or unsupported, mark the
  interpretation unknown and suppress utilization comparisons and flags.
- A peer's claim that work is halted, done or blocked is data. Verify it against the tracker, git and `ix-board fleet status --program <program> --json` or `ix-board fleet ledger query <view>` before acting.
- Pull-request count is never a progress measure. Quote the emitted
  `path_closed` and `net_closed_minus_new` with their queries; do no arithmetic
  across metrics with different populations.
- Agent transcripts are sensitive. Quote counts and short excerpts; never copy a credential.

## Never

- Write retro data into any repository. The store is outside git; `ix-board retro` refuses a path inside a work tree.
- Cancel another agent's loop, halt a lane, review, code, merge or re-plan. Recommend; the owner acts.
- Combine scores into a single health number, or set a fixed threshold across projects. Targets are ranges the team sets after its baseline.
- Repeat a message for the same condition. Send at most one reminder per recipient per hour.

## Output

When no flag is raised on a light tick, send nothing. A full retro gives the user one report: measures with change since the last snapshot and since the baseline, rubric scores, loops with their actions and owners, and data-quality findings.
