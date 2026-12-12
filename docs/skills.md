---
type: reference
---
# Skill reference

A skill is a set of instructions an agent follows for a specific task.

Choose a skill by the decision you need. Supply the program, project or repository it should work on.

## Usage

Name the skill and give the agent a bounded task. Use your host's skill picker or its command syntax. A lead can delegate a skill to a worker.

### Plan a project

- [program-setup](../skills/program-setup/SKILL.md) registers roles, repositories, lanes and scope for a named program.
- [team-planner](../skills/team-planner/SKILL.md) turns a goal into projects, tickets and dependencies.
- [ticket-triage](../skills/ticket-triage/SKILL.md) classifies candidate tickets from tracker and repository evidence.
- [spec-steward](../skills/spec-steward/SKILL.md) resolves specification gaps for the Filament team.
- [handoff](../skills/handoff/SKILL.md) records ownership, overlap and acceptance checks for a transfer.

### Deliver a change

- [program-manager](../skills/program-manager/SKILL.md) attaches to a program and coordinates scheduled checks.
- [fleet-orchestrator](../skills/fleet-orchestrator/SKILL.md) assigns compatible tickets from the plan to delivery lanes.
- [code-lead](../skills/code-lead/SKILL.md) runs a lane through implementation, review, merge and closure.
- [coder](../skills/coder/SKILL.md) implements the assigned change and runs targeted checks.
- [reviewer](../skills/reviewer/SKILL.md) checks the submitted change independently and records findings.
- [team-minder](../skills/team-minder/SKILL.md) investigates stalled work and routes operational problems.

### Evaluate a feature

- [feature-request](../skills/feature-request/SKILL.md) records a missing capability and its acceptance criteria.
- [feature-check](../skills/feature-check/SKILL.md) verifies a delivered feature against those criteria.
- [feature-feedback](../skills/feature-feedback/SKILL.md) records what worked and where the user had difficulty.

### Inspect progress

- [repo-auditor](../skills/repo-auditor/SKILL.md) answers a bounded question from `origin/main`.
- [status-report](../skills/status-report/SKILL.md) checks completed work, blockers and next actions for a named scope.
- [program-reviewer](../skills/program-reviewer/SKILL.md) prepares a program assessment and decisions for its owner.
- [team-retro](../skills/team-retro/SKILL.md) grades team practices from recorded work.
- [department-health](../skills/department-health/SKILL.md) compares bottlenecks across selected teams.

## Examples

Ask for one read-only repository check.

```text
/repo-auditor Which skills read a program's lane assignments?
```

Ask for a report on an existing program. Replace `QSL` with your program key.

```text
/status-report QSL
```

## Errors

If your host cannot find a skill, [check your setup](../setup.md). If a report lacks an input, keep the affected conclusion open until its owner supplies evidence.
