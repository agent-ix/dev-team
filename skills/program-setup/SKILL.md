---
name: program-setup
description: Set up or repair one program's coordination configuration. The single home for the program, its roles, its `lanes` roster, the program scope and lane scopes, registration, Stop hook, fixed approvals, recovery coverage, enforcement and retro config. Each step has a command and a verification command, and every step is safe to rerun. Use before a coordinator runs a program, when the coordinator Stop hook reports findings nobody can act on, when a program or lane scope must be set, or when asked where a program setting lives.
version: 0.8.0
---

# Program setup

Run `/program-setup <program>` on the coordinator's host, in the coordinator's
own pane. Examples use `P` for the program, `TEAM` for its Linear team and
`host:workspace:tab` for relay addresses.

Each step is idempotent. Run its verification first. When it passes, keep the
current value and go to the next step. When it fails, run the step and verify
again. Append each verification output to the setup log (step 11). A step that
cannot pass is a blocker: name the missing value and its owner, and continue
with the other steps.

## Scope

A **scope** is an ordered list of references (initiatives, projects and
tickets) plus an optional description. It has one owner:

- a **program scope** lives in the program record and is set with
  `ix-board scope set --program P`;
- a **lane scope** lives in the relay and has three setters (step 5):
  `ix-board fleet assign` (the coordinator; also sends the lane a message),
  `ix-board scope set --lane L` and `ix-board scope set` for one's own lane.
  Reserve direct writes for setup, authorized scope changes and repair of a
  known failed write. The coordinator owns assignment changes by default.

`ix-board scope show`, `scope status`, `scope plan`, `scope hygiene` and
`scope expand` read either one with `--program P` or `--lane host:workspace:tab`.
`fleet status` shows every lane scope; `agent-msg` never writes one. Every
other skill links here for these rules.

## Where each setting lives

Skills that say "configured" read their value from this table. Three homes
recur in it: the **program record**, one versioned document per program that
ix-relay stores and every host shares; the ix-board file
`~/.config/ix-board/config.toml`; and the dev-team state directory
`~/.local/state/dev-team/<program>/`. Only `ix-board program` and
`ix-board scope set|clear --program P` change the program record; nobody edits
it by hand, and the ix-board file registers no program (a `[programs.P]` table
there is refused).

