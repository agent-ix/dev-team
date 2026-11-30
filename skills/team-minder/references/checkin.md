# Verified check-in — every 30 minutes

Run only this procedure from a scheduled check-in; never create schedules here (MIND-R28). Read site configuration for scope, recipients, host policy, plan and record locations.

## Evidence and verdict (MIND-R24)

1. Start with `ix-board fleet status --json` and, when installed, the committed `ix-board fleet tick --json` output. Keep timestamp, command, exit status, `complete`, lane count, every lane class and every defect/probe failure. Execute and route every committed action from this run exactly once through [tick.md](tick.md) in this pass; record its run/action id and execution so another loop does not replay it. Never consume a tick merely to inspect it. Partial output is usable only for the rows it actually contains; an empty or undetermined fleet is never healthy. Missing `fleet tick` is a recorded tool gap, not permission to fabricate a run.
2. For every configured lane, read its own ticket and remote artifacts: pushed branch commit, PR activity, ticket comment or merge in the preceding 60 minutes. Record artifact id/URL, observed timestamp, ticket and what changed. A status echo, bot timestamp or unrelated comment does not establish progress. Verify claims such as “posted” by reading the destination. A local-only commit, build (queued, running or finished), Working timer or pane label is not an artifact. For a newly started lane record its start time; it remains SUSPECT until evidence exists, without sending a 60-minute stall message early.
3. Use hand evidence only for incomplete/undetermined tools and the two-lane spot check per host: read pane tail and compare it to the last reading; inspect actual build requests and, when needed, the worktree/branch. A long unchanged tail or background-agent wait (over 45 minutes) needs investigation, not a Working verdict based on a timer. Keep hand evidence labelled as fallback. Report every disagreement with both readings under MIND-R26; do not silently replace the deterministic classification.

| Verdict | Required evidence |
|---|---|
| VERIFIED-WORKING | Deterministic signal supports current work (or explicitly labelled ground-truth fallback resolves an unavailable signal), and a relevant remote artifact exists within 60 minutes; no unresolved contradictory evidence. |
| SUSPECT | Artifact absent/stale, incomplete or conflicting evidence, stuck tail or unexplained wait; builds alone never clear it. Keep unavailable evidence explicit. |
| IDLE-CONFIRMED | Direct observation confirms an input-ready lane with no active/queued work and no recent relevant artifact. A tool's IDLE class alone is insufficient. |

Keep the deterministic class and check-in verdict as separate fields. An undetermined reachable lane is acted on as idle under MIND-R01 while its verification verdict stays SUSPECT until checked; an unreachable host remains UNREACHABLE, never fabricated idle.

## Action and capacity

Record capacity verdict separately from activity: `FULL` means configured coder slots per lane are staffed and host CPU/memory targets are met; `UNDER` means capacity remains below target and useful work/load can be added; `IDLE` means capacity is available with no assigned work/load. Read targets from site configuration. A recent artifact proves activity, not `FULL`. In this pass, route each `UNDER`/`IDLE` lane to the minder for more ready work and each under-used host for capacity correction. Missing target or evidence is `UNKNOWN`.

Record capacity verdict separately from activity: `FULL` means configured coder slots per lane are staffed and host CPU/memory targets are met; `UNDER` means capacity remains below target and useful work/load can be added; `IDLE` means capacity is available with no assigned work/load. Read `coder_slots_per_lane`, CPU target and memory target from site configuration. A recent artifact proves activity, not `FULL`. In this pass, route each `UNDER`/`IDLE` lane to the minder for more ready work and each under-used host for capacity correction. Missing target or evidence is `UNKNOWN`.

In the same pass, investigate each SUSPECT/IDLE-CONFIRMED lane and record the concrete correction, recipient and expected evidence. A 60-minute no-artifact stall gets one line naming the stall and asking for the next push; if BLOCKED, route to its lead (MIND-R19, MIND-R27). Before 60 minutes, route the evidence gap to the lead/orchestrator; do not nudge the worker. Push only an already assigned ticket under the tick rules; new work and spare-agent assignments go through the orchestrator. Never design the fix or forward review findings.

Compare the prior check-in. A second consecutive SUSPECT/IDLE-CONFIRMED verdict (including switching between them) is a process failure: escalate to the configured lead/orchestrator in this pass with both records and a named recovery action/owner; do not leave it as another passive watch. Escalation is not proof that the lane recovered. Follow through to new artifact evidence.

Read configured host-health signals: memory headroom against reserve, memory pressure/PSI where available, swap/compressor, queue wait, CPU load against policy and free disk against the configured floor. Route overload or unreadable health signals immediately. Use shared admission and cleanup tools only; never delete a live process's targets or source/backups, invent cleanup scripts or start competing builds. List spare agents: request useful work or independent read-only review through the orchestrator, or record why they remain unassigned. Respect program ownership and host build capacity (MIND-R25).

## Records and report

Append to the configured check-in record: scheduled/actual UTC time, deterministic run/result, lane/ticket/class/verdict, artifact reference/time, fallback or contradictory readings, prior verdict, action/recipient/outcome, host health, spare-agent disposition, merges versus plan, open tool tickets and outbound message count. Preserve unresolved corrections for the next check-in.

For every incoming escalation append to the configured escalation log:

`time | lane | ticket/question | could-solve-alone (Y/N + reason) | answering rule | coaching sent | outcome`

Triage before routing a question (SKILL.md Communication). A question the sender can decide gets one line, `Yours to decide: <rule>. Record it on the ticket.`, and is not routed. A repeat from the same lane means a brief or skill invites it: route the text to the owning planner or code lead to fix. Do not acknowledge status messages (MIND-R27).

Report in at most six lines: open deterministic-tool failures first (HIGH, ticket, owner/ETA, fallback), verdict counts and exceptions, corrections, merges versus plan, host-health/capacity issues and spare-agent disposition. A healthy summary must be backed by the record.

## Reading the latest Linear comment

A real run of `linear issue comment list SWM-431 --json` with CLI 2.6.0 on 2026-11-28 returned 14 comments **newest first**: the first `createdAt` was `2026-11-28T04:40:36.771Z`, the last `2026-11-28T01:13:12.253Z`; `pageInfo.hasNextPage` was false. Do not use `tail` to infer the latest comment. Ordering is observed for that version/run, not a promise about every CLI version.

```bash
linear issue comment list <ticket> --json > <comments-json>
jq '{latest: (.nodes | max_by(.createdAt) | {id, createdAt, body}), pageInfo}' <comments-json>
```

Read the body and its relation to the lane's ticket. Empty nodes means no evidence. If `hasNextPage` is true, resolve pagination using the installed CLI's documented facilities before claiming a comment absent; never treat the returned page as exhaustive. Keep the raw result for audit.
