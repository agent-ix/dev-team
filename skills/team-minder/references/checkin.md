Read and apply the [first rule in SKILL.md](../SKILL.md) before this check-in.

# Verified check-in — every 30 minutes

Run only this procedure from a scheduled check-in; never create schedules here (MIND-R28). Read scope, recipients, host policy and plan from the [program settings table](../../program-setup/SKILL.md#where-each-setting-lives). First run the [coordinator guard](../SKILL.md#coordinator-guard) step; preserve unresolved and suppressed conditions for outcome verification.

## Evidence and verdict (MIND-R24)

Before any claim that "no work is available", "nothing unheld" or a lane is "idle", take a fresh inventory in this same pass: open tickets by state, blocker relations, open PRs and lane panes. Cite each source query and its UTC observation time in the check-in log, and link the claim to that inventory. Stale or unavailable evidence cannot support the claim. Any claim without this same-pass inventory is a finding; record it and correct it with verified facts.

1. Start with `ix-board fleet status --json` and `ix-board fleet tick --json`. Keep timestamp, command, exit status, `complete`, lane count, every lane class, `stale_order` flag, defect and notice. Execute and route every committed action from this run exactly once through [tick.md](tick.md) in this pass; record its run/action id and execution so another loop does not replay it. Never consume a tick merely to inspect it. Require `complete: true`, no defects and trustworthy scoped rows for health claims; exit 0 alone is insufficient. Notices do not make a run incomplete. For every `UNKNOWN` row, investigate the pane first and never push work. A missing command or incomplete run is a tool failure, not a healthy fleet.
2. For every configured lane, read its own ticket and remote artifacts: pushed branch commit, PR activity, ticket comment or merge in the preceding 60 minutes. Record artifact id/URL, observed timestamp, ticket and what changed. A status echo, bot timestamp or unrelated comment does not establish progress. Verify claims such as “posted” by reading the destination. A local-only commit, build (queued, running or finished), WORKING timer or pane label is not an artifact. For a newly started lane record its start time; its check-in verdict remains SUSPECT until evidence exists, without sending a 60-minute stall message early.
3. Use hand evidence only for incomplete/undetermined tools and the two-lane spot check per host: read pane tail and compare it to the last reading; inspect actual build requests and, when needed, the worktree/branch. A long unchanged tail or background-agent wait (over 45 minutes) needs investigation, not a WORKING verdict based on a timer. Keep hand evidence labelled as fallback. Report every disagreement with both readings under MIND-R26; a status contradiction is an ix-board project tool fault, not a lane fault. Do not silently replace the deterministic classification.

The check-in verdicts below belong to this minder procedure. They are recorded separately from the lane class and never replace it. While a lane class is `UNKNOWN`, keep its check-in verdict `SUSPECT`; it can never be `VERIFIED-WORKING` or `IDLE-CONFIRMED`. Pane investigation does not by itself change the lane class.

| Minder check-in verdict | Required evidence |
|---|---|
| VERIFIED-WORKING | Deterministic signal supports current work (or explicitly labelled ground-truth fallback resolves an unavailable signal), and a relevant remote artifact exists within 60 minutes; no unresolved contradictory evidence. |
| SUSPECT | Artifact absent/stale, incomplete or conflicting evidence, stuck tail or unexplained wait; builds alone never clear it. Keep unavailable evidence explicit. |
| IDLE-CONFIRMED | Direct observation confirms an input-ready lane with no active/queued work and no recent relevant artifact. A tool's IDLE class alone is insufficient. |

Keep the deterministic class and minder check-in verdict as separate fields. For `UNKNOWN`, inspect the pane first and do not push work; while the class remains unknown, the check-in verdict remains SUSPECT. `UNREACHABLE` remains unreachable, never fabricated idle. A known `IDLE` class requires a closed session turn and known build and child-work facts. Notices are recorded but are not defects and do not by themselves make the status run incomplete.

## Action and capacity

The configured plan is the scope file and the lanes' `agent-msg work scope`, including the configured ix-board focus when that is the assigned scope; apply the [scope definition and query rules](../SKILL.md#invocation-and-configuration). Never hard-code focus or initiative names.

Check every assignment in this pass: it must name a ticket in that scope and cite fresh structured scope query evidence. A stop order names the ticket, its relation to the scope and the reason for stopping; an outside-scope claim explains why with query evidence. Unavailable membership is not proof of exclusion. An assignment without its in-scope source ticket, or an unsupported stop order, is a finding; backlog is never a source. Record the ticket, scope query output, command, UTC observation time and any finding in the check-in log. If no scope is set, or no ticket in it is available for a lane, report that to the owner with the query output, any configuration/query failure and fresh inventory evidence; never fill the lane from outside the scope.

Record capacity verdict separately from activity: `FULL` means configured coder slots per lane are staffed and host CPU/memory targets are met; `UNDER` means capacity remains below target and useful work/load can be added; `IDLE` means capacity is available with no assigned work/load. Read targets from the program settings table. A recent artifact proves activity, not `FULL`. In this pass, route each `UNDER`/`IDLE` lane to the orchestrator for its next item from the plan and each under-used host for capacity correction. Missing target or evidence is `UNKNOWN`.


In the same pass, investigate each SUSPECT/IDLE-CONFIRMED lane and record the concrete correction, recipient and expected evidence. A 60-minute no-artifact stall gets one line naming the stall and asking for the next push; if BLOCKED, route to its lead (MIND-R19, MIND-R27). Before 60 minutes, route the evidence gap to the lead/orchestrator; do not nudge the worker. Push only an already assigned ticket under the tick rules; new work and spare-agent assignments go through the orchestrator. Never design the fix or forward review findings.

Compare the prior check-in. A second consecutive SUSPECT/IDLE-CONFIRMED verdict (including switching between them) is a process failure: escalate to the configured lead/orchestrator in this pass with both records and a named recovery action/owner; do not leave it as another passive watch. Escalation is not proof that the lane recovered. Follow through to new artifact evidence.

Read configured host-health signals: memory headroom against reserve, memory pressure/PSI where available, swap/compressor, queue wait, CPU load against policy and free disk against the configured floor. Route overload or unreadable health signals immediately. Use shared admission and cleanup tools only; never delete a live process's targets or source/backups, invent cleanup scripts or start competing builds. List spare agents: route each to the orchestrator for its next item from the plan. Respect program ownership and host build capacity (MIND-R25).

## Gate and merges

List open pull requests in the scope file's repositories with their last update and head change, the latest release tag, the state of the gate tickets and whether main compiles. Route each reviewed, conflict-free pull request to its code lead for merge in this pass (MIND-R34). Route tickets that a merge unblocked for an update.

## Records and report

Fill every field from a command run in this pass, or write `NOT-READ: <reason>`. Append the record to `~/.local/state/dev-team/<program>/checkins.md`:

- **A. Lanes:** lane, class, idle age, ticket, artifact (URL and time within 60 minutes, else NONE), check-in verdict. A working lane with no artifact is SUSPECT.
- **B. Hosts:** cores, load, compiler process count, free disk against the configured floor, build queue, capacity verdict. Below the floor, clean first: idle `target/` directories with no live process, worktrees of merged PRs, stale task caches. Never delete backups, source or a directory in use. Log what was freed.
- **C. Work:** open in-scope tickets with holder, PR, last artifact and real blocker. Idle lanes are handled under the [delivery rules](../SKILL.md#delivery-rules) in this pass.
- **D. Gate:** the gate and merge facts above.
- **E. Actions:** every action taken in this pass, with recipient and outcome. Act on everything found before closing the record.
- **F. Log line:** the record starts with `ON TASK CHECK: lanes working X of Y, idle lanes Z with assignment or evidence`, then A to E and the outbound message count.
- **G. Report:** the short report below.

Also record the scheduled and actual UTC time, the deterministic run and result, fallback or contradictory readings, prior verdicts, spare-agent disposition and open tool tickets. Preserve unresolved corrections for the next check-in.

For every incoming escalation append to `~/.local/state/dev-team/<program>/escalations.md`:

`time | lane | ticket/question | could-solve-alone (Y/N + reason) | answering rule | coaching sent | outcome`

Triage before routing a question (SKILL.md Communication). A question the sender can decide gets one line, `Yours to decide: <rule>. Record it on the ticket.`, and is not routed. A repeat from the same lane means a brief or skill invites it: route the text to the owning planner or code lead to fix. Do not acknowledge status messages (MIND-R27).

Report in at most six lines. Put the gate first. Then list open deterministic-tool failures (HIGH, ticket, owner/ETA, fallback) and lanes by host with verdict counts and exceptions. End with host capacity, assignments sent, and the inventory evidence when no in-scope work remained. A healthy summary must be backed by the record.

## Reading the latest Linear comment

A real run of `linear issue comment list SWM-431 --json` with CLI 2.6.0 on 2026-11-28 returned 14 comments **newest first**: the first `createdAt` was `2026-11-28T04:40:36.771Z`, the last `2026-11-28T01:13:12.253Z`; `pageInfo.hasNextPage` was false. Do not use `tail` to infer the latest comment. Ordering is observed for that version/run, not a promise about every CLI version.

```bash
linear issue comment list <ticket> --json > <comments-json>
jq '{latest: (.nodes | max_by(.createdAt) | {id, createdAt, body}), pageInfo}' <comments-json>
```

Read the body and its relation to the lane's ticket. Empty nodes means no evidence. If `hasNextPage` is true, resolve pagination using the installed CLI's documented facilities before claiming a comment absent; never treat the returned page as exhaustive. Keep the raw result for audit.
