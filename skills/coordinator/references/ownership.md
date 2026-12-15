# Who owns X

This table answers the owner's "who owns X" questions. Name the role and its lane address `server:workspace:tab` as registered in the relay. Read the address at answer time from the program record (`ix-board program show <program>`): `coordinator` (which also holds the minder role and leads every lane in `lanes`), `orchestrator` (normally the same address as `coordinator`), `planner`, and `lanes` for worker lanes. Use the relay lane registry only for a host or a session the program record does not name. The [program settings table](../../program-setup/SKILL.md#where-each-setting-lives) names where each setting lives. An answer with a role and no address is incomplete.

| Thing | Owner |
|---|---|
| Fleet plan: ticket-to-lane assignment and queue order | coordinator (orchestrator role) |
| Lane queues and queue depth | coordinator (orchestrator role) |
| Work selection from the configured plan, in its plan mode | coordinator (orchestrator role) |
| The plan: scope, order, priority, Blocks, lane map and chunks | that team's planner |
| Lanes per host, and lane capacity discovery | coordinator (orchestrator role), through `ix-board fleet capacity` |
| Build slots per host | build scheduler (ix-build) |
| Stale build output on the program's hosts | coordinator (minder role), through each host's `hygiene` cadence job: its own host's read directly, every other host's through the remote shell in the setup record; a host it cannot reach or fix is reported once through `ix-board problem report` |
| Removing a ticket's worktree at close-out | the lane's code lead; the coordinator only when the ticket is closed, every PR merged, the tree clean and pushed, and no live process uses it |
| Build queues and admission on a host | ix-build, shared by every program on the host |
| Fleet probes and source defects (`fix_source`) | coordinator, until routed by ticket to the owning repository |
| Executing tick actions, dialog answers, in-fleet ladder sends | coordinator (minder role) |
| Paging the owner | Alertmanager |
| Ready tickets for a project (ready-buffer refill) | that project's planner |
| Landing an assigned ticket (spec, code, review, merge) | the lane's code lead |
| Evaluating the coordinator | the retro and department-health session, then the director |

Source: the Ownership section of the orchestrator role spec, version 19.