| Setting | Where it lives | Set with | Read or check with |
|---|---|---|---|
| Program, Linear team, Herdr workspace, coordinator | Program record | Steps 1, 2 | `ix-board program show P` |
| Orchestrator (the coordinator's address) and planner addresses | Program record, `orchestrator` and `planner` | Step 2 (`ix-board program set`) | `ix-board program show P` |
| Program scope | Program record, `scope` | Step 3 | `ix-board scope show --program P` |
| Repositories | Program record, `repos` | Step 3 (`ix-board program repo`) | `ix-board program check P` |
| Assignment mode: `blocks`, `chunks` or `ready_queue` | Program record, `assignment` | Step 3 (`ix-board program set P --assignment`) | `ix-board program show P` |
| Lane roster | Program record, `lanes` | Step 4 | `ix-board program lane list P` |
| Lane scope | Relay lane scope | Step 5 | `ix-board scope show --lane <lane>` |
| Program a command reads | `--program P`, else the default resolution (step 1) | none | `ix-board program list --mine --json` |
| Enforcement | Program record, `enforce` | Step 9 (`ix-board program set P --enforce`) | `ix-board program show P --json` |
| Feedback project (`problem report`) | Program record, `feedback_project` | `ix-board program set P --feedback-project <name>` | `ix-board program show P` |
| Coordinator state database | ix-board file, `[coordinator] state_path` | Step 6 | Step 6 |
| Build slots, lane limit, memory reserve per host | ix-board file, `[fleet.capacity_limits.<host>]` | Edit the file | `ix-board fleet saturation --program P` |
| Busy-ratio targets, standing-order file, tick timers | ix-board file, `[fleet_tick]` | Edit the file | Read the file |
| Recurring program jobs | `cadence.json` beside the ix-board file | Edit the file | `ix-board cadence due --program P` |
| Retro configuration | `config.json` in `$TEAM_RETRO_HOME/<team>/` | Step 10 | Step 10 |
| Build admission, memory budget, disk floor | ix-build host policy on each host | ix-build | `ix-build policy show` |
| Plan file, common-rules comment, tooling lead, owner | Setup record `setup.toml` | Step 11 | Read the file |
| Remote shell to each other program host | Setup record `setup.toml`, `[hosts.<host>] shell` | Step 11 | Run `ix-board hygiene check --json` through it |
| Setup log and coordinator records | The dev-team state directory | Step 11 | List the directory |

`[fleet.capacity_limits.<host>]` holds `build_slots`, `lane_capacity` and
`memory_reserve_bytes`; `lane_capacity` there is the only per-host lane limit,
read by `fleet saturation` and `fleet tick`; `[fleet_tick] lane_capacity` is
refused. `[fleet_tick]` holds `standing_orders_path`, `default_busy_target`,
`busy_targets`, `stale_pr_after_secs`, `drain_build_window_secs` and
`drain_cap_secs`. Roles, repositories, the Linear team, the scope, the lanes,
the assignment mode and enforcement live only in the program record. A `fleet tick` run outside
`cadence run` (a timer, cron or ssh) passes `--scheduled-job <id>` naming a
`fleet_tick` job of the cadence manifest.

A command that takes `--program` and gets none resolves the program as step 1
says. When no program matches it exits 2 (with `--json`:
`{"error":"no_program"}`): pass `--program P`, or fix the roles or workspace
with `ix-board program set`. More than one match, an invalid program record
for the chosen program, or a relay or configuration that cannot be read,
exits 3. `ix-board program list` names every program record the relay holds
and lists the invalid ones under `unreadable`.

## 1. Create the program

First delete any `[programs.P]` or `[coordinator.programs.P]` table from
`~/.config/ix-board/config.toml`: ix-board refuses a configuration that
registers programs. Then list the programs the relay holds, and create the
program only if it is not listed:

```bash
ix-board program list
ix-board program create P --coordinator host:workspace:coordinator-tab --workspace <herdr-workspace> --linear-team TEAM
```

This creates the program record in the relay with `enforce` false. It never
replaces a program that exists under any letter case. A program record of
another version is refused; recreate the program with these steps (no
converter exists).

A second workstream for one coordinator is a second program with the same
coordinator and the same or a new workspace:

```bash
ix-board program create P2 --coordinator host:workspace:coordinator-tab --workspace <same-or-new-workspace> --linear-team TEAM
```

A command run without `--program` picks the program that lists the caller in
its `lanes` or a role, then the program whose `herdr_workspace` is the
caller's. More than one match exits 3 and says to pass `--program`. So a
session that belongs to two programs passes `--program` on every
program-scoped command (`fleet status`, `fleet tick`, `coordinator check`,
`coordinator hook`, `next`, `program show`). Each program keeps its own Stop
hook entry (step 7) and its own recovery coverage (step 8). List the programs a
session belongs to with:

```bash
ix-board program list --mine --json
```

Verify:

```bash
ix-board program show P --json
```

It prints the program, Linear team, Herdr workspace and coordinator.

## 2. Set the roles

One [coordinator](../coordinator/SKILL.md) session holds both the minder and
the orchestrator role. The program record's `coordinator` is the minder
address; bind the orchestrator role to the same address:

```bash
ix-board program set P --orchestrator host:workspace:coordinator-tab --planner host:workspace:planner-tab
```

`program set` also changes `--coordinator`, `--workspace`, `--linear-team`,
`--feedback-project`, `--assignment` and `--enforce` later, and rewrites only the keys it is given.

Roles are not worker lanes; never add them to `lanes`. Only the coordinator,
as orchestrator, runs `ix-board fleet assign` for the program's lanes.

Verify: `ix-board program show P` lists the planner address and the same
address for `coordinator` and `orchestrator`.

## 3. Set the program scope, repositories and assignment mode

```bash
ix-board scope set --program P "Initiative name" project:<uuid> TEAM-12 --description "What the program delivers"
```

Each argument is a name, a `kind:id` reference or a ticket identifier, in
order. `ix-board scope resolve <refs>...` shows what they resolve to without
writing. A later `scope set --program P` replaces the scope.

Add or remove each repository with `program repo`:

```bash
ix-board program repo add P owner/repository --purpose "What this program changes there"
ix-board program repo remove P owner/repository
```

Verify:

```bash
ix-board scope show --program P
ix-board program check P
```

`program check` exits 0 when every reference exists in Linear and every
repository on GitHub. It lists projects of the scoped initiatives that the
scope does not hold: add them or leave them out on purpose.

Set the assignment mode to the mode the plan declares: `blocks`, `chunks` or
`ready_queue` (the default, which the record does not store):

```bash
ix-board program set P --assignment blocks
```

Outside `ready_queue` the tick asks no planner for ready tickets and fixed
approvals do not replenish; only `blocks` accepts `fleet assign --block`. A
lane already working a Block when the mode changes is seeded as the
[coordinator](../coordinator/SKILL.md#assigning-work) describes.

Verify: `ix-board program show P` prints `assignment: blocks` (or the mode
you set).

## 4. Keep `lanes` as the roster

The program record's `lanes` is the program's only roster. The coordinator check, `fleet
status` and `fleet tick` evaluate exactly these lanes. It holds worker lanes
only. Edit it only with `program lane`; there is no adoption step, and an edit
applies at the next check.

- Add a lane when it starts: `ix-board program lane add P host:workspace:tab [--slots N]`.
- Remove a lane only when it is retired: `ix-board program lane remove P host:workspace:tab`.
- A paused lane stays listed. A lane on a host that is down also stays:
  `fleet status` shows it as `UNREACHABLE` or `DEAD`, and the coordinator routes it.

Verify:

```bash
ix-board program lane list P
```

It lists lanes with no registration and sessions registered in the program's
Herdr workspace that are not on the roster. A listed lane with no registration
has not started, is paused or is on a down host: start it, or remove it only
if it is retired. An unlisted session is a lane that has started: add it.

## 5. Lane scopes

A lane scope is a block of references: initiatives, projects or tickets, in
order. Three commands set it; each replaces the lane's scope.

| Who | Command | Sends a message |
|---|---|---|
| The coordinator, assigning delivery tickets | `ix-board fleet assign host:workspace:tab TEAM-123 TEAM-124 --description "Parser block"` | Yes, the lane gets the order and the ticket text |
| Anyone with the program's authority (a code lead, the coordinator), for another lane | `ix-board scope set --lane host:workspace:tab project:<uuid> --description "Parser block"` | No |
| A delegated lane repairing its own scope | `ix-board scope set TEAM-123 TEAM-124 --description "Parser block"` | No |

With no `--program` or `--lane`, `scope set`, `show` and `clear` act on the
caller's own lane. Record each lane's role, domain and permitted duties in the
plan. Reference order is plan order. The optional description names the outcome.
Never reorder or shorten the scope to report activity. A broad scope defines
eligibility. For lead recovery, assign explicit ticket IDs. Keep the
description to the outcome. A handoff references the current lane scope.
Do not duplicate its order in Linear or maintain a NEXT list in chat.

For combined roles, act once per condition under the responsible role. A
planner who also orchestrates work applies the membership check before
allocating and avoids messaging itself. A specialist with no eligible requests
remains available. Check the [coordination model](../../spec/fleet-coordination-model.md)
for the distinction between current procedures and proposed automation.

What follows an assignment (no ack, confirmation or re-send) is
[coordinator: after an assignment](../coordinator/SKILL.md#after-an-assignment).

Verify, for each lane:

```bash
ix-board scope show --lane host:workspace:tab
```

Compare the references with the assignment. Read `scope` and `observed` in
`fleet status` separately. Missing observation gives no evidence of activity.
Check `out_of_scope` and `scope_overlap` notices against the plan.

## 6. Register the coordinator state

The program lives in the relay (step 1). Add the coordinator state once per
host to `~/.config/ix-board/config.toml`:

```toml
[coordinator]
state_path = "/absolute/path/coordinator.sqlite3"
```

`[coordinator]` holds only `state_path`. The relay
refuses an `[assign]` table in `~/.ix/relay/config.toml`; remove it.

Verify:

```bash
agent-msg whoami
ix-board coordinator check --program P --json
```

`agent-msg whoami` prints the same address as `coordinator` in `ix-board program show P`.
The check returns a `result` field. A configuration error names the key to fix.

### Configure a request-only lane

Upgrade all readers of a program before writing a binding. Older readers reject
the additional roster field. Verify `ix-board program lane bind --help` and
`ix-board lead recover --help`. A binding limits recovery to one repository and
role. Use a registered repository, a ticket already assigned to the lane and the
exact `scope_set_at_ms` returned by `ix-board lead check --program P --lane host:workspace:tab`.

```bash
ix-board program lane bind P host:workspace:tab --role reviewer --domain owner/repo --ticket P-40 --request review-21 --scope-set-at-ms 1797122012965 --pr 21
ix-board program show P --json
```

Use a stable request ID for one output. Use `integrator` for a batch,
`specialist` for a requested service or `code-lead` for an assigned slice.
To withdraw, repeat the binding with only role and domain. Use
`ix-board program lane unbind P host:workspace:tab` only when restoring
ordinary delivery authority.

### Train intake

A train lane needs an `integrator` binding. A name like `train` grants no
authority. Assign the train ticket to the integrator and keep member tickets
with their delivery leads. Use the current assignment timestamp. If the lane
scope changes, revalidate the request against the new scope before renewing it.

Use ix-board 0.22.0 or later on every recovery host before configuring
this binding. An older release can interpret a queue as a one-shot request.
For automatic train intake, use the literal request ID `train-queue` on the
train ticket without `--pr`. Other request IDs stay one-shot. An
explicit PR restricts the request to that PR. Never substitute the draft
batch PR for the queue. Example for a registered repository and started
train ticket, using sample values to replace with the verified assignment.

```bash
ix-board program lane bind P host:workspace:train --role integrator --domain owner/repo --ticket P-80 --request train-queue --scope-set-at-ms 1797122012965
ix-board program show P --json
```

When the program uses a train, link the member PR to its own in-scope
ticket. Once review and targeted checks pass and the PR is out of draft,
the delivery lead posts one READY line per head on the train ticket, then
continues eligible work. Use the full 40-character Git SHA. The integrator
records dispositions on the same ticket. Examples of separate comments,
each beginning on line one, with placeholders to replace.

```text
READY #42 <head-sha> risk=normal tests=<focused filters>
RETURNED #42 <head-sha> <reason>
WITHDRAWN #42 <head-sha> <reason>
DROPPED #42 <head-sha> <reason>
LANDED train 1: #42 <merge-sha>
```

Use `risk=high` when the program requires it. Verify the current head, queue,
review, tests and applicable merge rules before staging. An old READY line
cannot clear a withdrawal, drop, return or landing. Recheck a changed head
and post its own READY line when qualified. Never infer merge authority from
a reminder. Confirm the installed board supports Linear verdict and train
recovery and the program has verified wakes enabled before relying on them.
Otherwise keep the configured handoff or reconciliation path.

### Fixed approvals

Upgrade every reader before writing a grant. Older readers reject the new
program fields. Check `ix-board program approve-queue --help` and
`ix-board lead recover --help`. The verified planner chooses the exact IDs
and eligible general delivery lanes. A project start is a separate one-time
decision. Replace sample values with the authorized plan.

```bash
ix-board program approve-queue P parser --lane host:workspace:tab P-41 P-42
ix-board program approve-start P PROJECT_UUID --after P-40
ix-board program show P --json
ix-board lead recover --program P
```

Each ticket can be assigned once under the grant. Repeat `--lane` for each
eligible lane. The default target is two actionable tickets per lane. Use
`--target-inventory 1` for serial work. New tickets need another approval.
Repeat `--after` for prerequisites. Omitting it authorizes immediate
activation when enabled. Check `automation.queues` and `automation.starts`
in the preview for unavailable items and suppressed actions.

Run one watcher per distinct verified role session. Start in observation
mode. Enable each effect only within the authorized rollout. The
coordinator, as orchestrator, runs replenishment on the host with its drain ledger. The
planner runs activation. A combined role may combine the flags.

```bash
ix-board lead recover --program P --watch
ix-board lead recover --program P --watch --replenish
ix-board lead recover --program P --watch --activate-projects
```

These are alternative invocations. Only `--enforce` on recovery enables
verified wakes. Assignment alone publishes a scope change. Stop the
corresponding watcher or restart it without its effect flag to disable it.

```bash
ix-board program revoke-queue P parser
ix-board program revoke-start P PROJECT_UUID
```

Revocation preserves assignments and cannot undo an in-flight start.
Inspect a claimed grant in Linear before reauthorization. For rollback,
disable effects and revoke grants before downgrading readers.

## 7. Add the Stop hook

On a delivery lane, keep the lead hook separate from the coordinator hook.
Start in observation mode with
`ix-board lead stop --program P --lane host:workspace:tab` as a main Stop
handler. Allow more than four seconds. Preserve other hooks and running sessions.
Check `agent-msg work recover --help` on both hosts. Upgrade receiving inbox readers and hooks first, then the watcher that advertises `recovery-v1`. Keep wakes disabled until all three are ready. Verify scoped observations
and a recovery path before enabling any enforcement. The program's coordinator
enforcement flag does not enable the lead guard.

On the coordinator, merge this entry into the `Stop` list of the coordinator project's
`.claude/settings.local.json`. Keep the hooks already there.

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "ix-board coordinator hook --program P --refresh --timeout 30s",
            "timeout": 35
          }
        ]
      }
    ]
  }
}
```

Verify:

```bash
jq '.hooks.Stop' .claude/settings.local.json
```

The output contains the command once, with timeout 35.

## 8. Keep one 30-minute wakeup

This fallback applies only to separately authorized coordinator checks.
Do not add a model wakeup for routine lead recovery under a verified watcher.
Follow the [scheduling rule](../coordinator/references/coordinator-check.md#scheduling):
the Stop hook runs `coordinator check`, and one 30-minute wakeup per program
starts the next check. List scheduled jobs (`CronList` in Claude Code). Keep an
existing job that runs this program's check every 30 minutes, whatever its
name; create one only when none exists:

```text
7,37 * * * *  Run /coordinator P. Scheduled wakeup: do not create another scheduler job.
```

Without a coordinator session, the job runs `/coordinator-guard P`, the
ix-board plugin's skill, instead.

Verify: list the jobs again. Exactly one job wakes the coordinator for this
program every 30 minutes.

## 9. Observe, then enforce

With `enforce` false, the hook records reminders without blocking the turn.
Run `ix-board coordinator check --program P --json` at three or more wakeups.
Before enforcing, confirm in those results that:

- the coordinator and lanes match `ix-board program show P`;
- every finding names a lane and ticket the coordinator can act on;
- `UNKNOWN` results name a source that has been fixed.

Then turn enforcement on:

```bash
ix-board program set P --enforce true
```

Verify: the next check succeeds, and `ix-board program show P --json` reads
`"enforce": true`.

## 10. Configure the retro

Write `$TEAM_RETRO_HOME/TEAM/config.json` (default root
`~/.local/state/team-retro`) for the same team, with `"program": "P"`. The
fields are the `ix-board retro` configuration;
[team-retro](../team-retro/SKILL.md) lists the fields that make metrics
computable.

Verify without writing a snapshot:

```bash
ix-board retro snapshot --help
jq 'keys' "$TEAM_RETRO_HOME/TEAM/config.json"
```

The help lists `--config`, and `jq` parses the file and lists its fields.
Compare them with the fields team-retro names.

## 11. Record the remaining values

Write values no tool stores to the setup record,
`~/.local/state/dev-team/<program>/setup.toml`:

```toml
owner = "Name of the person who owns the program"
plan = "/absolute/path/plan.md"
common_rules = "Link to the tracker comment that holds the program's common rules"
tooling_lead = "host:workspace:tab"

# One table per program host other than the coordinator's, after the keys above.
[hosts.HOST]
shell = "Command prefix that runs a command on that host"
```

Append each step's verification result, with its UTC time, to the setup log,
`~/.local/state/dev-team/<program>/setup-log.md`.

Verify: read both files. Every field has a value or a named owner who will
supply it.

## Finish

Report one line per step: step, PASS or BLOCKED, and the evidence. A setup is
complete when steps 1 to 11 pass. Hand the program to
its [coordinator](../coordinator/SKILL.md).
