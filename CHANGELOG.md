# Changelog

## Unreleased

- The Communication section of the coordinator, code lead, team planner, coder
  and reviewer skills states that its rules are mandatory for every message to another agent.

- The team planner states what each added test or gate catches and costs, with
  defaults that keep them small ("Tests and gates").
- The reviewer records every method of a review, and every artifact of a
  disposition pass, in one `ix-board review post` call, and reads each record's
  outcome from the result (SWM-1532). This needs an `ix-board` newer than
  0.26.0 (main commit `7bff0a95` or later); with an older one it posts one
  record per call.
- The team planner's wave-plan reference uses `ix-board factory view --section
  why_not_moving` in place of `ix-board plan why`, which no longer exists.

## 0.17.0

- The configured Codex role-lane launcher (`scripts/codex-role-lane`, pull
  requests #129 to #139, SWM-1389) ships in this release but is **not qualified
  yet**. Its code-lead checklist stands at 12 of 17, and measured runs on
  2026-12-30 found open defects: a Stop refusal that omits the due ticket when
  the declaration is malformed, and a merged case that never hands over the next
  ticket. Nothing uses it unless someone launches a role lane with it. No program
  other than AIDLC should launch real lanes with it until AIDLC says the
  checklist passed. Pull request #140 is open and is not in this release.
- The coder, reviewer and code-lead skills describe role-state declaration, the
  halt declaration and the verified build wait for configured role lanes
  (FR-019, SWM-1389, SWM-1378). The `role-state`, `declare-child-binding`,
  `--role-state` and `--codex-wake` commands they cite need a newer `ix-board`
  than 0.26.0.
- Blast radius and risk level are recorded before coding (SWM-1077).
- The coordinator runs the weekly improvement round, records the plan at
  assignment, reads factory evidence on wake, and acts on a queued build after
  30 minutes instead of 10 (SWM-1079, SWM-1115).
- The team planner verifies a wave plan from tracker to dispatch and Gantt
  (SWM-1284).
- `make test` runs this repository's tests (SWM-1063). The reviewer skill says
  "template" (PLAT-3115).
- The coordinator skill assigns a layered plan in layer order: a ticket waits
  until its blockers are Done, spare lanes staff the current layer, and each
  wake records the lowest unfinished layer. Role spec: orchestrator version 22
  adds ORCH-R35. The code lead does not merge over an unfinished blocker: role
  spec code-lead version 16 (LEAD-R17) and `rubric-code-lead` version 15
  (SWM-1540).

## 0.16.1

- The coordinator skill records and reads its scheduled duties with `--program <program>`, so `ix-board schedule record` and `schedule obligations` use the one actions file of the program, `obligations/<program>.jsonl` in the ix-board state directory (SWM-1027).

## 0.16.0

- Tickets are delivered whole. Code-lead close-out no longer offers "partial
  delivery"; the reviewer does not pass a pull request that leaves agent-doable
  work of its ticket open; the coordinator counts progress as tickets Done.
- The coordinator records its scheduled duties with `ix-board schedule record`
  (wake, two-hour triage, morning and evening report), so the declared
  obligations read done. Nothing called it before, and every duty read NOT DONE
  (SWM-1027).

## 0.15.0

- The coordinator and code-lead skills have a Releases section (ORCH-R34,
  LEAD-R33), and standing order SO-04 checks it. Role specs: code-lead version
  15, orchestrator version 21. LEAD-R07 excepts the pin moves of such a
  release. Rubric: `rubric-code-lead` version 14 (SWM-1001).
- Role specs follow the general `RoleSpec` type in spec-artifacts-process
  (PLAT-2188). The Evaluations table's `Evaluator` column is now `Reviewer`,
  evidence sources are written `dev-team:<source>`, and cadences are
  `dev-team:tick`, `dev-team:session-end`, `PT3H`, `daily` or `weekly`. Only the
  spelling changed; every rule, threshold and schedule means what it did.
  Role specs: code-lead version 14, coder version 9, minder version 24,
  orchestrator version 20, planner version 9, reviewer version 7, with each
  skill's `role_spec_version` to match. Rubric versions are unchanged.
- The dev team's own checks moved out of the general type into
  `scripts/check_role_specs.py`, run by `make check-role-specs`: the closed
  evidence-source and cadence lists, the reviewer each method allows, required
  triggers, targets and queries, distinct metric and evaluation queries, and
  the `spec/roles/` and `spec/rubrics/` folders.

## 0.14.0

- The skills require ix-board 0.24.0 or later.
- Readers of the `fleet status`, `fleet tick`, `coordinator check` and
  `lead list` JSON read `evidence_complete`, which replaces `complete`. The
  coordinator acts on a lane only when that lane's own row is
  `evidence_complete`, and keeps acting on the other lanes when one row is not.
- Set each program's assignment mode with
  `ix-board program set <program> --assignment blocks|chunks|ready_queue`.
  `ready_queue` is the default. The setting alone decides the mode; set it to
  the mode the plan declares.
- In `blocks` mode the coordinator writes each Block into the program's plan,
  assigns it with `ix-board fleet assign --block <slug>` in an order that links
  the program's common-rules comment, and acts on the flags of
  `ix-board scope blocks` in each wake. Add `common_rules` to the program's
  `setup.toml`.
- Each coordinator wake also updates tickets a merge unblocked, reads main's
  status and the latest tag, fixes a build queued over 10 minutes and checks
  every program host's cleanup job (`cleanup_job` in
  `ix-board hygiene check --json`), on other hosts through the remote shell in
  a `[hosts.<host>]` table of `setup.toml`. A host without a running cleanup
  job is a blocker to fix; one the coordinator cannot reach or fix is reported
  through `ix-board problem report`.
- Tool problems go through `ix-board problem report`; the tooling lead gets a
  message only when one is set.
- Role specs: minder version 23, orchestrator version 19. Rubrics:
  `rubric-minder` version 18, `rubric-orchestrator` version 10.

## 0.13.0

- The skills require ix-board 0.23.1 or later.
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
