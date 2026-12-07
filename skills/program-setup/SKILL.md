---
name: program-setup
description: Set up or repair one program's coordination configuration. Covers the scope file, the `[[lanes]]` roster, lane current ticket, assignment role, program registration, Stop hook, one 30-minute wakeup, enforcement and retro config. Each step has a command and a verification command, and every step is safe to rerun. Use before a minder, orchestrator or program manager runs a program, when the coordinator Stop hook reports findings nobody can act on, or when asked where a program setting lives.
version: 0.1.0
---

# Program setup

Run `/program-setup <program>` on the coordinator's host, in the coordinator's
own pane. The program key is the name used in `[programs.<program>]`.
Examples below use `P` for the program, `TEAM` for its Linear team and
`<scope>` for the absolute path of its scope file.

Each step is idempotent. Run its verification first. When the verification
passes, keep the current value and go to the next step. When it fails, run the
step and verify again. Append each verification output to the setup log,
`setup-log.md` (step 10). A step that cannot pass is a blocker: name the missing value and its
owner, and continue with the other steps.

## Where each setting lives

Skills that say "configured" read their value from this table. Three
locations recur in it:

- the ix-board file, `~/.config/ix-board/config.toml`;
- the relay file, `~/.ix/relay/config.toml`;
- the program record directory, `~/.local/state/dev-team/<program>/`.

Each row names a setting, where it lives and how to check it.

| Setting | Where it lives | Read or check with |
|---|---|---|
| The program's Linear team and ticket-id prefix | Scope file, `linear_team` | Step 1 |
| Program lanes: the roster | Scope file, `[[lanes]]` | Step 2 |
| Program that fleet status and tick read | ix-board file, `[fleet] program` | Step 5 |
| Build slots, lane limit, memory reserve per host | ix-board file, per-host capacity table (below) | `ix-board fleet saturation` |
| Lane capacity per host | ix-board file, `[fleet_tick.lane_capacity]` | Read the file |
| Busy-ratio target per host, and default | ix-board file, `[fleet_tick]` | Read the file |
| Ready-buffer projects and repositories | Scope file, `[[projects]]` and `[[repos]]` | `ix-board fleet saturation` |
| Coordinator (minder and lead of every lane), orchestrator and planner addresses | Scope file, `coordinator`, `orchestrator` and `planner` | Step 1 |
| Standing-order file for dialog answers | ix-board file, `[fleet_tick]` (below) | Read the file |
| Scope file path and enforcement | ix-board file, `[programs.P]` | Step 5 |
| Coordinator state database | ix-board file, `[coordinator] state_path` | Step 5 |
| Program projects, repositories, lanes, exclusions | Scope file named by `[programs.P] scope` | Step 1 |
| Assignment-list write role | Relay file, `[assign] orchestrator` | Step 4 |
| A lane's current ticket | `agent-msg focus`, run by the lane | Step 3 |
| Recurring program jobs | `cadence.json` beside the ix-board file | `ix-board cadence due --program P --team TEAM` |
| Retro configuration | `config.json` in `$TEAM_RETRO_HOME/<team>/` | Step 9 |
| Build admission and memory budget | ix-build host policy on each host | `ix-build policy show` |
| Disk floor | ix-build host policy, `disk_reserve_bytes` | `ix-build policy show` |
| Team, plan file, tooling lead, feedback project, owner | Setup record `setup.toml` | Step 10 |
| Setup log and minder records | The program record directory | List the directory |

`[fleet]` names the program with `program`. `[fleet_tick]` holds
`standing_orders_path`, `default_busy_target`, `stale_pr_after_secs`,
`drain_build_window_secs`, `drain_cap_secs` and the per-host tables
`busy_targets` and `lane_capacity`. `[fleet.capacity_limits.<host>]` holds
`build_slots`, `lane_capacity` and `memory_reserve_bytes`. Roles, projects,
repositories, the Linear team and lanes live only in the scope file.

`agent-msg focus <TICKET>` sets a lane's current ticket. `agent-msg focuses`
manages named focus definitions.

## 1. Write the scope file

The scope file lists what the coordinator owns and who holds each role. It
uses the ix-board program scope format. Every tool that takes the program reads
its projects, repositories, lanes, Linear team and roles from this file.

```toml
program = "P"
linear_team = "TEAM"
coordinator = "host:workspace:coordinator-tab"
orchestrator = "host:workspace:orchestrator-tab"
planner = "host:workspace:planner-tab"
out_of_scope = ["Work this program deliberately excludes"]

[[initiatives]]
name = "Initiative name"

[[projects]]
name = "Project name"
primary_initiative = "Initiative name"

[[repos]]
name = "owner/repository"
purpose = "What this program changes there"

[[lanes]]
address = "host:workspace:tab"
owns = "What this lane delivers"
```

`linear_team` is the program's ticket-id prefix. The coordinator,
orchestrator and planner are roles, not worker lanes; leave them out of
`[[lanes]]`.

Verify:

```bash
ix-board scope check --scope <scope> --json
```

