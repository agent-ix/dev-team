# Capacity

How many lanes a host sustains is measured, not guessed. `ix-board fleet capacity` runs the discovery rules and records the result; the coordinator adds or removes lanes and records each change. The step bound, measurement window, knee and cool-off are decided by the tool and the [orchestrator role spec](https://github.com/agent-ix/dev-team/blob/main/spec/roles/orchestrator.md#capacity-discovery); do not recompute them.

Capacity is per host, and a host serves several programs. Act on a host only through these commands and the host's own scheduled jobs; never change its build queue or admission policy.

## Read

```bash
ix-board fleet capacity status --json
```

It groups `hosts`, `runs`, `steps`, `levels`, `events` and `open_windows`. A host with no recorded level, an open run or an open window is the only reason to act. A field with too little coverage is `null` with a reason: it is unavailable, never zero.

## Act

| Signal | Do |
|---|---|
| Tick emits `add_lane` for a host below its recorded level while the plan has unheld items | Start a lane, add it to the roster, assign it, then record the held count with `ix-board fleet capacity step <host> --lanes <n> --lane-added-at-ms <ms> --rampup-end-ms <ms>`. |
| Host has no recorded level and the tick does not suppress discovery | Open a run with `ix-board fleet capacity start <host> --trigger <reason> --at-ms <ms>`. |
| An open hold has reached its window end | Measure it with `ix-board fleet capacity window <host> --end-ms <ms>`. |
| The measurement shows the knee, saturated build slots, the step bound or repeated inconclusive windows | Close the run with `ix-board fleet capacity end <host> --reason <reason> --at-ms <ms>`. |
| Memory below reserve or a thermal build abort, shown by ix-build evidence at that time | Mark one lane draining with `ix-board fleet capacity drain <host> <lane> --reason <reason> --at-ms <ms>` and assign it nothing new. |
| A drained lane has finished its ticket | Retire it and record `ix-board fleet capacity remove <host> <lane> --at-ms <ms>`. |

Timestamps are relay-clock milliseconds. A tick that suppresses `add_lane` (`discovery_active`, `no_recorded_level`, `at_recorded_level`, `cool_off`) means no lane is added. Never remove a lane during a build, and lower a lane count for a memory or thermal reason only with scheduler evidence from that moment. A drain still open after the drain cap reaches the lane's code lead through the tick's `escalate_drain` action.
