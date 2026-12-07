---
name: program-setup
description: Set up or repair one program's coordination configuration. Covers the scope file, live lanes, lane scope and current ticket, assignment role, coordinator program, roster adoption, Stop hook, one 30-minute wakeup, enforcement and retro config. Each step has a command and a verification command, and every step is safe to rerun. Use before a minder, orchestrator or program manager runs a program, when the coordinator Stop hook reports findings nobody can act on, or when asked where a program setting lives.
version: 0.1.0
---

# Program setup

Run `/program-setup <program>` on the coordinator's host, in the coordinator's
own pane. The program key is the name used in `[coordinator.programs.<program>]`.
Examples below use `P` for the program, `TEAM` for its Linear team key and
`<scope>` for the absolute path of its scope file.

Each step is idempotent. Run its verification first. When the verification
passes, keep the current value and go to the next step. When it fails, run the
step and verify again. Record each verification output in the setup record
(step 11). A step that cannot pass is a blocker: name the missing value and its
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
| Linear team keys | ix-board file, `[fleet] team_keys` | `ix-board fleet status --json` |
| Fleet lanes and hosts | ix-board file, `[fleet] lanes` and `hosts` | `ix-board fleet status --json` |
| Per-host build slots and lane capacity | ix-board file, `[fleet.capacity_limits]` per host | `ix-board fleet saturation` |
| Ready-buffer projects and repositories | ix-board file, `[fleet]` | `ix-board fleet saturation` |
| Orchestrator, minder and lead addresses | ix-board file, `[fleet_tick]` | Read the file |
| Planner per project | ix-board file, `[fleet_tick.planners]` | `ix-board fleet saturation` |
| Coordinator address, scope file, enforcement | ix-board file, `[coordinator.programs.P]` | Step 5 |
| Coordinator state database | ix-board file, `[coordinator] state_path` | Step 5 |
| Program projects, repositories, lanes, exclusions | Scope file named by the program's `scope` key | Step 1 |
| Assignment-list write role | Relay file, `[assign] orchestrator` | Step 4 |
| A lane's tracker scope | `agent-msg work scope`, in the lane's pane | Step 3 |
| A lane's current ticket | `agent-msg work focus`, in the lane's pane | Step 3 |
| Recurring program jobs | `cadence.json` beside the ix-board file | `ix-board cadence due` |
| Retro configuration | `config.json` in `$TEAM_RETRO_HOME/<team>/` | Step 10 |
| Build admission and memory budget | ix-build host policy on each host | `ix-build policy show` |
| Plan file, disk floor, tooling lead, feedback project, owner | `setup.toml` in the program record directory | Step 11 |
| Minder records | The program record directory | List the directory |

`[fleet]` holds `saturation_projects` and `github_repositories`. `[fleet_tick]`
holds `orchestrator`, `minder` and `leads`.

Only `agent-msg work focus` sets a lane's current ticket.
`agent-msg focus` sets free text and `agent-msg focuses` manages named focus
definitions; neither sets the current ticket.

## 1. Write the scope file

The scope file lists what the coordinator owns. It uses the ix-board program
scope format. It has no team key; the Linear team goes in `[fleet] team_keys`.

```toml
program = "P"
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

Add the team key to `~/.config/ix-board/config.toml`:

```toml
[fleet]
team_keys = ["TEAM"]
```

Verify:

```bash
ix-board scope check --scope <scope> --json
```

The command exits 0 when every initiative and project exists in Linear and every
repository exists on GitHub. Place each project it reports as unplaced, or list
it in `out_of_scope`.

## 2. List only live lanes

`[[lanes]]` holds worker lanes only. Leave the coordinator out. Every address
must be a live, registered lane.

Verify:

```bash
agent-msg who
ix-board fleet status --json
```

Each `[[lanes]]` address appears in `agent-msg who` and as a `fleet status` row
that is not `DEAD` or `UNREACHABLE`.

A lane that cannot reply blocks roster adoption. Remove it from `[[lanes]]` and
leave a comment with the reason and the date it is expected back:

```toml
# host:workspace:tab removed 2026-12-06: host down; expected back 2026-12-08.
```

When the lane returns, add it back and repeat steps 3 and 6.

## 3. Set each lane's scope and current ticket

Each lane runs these in its own pane:

```bash
agent-msg work scope --project "Project name"
agent-msg work focus "Short plain action" --ticket TEAM-123
```

Use `--project` for each project the lane owns in the scope file. A lane with no
ticket yet sets its focus without `--ticket`.

Verify from the coordinator, for each lane:

```bash
agent-msg work --lead <lane> show
```

The report shows the lane's projects and its current ticket.

## 4. Allow assignment writes on the coordinator host

Roster adoption, `fleet assign` and `agent-msg assign` writes need the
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

## 5. Register the coordinator program

Add the program to `~/.config/ix-board/config.toml` with enforcement off:

```toml
[coordinator]
state_path = "/absolute/path/coordinator.sqlite3"