The command exits 0 when every initiative and project exists in Linear and every
repository exists on GitHub. Place each project it reports as unplaced, or list
it in `out_of_scope`.

## 2. Keep `[[lanes]]` as the roster

`[[lanes]]` is the program's only roster. The coordinator check, `fleet
status` and `fleet tick` evaluate exactly these lanes. It holds worker lanes
only. There is no adoption step: an edit applies at the next check.

- Add a lane when it starts.
- Remove a lane when it is retired.
- A paused lane stays listed. A lane on a host that is down also stays: tick
  shows it as `UNREACHABLE` or `DEAD`, and the minder routes it.

Verify, once step 5 has registered the program:

```bash
ix-board scope lanes --program P
```

The command exits 0 when every `[[lanes]]` address is registered and no other
session is registered in the program's Herdr workspace. A listed lane with no
registration has not started, is paused or is on a down host; start it, or
remove it only if it is retired. An unlisted session is a lane that has
started: add it.

## 3. Set each lane's current ticket

Each lane sets its own current ticket:

```bash
agent-msg focus TEAM-123 --summary "Short plain action"
```

Program scope comes from the scope file; a lane sets no scope of its own.

Verify from the coordinator, for each lane:

```bash
agent-msg focus --show --lane <lane>
```

The output names the lane's current ticket.

## 4. Allow assignment writes on the coordinator host

`fleet assign` and `agent-msg assign` writes need the
orchestrator role. Add it to `~/.ix/relay/config.toml` on the coordinator host:

```toml
[assign]
orchestrator = true
```

Verify:

```bash
grep -A1 '^\[assign\]' ~/.ix/relay/config.toml
```

The output contains `orchestrator = true`.

## 5. Register the program

Add the program to `~/.config/ix-board/config.toml` with enforcement off:

```toml
[coordinator]
state_path = "/absolute/path/coordinator.sqlite3"

[programs.P]
scope = "/absolute/path/P.toml"
enforce = false

[fleet]
program = "P"
```

An entry under `[programs]` holds only `scope` and `enforce`. Use absolute
paths. One `[coordinator]` table serves every program on the host.

Verify:

```bash
agent-msg whoami
ix-board coordinator check --program P --json
```

`agent-msg whoami` prints the same address as `coordinator` in the scope file.
The check returns a `result` field. A configuration error names the key to fix.

## 6. Add the Stop hook

Merge this entry into the `Stop` list of the coordinator project's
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

## 7. Keep one 30-minute wakeup

The Stop hook runs only when a turn ends. A scheduled wakeup starts the next
check.

1. List scheduled jobs (`CronList` in Claude Code).
2. Keep an existing minder or coordinator job that runs this program's check on
   a 30-minute schedule, whatever its name. Do not edit it.
3. Create a job only when none exists. `/coordinator-guard` is the ix-board plugin's skill; a minder's 30-minute check-in job also counts.

   ```text
   7,37 * * * *  Run /coordinator-guard P. Scheduled wakeup: do not create another scheduler job.
   ```

Verify: list the jobs again. Exactly one job wakes the coordinator for this
program every 30 minutes. A minder's separate check-in and audit jobs stay.

## 8. Observe, then enforce

With `enforce = false`, the hook records reminders without blocking the turn.
Run the check at three or more wakeups:

```bash
ix-board coordinator check --program P --json
```

Before enforcing, confirm in those results that:

- the coordinator and lanes match the scope file;
- every finding names a lane and ticket the coordinator can act on;
- `UNKNOWN` results name a source that has been fixed.

Then set `enforce = true` in `[programs.P]`.

Verify: the next check succeeds, and the setting reads `enforce = true`.

## 9. Configure the retro

Write `$TEAM_RETRO_HOME/TEAM/config.json` (default root
`~/.local/state/team-retro`) for the same team. The fields are the
`ix-board retro` configuration; [team-retro](../team-retro/SKILL.md) lists
the fields that make metrics computable.

Verify without writing a snapshot:

```bash
ix-board retro snapshot --help
jq 'keys' "$TEAM_RETRO_HOME/TEAM/config.json"
```

The help lists `--config`, and `jq` parses the file and lists its fields.
Compare them with the fields team-retro names.

## 10. Record the remaining values

Write values no tool stores to the setup record,
`~/.local/state/dev-team/<program>/setup.toml`:

```toml
team = "TEAM"
owner = "Name of the person who owns the program"
plan = "/absolute/path/plan.md"
tooling_lead = "host:workspace:tab"
feedback_project = "Linear project for tool defects"
```

Append each step's verification result, with its UTC time, to the setup log,
`~/.local/state/dev-team/<program>/setup-log.md`.

Verify: read both files. Every field has a value or a named owner who will
supply it.

## Finish

Report one line per step: step, PASS or BLOCKED, and the evidence. A setup is
complete when steps 1 to 10 pass. Hand the program to
[team-minder](../team-minder/SKILL.md),
[fleet-orchestrator](../fleet-orchestrator/SKILL.md) or
[program-manager](../program-manager/SKILL.md).
