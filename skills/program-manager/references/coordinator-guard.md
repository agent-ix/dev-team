# Coordinator check

Run the shared check at the start of every coordinator wake, including scheduled
minder ticks, check-ins, audits and orchestrator cycles:

```bash
ix-board coordinator check --program <program> --json --timeout 30s
```

Run it once per wake; reuse that same-wake result when entering a linked
procedure that also calls for the check.

Use the program key from `[programs.<program>]` in the ix-board file;
[program-setup](../../program-setup/SKILL.md) configures it. The program's scope
file names the coordinator and lists the projects, repositories and lanes.
Missing or conflicting configuration is a blocker; never infer the program from
a focused pane or widen it to the team backlog.

The scope file's `[[lanes]]` list is the program's only roster. The check, `fleet
status` and `fleet tick` evaluate exactly those lanes. Add a lane when it
starts and remove it when it is retired. A paused lane stays listed. There is
no adoption step: an edit to `[[lanes]]` applies at the next check. Program
setup [step 2](../../program-setup/SKILL.md#2-keep-lanes-as-the-roster) gives
the procedure.

Preserve JSON, exit status and stderr. Exit 0 covers `CLEAR`, `WAITING` and
`NO_READY_WORK`; exit 1 covers `ACTION_REQUIRED` and `UNKNOWN`. Read the JSON
result and evidence even when the process exits zero. Malformed output, a
timeout or a source failure is unavailable evidence.

- `CLEAR`: continue the named procedure; there is no overdue coordinator action.
- `ACTION_REQUIRED`: handle each overdue condition through the existing minder,
  orchestrator or code-lead assignment route. Keep its identity and evidence.
- `WAITING`: retain the named build, worker, dependency or decision evidence.
  Running or queued owned work does not justify an idle push.
- `NO_READY_WORK`: preserve the complete scoped readiness evidence. Allow the
  turn to end, keep scheduled checks active, and route a planning request once.
  Honor persisted suppression for the unchanged condition on later wakes.
- `UNKNOWN`: name the missing source or configuration and its owner. Investigate
  the evidence gap; never claim a healthy fleet, idle lane or exhausted plan.

Guard outcomes and scope or ownership conflicts take precedence over unconditional
staffing or queue-fill instructions: `WAITING`, `UNKNOWN` and `NO_READY_WORK` do
not justify an idle push or repeated task creation. Notification cooldown never
consumes the initial delivery of a distinct committed fleet action or rung.

The check updates its own observation history and cached result. It does not
consume fleet actions or complete assignments. Only the minder runs the existing
committing `fleet tick` procedure and delivers each distinct action or ladder
rung once. A Stop reminder must never invoke `fleet tick` merely to inspect it.

Read host load, pressure and build-health evidence through the shared metrics
sources. Missing series remain unavailable; do not substitute ad hoc SSH load
or process counts for the configured evidence contract.

## Follow through

Read each condition's suppression and escalation state before repeating a
reminder. Persistent cooldown and prompt budgets belong to the shared tool.
Keep observing and recording suppressed conditions. A changed timestamp,
reworded reason, acknowledgement or session restart does not justify a repeat.
Report a new source fault or no-work decision request once, retain its owner and
disposition, and honor shared suppression before re-notifying. This governs the
procedures' repeated instructions to report the same unresolved condition.
For an open probe defect, retain the ledger's existing routing record:

```bash
ix-board fleet ledger route-defect <defect-id> <ticket> --json
```

Use the existing ticket and defect ID; do not create another ticket each wake.

After an assignment, do not wait for an acknowledgement, confirm uptake or
re-send. The next wake's check and `fleet tick` show a lane that has not taken
up its work as idle with work assigned; handle it from that finding. Delivery
and a coordinator's claim of completion do not show that the worker took up
the ticket. Missing evidence never resolves a condition.

`NO_READY_WORK` requires a complete query of the configured scope, with blockers
and current ownership considered. A bounded plan chunk, empty partial response
or recent “asked Peter” note cannot establish exhaustion. Retain the same-pass
inventory required by the minder procedure. Continue checks without repeating
the request; resume assignment when fresh scoped evidence supplies work.

## Claude Stop integration

The shared adapter reads Claude hook input:

```bash
ix-board coordinator hook --program <program> --refresh --timeout 30s
```

Use ix-board's documented hook configuration and preserve existing relay hooks.
Begin in observation mode (`enforce = false`). Enable enforcement explicitly in
the configured program after verifying the observations. Set Claude's hook
timeout above the check deadline, such as 35 seconds for a 30-second check.
The adapter checks the native session and pane hint before running one bounded
refresh, then verifies the fresh binding and atomically claims a reminder.
Observation mode, subagent events, mismatched callers and Stop continuations
skip remote refreshes. Without `--refresh`, the adapter uses only a cached check
at most two minutes old. A follow-on Stop with
`stop_hook_active` ends normally. Failed state access, stale evidence and a
depleted reminder budget allow the turn to end and remain observable faults or
suppressed conditions. Do not replace these safeguards with markdown exemptions.

Use the program's configured check cadence, including a standing thirty-minute
schedule. Idle continuity requires verified native closed-turn evidence plus
trustworthy current worker/build coverage and the latest known owned activity
or completion. A parent turn's old closure alone cannot establish idle age.
Recent owned completion, missing history, a changed turn, a clock reversal or
active owned work prevents inheriting the prior idle measurement. The fifteen-minute condition
cooldown and coordinator prompt budget remain independent of that cadence.
Use the guard's recorded condition age; `state_age_secs` is relay-event age.
Three unresolved reminders produce a persistent escalation and suppress further
automatic reminders for that condition. Read its recorded
state; never reset it by renaming the condition or restarting the session.
Use `ix-board coordinator retry --program <program> --condition <ID>` only for an
explicit operator retry, after inspecting the unresolved evidence.

The Stop hook cannot wake a session that already ended its turn. Reuse one
supported coordinator wake at the configured program cadence. Inspect the
scheduler listing and actual prompt behavior before creating it; reuse an
existing minder or coordinator wake that checks the same program, regardless of
its skill name. Preserve a standing thirty-minute schedule and add no faster or
duplicate guard job. A scheduled prompt never creates another loop. Retain the
separate check-in and audit schedules. Missing wakeups or stale checker evidence
are monitoring faults for the shared monitor, not reasons to create a private
background loop. Do not claim the guard is active without both a verified hook
and scheduled check evidence.

The Stop hook and the minder's 30-minute check-in, which runs `fleet tick`, are
the only attention path. Scheduled cadence jobs never message agents; a failed
job appears in tick as a `fix_source` action.
