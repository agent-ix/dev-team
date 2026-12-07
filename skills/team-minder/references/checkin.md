# Check-in

Steps match SKILL.md workflow step 3. Rules are numbered as in [SKILL.md](../SKILL.md#rules). A scheduled check-in creates no schedules.

## 1. Deterministic run

1. Run tick steps [1 and 2](tick.md#1-coordinator-check). Keep the time, command, exit, `complete`, lane count, classes, flags, defects and notices.
2. Execute each committed tick action once through [tick.md](tick.md), and record its run and action id. Never run `fleet tick` only to look at it.
3. A health claim needs `complete: true`, no defects and scoped rows. A missing command or partial run is a tool failure (rule 13).

## 2. Lane evidence and verdict

1. Each lane → read its ticket and remote artifacts from the last 60 minutes: pushed commit, PR activity, ticket comment or merge. Record id or URL, time, ticket and change. Read the destination to verify "posted" claims.
2. Not artifacts: a local commit, a build, a WORKING timer, a pane label, a status echo or a bot timestamp.
3. Incomplete tool, or two lanes per host → read the pane tail against the last reading, the build requests, and the branch if needed. A tail unchanged for 45 minutes needs investigation. Label this fallback; report each disagreement as a tool fault (rule 13).

| Verdict | Evidence |
|---|---|
| VERIFIED-WORKING | Tool signal shows work, and a relevant artifact is under 60 minutes old. |
| SUSPECT | Artifact missing or stale, evidence partial or conflicting, or class `UNKNOWN`. |
| IDLE-CONFIRMED | Direct observation: input-ready, no work queued, no recent artifact. |

Record the verdict apart from the lane class. A new lane stays SUSPECT until its first artifact.

## 3. Act

| Finding | Action |
|---|---|
| SUSPECT or IDLE-CONFIRMED | Record the correction, recipient and expected evidence in this pass. |
| No artifact for 60 minutes | One S5 line to the lane asking for the next push; BLOCKED → its lead. |
| Evidence gap under 60 minutes | Route to the lead or orchestrator; do not nudge the lane. |
| Same lane SUSPECT or IDLE-CONFIRMED in two check-ins | Escalate to the lead or orchestrator with both records and a named recovery owner. Follow it to a new artifact. |
| Lane UNDER or IDLE, spare agent | Route to the orchestrator for its next plan item (rule 11). |
| Host under-used | Route for capacity correction. |

Push only an already assigned ticket; new work goes through the orchestrator.

## 4. Hosts

Read memory headroom against reserve, pressure, swap, queue wait, CPU load against policy, and free disk against the configured floor. Route overload or unreadable signals at once. Below the disk floor, clean first:

1. Remove idle `target/` directories with no live process, worktrees of merged PRs and stale task caches.
2. Never delete backups, source or a directory a process uses. Use shared tools only; start no competing build.
3. Log what was freed.

## 5. Gate and merges

List open PRs in the program repositories with last update and head change, the latest release tag, gate tickets and whether main compiles. Route each reviewed, conflict-free PR for merge (rule 9), and each ticket a merge unblocked for an update.

## 6. Record and report

Append to `checkins.md`. Fill every field from a command run now, or write `NOT-READ: <reason>`.

- **F. First line:** `ON TASK CHECK: lanes working X of Y, idle lanes Z with assignment or evidence`.
- **A. Lanes:** lane, class, idle age, ticket, artifact (URL and time, else NONE), verdict.
- **B. Hosts:** cores, load, compiler processes, free disk, build queue, capacity verdict.
- **C. Work:** open in-scope tickets with holder, PR, last artifact, real blocker.
- **D. Gate:** §5 facts.
- **E. Actions:** each action, recipient and outcome; outbound message count.
- **G. Report:** at most six lines: gate; tool failures; lanes by host; host capacity; assignments sent; inventory evidence when no in-scope work remained.

Also record scheduled and actual time, prior verdicts, spare-agent disposition, open tool tickets and unresolved corrections.

Append each incoming escalation to `escalations.md`:

`time | lane | ticket/question | could-solve-alone (Y/N + reason) | answering rule | coaching sent | outcome`

A question the sender can decide gets one `Yours to decide: <rule>. Record it on the ticket.` line and is not routed. A repeat from one lane goes to its planner or code lead as a brief defect.

## Latest Linear comment

`linear issue comment list` returned comments newest first in one observed run; do not rely on order or `tail`.

```bash
linear issue comment list <ticket> --json > <comments-json>
jq '{latest: (.nodes | max_by(.createdAt) | {id, createdAt, body}), pageInfo}' <comments-json>
```

Empty `nodes` is no evidence. If `hasNextPage` is true, page through before calling a comment absent. Keep the raw result.
