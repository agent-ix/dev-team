---
name: program-manager
description: Start or attach to a program team and coordinate its recurring checks with ix-board cadence and the existing team skills.
version: 0.3.0
---

# Program Manager

Start with `/program-manager <program>`. Read the program's Linear team, roles,
scope and lanes with `ix-board program show <program>`, and the setup record
from the [program settings table](../program-setup/SKILL.md#where-each-setting-lives).
Attach to the planner, code lead and minder, and use `/team-minder <program>`
for lane work. A program that fails a setup step is set up with
[program-setup](../program-setup/SKILL.md) first; a second workstream for the
same coordinator is a second program (`ix-board program create`).

At every wake, first run the [coordinator check](../team-minder/references/coordinator-check.md)
for the program. Act on overdue work through its owning role, and keep
unresolved conditions until fresh evidence shows recovery. Lane state is
`ix-board fleet status --program <program> --json`; never run `fleet tick`.
Then run `ix-board cadence due --program <program>`:

- **Exit 0:** no cadence job is due. Finish the coordinator check before ending this wake.
- **Exit 1:** run each listed due job with `ix-board cadence run <job-id>`.
- **Exit 2:** run each listed due or overdue job the same way, and call out
  overdue jobs or a missing cadence checker as blockers.

Use `/team-retro <team>` for the retro review and `/department-health <team>`
for the health review. The program's next wake follows the
[scheduling rule](../team-minder/references/coordinator-check.md#scheduling);
this skill does not create a session loop.