[coordinator.programs.P]
coordinator = "host:workspace:tab"
scope = "/absolute/path/P.toml"
enforce = false
```

`coordinator` is the coordinator's own address. Use absolute paths. One
`[coordinator]` table serves every program on the host.

Verify:

```bash
agent-msg whoami
ix-board coordinator check --program P --json
```

`agent-msg whoami` prints the same address as `coordinator`. The check returns a
`result` field. A configuration error names the key to fix.

## 6. Adopt the current roster

Run this in the coordinator's own pane. Adoption checks the caller with
`agent-msg whoami`; another pane is refused.

1. Ask every scope lane for status in one request. The lane list must equal
   `[[lanes]]` exactly.

   ```bash
   agent-msg status-request "host-a:ws:code,host-b:ws:code"
   ```

2. Wait for every lane to reply. A reply is usable for 45 minutes. A lane that
   does not reply goes back to step 2.
3. Draft the roster from the replies:

   ```bash
   ix-board coordinator adopt --program P --draft --status-request REQUEST_ID --json > roster.json
   ```

4. Review `roster.json` against each lane's pane, branches, PRs and tickets.
   Write every held and queued ticket, its evidence and each exact release. Set
   `complete_held_and_queued` and `staffing_paused` to `true` only after that
   review. A lane you cannot verify stays out of adoption; fix it first.
5. Adopt the roster:

   ```bash
   ix-board coordinator adopt --program P --roster roster.json --timeout 30s --json
   ```

Verify:

```bash
ix-board coordinator check --program P --json
```

`inventory.ownership_baseline_epoch_ms` is set. No finding names missing
ownership history.

## 7. Add the Stop hook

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

## 8. Keep one 30-minute wakeup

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

## 9. Observe, then enforce

With `enforce = false`, the hook records reminders without blocking the turn.
Run the check at three or more wakeups:

```bash
ix-board coordinator check --program P --json
```

Before enforcing, confirm in those results that:

- the coordinator and lanes match the scope file;
- every finding names a lane and ticket the coordinator can act on;
- `UNKNOWN` results name a source that has been fixed.

Then set `enforce = true` in `[coordinator.programs.P]`.

Verify: the next check succeeds, and the setting reads `enforce = true`.

## 10. Configure the retro

Write `$TEAM_RETRO_HOME/TEAM/config.json` (default root
`~/.local/state/team-retro`) for the same team. The fields are the
`ix-board retro` configuration; [team-retro](../team-retro/SKILL.md) lists
the fields that make metrics computable.

Verify:

```bash
ix-board retro snapshot --config "$TEAM_RETRO_HOME/TEAM/config.json" --json
```

The snapshot lists metrics. A metric with reason `not configured` names a
missing field.

## 11. Record the remaining values

Write values no tool stores to `~/.local/state/dev-team/<program>/setup.toml`:

```toml
owner = "Name of the person who owns the program"
plan = "/absolute/path/plan.md"
tooling_lead = "host:workspace:tab"
feedback_project = "Linear project for tool defects"

[disk_floor_gb]
host-a = 100
```

Append each step's verification result, with its UTC time, to
`~/.local/state/dev-team/<program>/setup-log.md`.

Verify: read both files. Every field has a value or a named owner who will
supply it.

## Finish

Report one line per step: step, PASS or BLOCKED, and the evidence. A setup is
complete when steps 1 to 10 pass. Hand the program to
[team-minder](../team-minder/SKILL.md),
[fleet-orchestrator](../fleet-orchestrator/SKILL.md) or
[program-manager](../program-manager/SKILL.md).
