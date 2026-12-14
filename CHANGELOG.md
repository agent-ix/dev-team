# Changelog

## Unreleased

- The skills now require ix-board 0.23.0 or later.
- Reviewers record each review and disposition round with
  `ix-board review post`, which allocates the SR id, builds and posts the
  comment, adds `has-review` and reads it back. SR files carry a
  `## Review data` section and one `## Dispositions (round N)` section per
  round.
- Code leads check the review record before a merge with
  `ix-board review merge-ready`.
- Coordinators report tool, credential and host problems with
  `ix-board problem report`. Set each program's feedback project first:
  `ix-board program set <program> --feedback-project <name>`. Without it the
  command files nothing.
- A `fleet tick` run outside `cadence run` passes `--scheduled-job <id>`
  naming a `fleet_tick` job of the cadence manifest.

## 0.12.0

- The `team-minder`, `fleet-orchestrator` and `program-manager` skills are
  removed, with no aliases. The new `coordinator` skill holds both the minder
  and the orchestrator role for one program. Switch any session, prompt or
  scheduled wakeup that invokes an old name to `/coordinator <program>`, and
  bind the orchestrator role to the coordinator's address (`program-setup` step 2).
- The plugin ships `coder`, `coder-hard` and `reviewer` role agents. Claude
  Code loads them from the plugin. Codex does not load agents from plugins:
  copy `codex-agents/*.toml` into `.codex/agents/` as described in
  [Install the role agents](setup.md#install-the-role-agents).
- The new `change-evidence` skill holds the requirement-tag and
  dependency-move rules. Coders follow it and reviewers check PRs against it.
- Reviewers report only `high` and `medium` defects as findings. Wording and
  naming observations go in one `Notes:` line that needs no disposition and
  does not change the verdict.

`make check-skills` now also requires every role to have a Claude and a Codex
agent that name the same skill.

## 0.11.1

- Handoffs point to the live lane scope for ticket order. Leads can continue
  unaffected work when an older assignment comment disagrees.
- Reviewers include the PR number and verdict in their existing ticket
  comments. Integrators can bind a train queue separately from a single PR.
- Stopped-lead diagnosis distinguishes an idle session from an available
  lead and checks the named duty even after a reminder has been claimed.

Check installed ix-board support for review and train recovery before relying
on automatic wakes. Updating these skills does not enable enforcement.
