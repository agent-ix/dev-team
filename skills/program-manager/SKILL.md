---
name: program-manager
description: Start or attach to a program team and coordinate its recurring checks with ix-board cadence and the existing team skills.
version: 0.2.0
---

# Program Manager

Start with `/program-manager <program>`. Resolve its Linear team (`team` in the
setup record), planner, code lead and minder from the [program settings table](../program-setup/SKILL.md#where-each-setting-lives),
attach to them, and use `/team-minder <team>` for lane work. A program that
fails a setup step is set up with [program-setup](../program-setup/SKILL.md) first.
At every wake, first run the shared [coordinator check](references/coordinator-guard.md)
for the configured program. Act on overdue work through its owning role, and
retain unresolved conditions until fresh evidence verifies recovery.
Run `ix-board cadence due --program <program> --team <team>` at each wake.

- **Exit 0:** no cadence job is due. Finish the coordinator check before ending this wake.
- **Exit 1:** run each listed due job with `ix-board cadence run <job-id>`.
- **Exit 2:** run each listed due or overdue job the same way, and call out
  overdue jobs or a missing cadence checker as blockers.

Use `/team-retro <team>` for the retro review and `/department-health <team>`
for the health review. Keep the program's next wake externally scheduled; this
skill does not create a session loop.
