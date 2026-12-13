# Coordinator check

The single home for the coordinator check, the Stop hook and the coordinator
wake schedule. Minder, orchestrator and program manager link here.

## Run it

Run the check at the start of every coordinator wake, including minder ticks,
check-ins, audits and orchestrator cycles:

```bash
ix-board coordinator check --program <program> --json --timeout 30s
```

Run it once per wake and reuse the result when a linked procedure also calls
for it. The program, its coordinator, scope, repositories and `lanes`
roster come from the program record ([program-setup](../../program-setup/SKILL.md#where-each-setting-lives)).
Missing or conflicting configuration is a blocker; never guess the program or
widen it to the team backlog.

Keep JSON, exit status and stderr. Exit 0 covers `CLEAR`, `WAITING` and
`NO_READY_WORK`; exit 1 covers `ACTION_REQUIRED` and `UNKNOWN`. Read the JSON
result even when the process exits zero. Malformed output, a timeout or a
source failure is unavailable evidence.

| Result | Action |
|---|---|
| `CLEAR` | Continue the named procedure. |
| `ACTION_REQUIRED` | Handle each condition through the minder, orchestrator or code-lead route; keep its id and evidence. |
| `WAITING` | Keep the named build, worker, dependency or decision evidence. Owned running or queued work does not justify a push. |
| `NO_READY_WORK` | Check review, merge and cleanup duties before yielding. Keep scheduled checks and route one planning request with the complete scoped inventory. |
| `UNKNOWN` | Name the missing source or configuration and its owner; never claim a healthy fleet, idle lane or exhausted plan. |

`WAITING`, `UNKNOWN` and `NO_READY_WORK` outrank staffing or queue-fill
instructions. `NO_READY_WORK` needs a complete query of the program scope with
blockers and ownership; a bounded `scope plan` chunk or an empty partial
response does not establish it.

The check records its own observations and caches its result. It does not
consume fleet actions. Lane state for everyone else is
`ix-board fleet status --program <program> --json`, which any role may run.

## Follow through

Read each condition's suppression and escalation state before repeating a
reminder; cooldowns and prompt budgets belong to the tool. A changed timestamp,
reworded reason or session restart does not justify a repeat. Report a new
source fault or no-work request once and keep its owner. For an open probe
defect, keep the ledger's routing record with the existing ticket:

```bash
ix-board fleet ledger route-defect <defect-id> <ticket> --json
```

Assignments follow [fleet-orchestrator step 6](../../fleet-orchestrator/SKILL.md#6-after-fleet-assign):
no ack, confirmation or re-send.

Three unresolved reminders produce a persistent escalation that suppresses
further reminders for that condition. Never reset it by renaming the condition
or restarting the session. `ix-board coordinator retry --program <program>
--condition <ID>` is for an explicit operator retry only, after reading the
evidence.

## Stop hook

```bash
ix-board coordinator hook --program <program> --refresh --timeout 30s
```

[Program-setup step 7](../../program-setup/SKILL.md#7-add-the-stop-hook)
installs it with a 35-second Claude hook timeout. Start with enforcement off
(`ix-board program set P --enforce false`) and enforce only after step 9's
observations. The hook checks the native
session before one bounded refresh; without `--refresh` it uses a cached check
at most two minutes old. Failed state access, stale evidence or a spent reminder
budget let the turn end and stay observable.

## Scheduling

A verified recovery watcher owns routine lead checks. Create no model loop for
work it covers. These scheduling rules apply to the separate coordinator guard
and owner-configured fallback duties:

- The Stop hook runs `ix-board coordinator check` (through `coordinator hook`)
  when a turn ends. It never runs `fleet tick`.
- One 30-minute wakeup per program starts the next check. The minder's
  30-minute check-in is that wakeup when a minder runs the program; otherwise
  it is the single `/coordinator-guard` job of
  [program-setup step 8](../../program-setup/SKILL.md#8-keep-one-30-minute-wakeup).
- `ix-board fleet tick --program <program>` is run only by the minder, in its
  tick and check-in passes. It commits actions and ladder rungs to the ledger,
  so any other caller would consume rungs the minder must deliver.
- Reuse an existing wake that checks the same program, whatever its name. Add
  no faster or duplicate guard job; a scheduled prompt never creates another
  loop. The minder's own tick, check-in and audit loops stay.
- Scheduled cadence jobs never message agents; a failed job appears in the tick
  as a `fix_source` action.

Do not claim the guard is active without a verified hook and a listed schedule.
