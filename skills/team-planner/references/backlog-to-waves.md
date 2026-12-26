# Backlog to waves

Backlog to waves is the method for turning a large pile of open tickets into batches that code leads can work without waiting on each other. Use it when a project has more open tickets than a lead can hold in mind, when counts disagree, or when `team-retro` reports that work is busy but not landing.

Start from structured tracker data. Use prose to find possible missing inputs. Confirm them against acceptance tests, contracts or code before changing order or readiness.

## 1. Inventory with one count

1. Read the project with `ix-board project-chunk <project>` and the scoped queue with `ix-board scope status --program <program> --json`. Use these two as the only counts you quote, and quote the command with every number.
2. Give every open ticket a project and a milestone. `ix-board orphans --program <program>` lists the ones without a project.
3. Classify each open ticket as one of: path (transitively blocks a gate ticket), feature, port or migration, spec, gap (found by a coder or reviewer), stale, or main-breaker. Record the class in the plan, not in ticket prose.

## 2. Name the gates and the path

1. Name the gate tickets: the tickets whose completion ends the layer or milestone.
2. Compute the path set with `ix-board chain` from each gate ticket. The path set is every open ticket that transitively blocks a gate.
3. Give runnable path work first claim on compatible capacity. A held gate need not starve independent work. Report path tickets closed and path tickets remaining, never pull-request counts.

## 3. Seam pass

Before dispatch, run one read-only design pass per cluster of tickets. Each pass answers one question and returns corrections:

| Pass | Question |
|---|---|
| Domain and state | What entities and state does the cluster own, and which neighbour owns the rest? |
| Build order | Which ticket must land first so the others compile and test? |
| Edge cases | Which inputs or states does the spec leave undecided? |
| Dependency changes | Which version, API or contract moves does the cluster need from another team? |
| Undecided spec points | Which requirement needs a ruling before coding? |
| Stale tickets | Which tickets are already done on the default branch? Check the files and symbols there. |

Apply the corrections: close stale tickets with the merge that delivered them, add missing external asks, and note rulings needed.

## 4. Fix the graph

1. Make Linear blocker edges match the code. Add the edge a pass found; remove the edge that no longer holds.
2. Send needs that another team owns to that team's lead as asks. Do not file a local ticket for another team's work.
3. Re-run `ix-board chain` and confirm the path set changed as expected.

## 5. Batch by area

1. One batch is one area (crate, module or requirement block) with one owner. Two lanes never edit the same files.
2. The work class sets the PR shape ([work classes](../../code-lead/SKILL.md#work-classes)): one PR per Batch of tickets that touch the same files or requirement files; one branch and PR per repo for a Block, with its spec and code together. An explicit task, ticket, project or owner instruction overrides the default.
3. Batch 0 is merge-out: pull requests already reviewed. Land them and close their tickets first.
4. Where the team configures a `pr_oversize_lines` limit, split a Point or Batch above it before review, by area, with the split recorded on the ticket. Never split a Block, unless the task, ticket, project or owner says otherwise (LEAD-R22).

## 6. Waves

1. For an ix-board plan, [derive and verify the batch graph](wave-plan.md) before handoff. A batch can proceed when its own prerequisites and gates clear. Only an explicit shared gate makes every member wait for a whole layer.
2. Staff the critical path first and keep it staffed. Off-path batches take only the capacity left over.
3. Use current configured lane capacity and verified build leases, RAM and disk
   reserve to admit work. Keep lane headcount distinct from build slots; no
   hardcoded slot count or inference from `live_subagents`. Missing capacity
   goes to its owner once. Keep honest staffing and build counts separate.
4. Hand each batch to a code lead with `ix-board scope plan` (`--program <program>` or the batch's `--project`/`--milestone` selectors) so readiness, blockers and acceptance excerpts travel with it.
5. Publish the plan at the `plan` path in the program's [setup record](../../program-setup/SKILL.md#where-each-setting-lives), in the terms of the [master spec](https://github.com/agent-ix/dev-team/blob/main/spec/spec.md) section 8.1. The orchestrator assigns from it and nothing else, so it must declare its plan mode and give what that mode needs:
   - wave/Block: the waves in order; per Block its owner lane, its steps (tickets) in order, the lane for any step given to a lane other than the owner, and the Block it is sequenced after, if any; a lane map from each lane's current Block to its next Block; and the ranked queue behind the Blocks.
   - chunk: the scope selectors (initiative, project or milestone, or the program scope) and the chunk size for `ix-board scope plan`.
   - ready queue: the program and its `ready_queue` from `ix-board scope status --program <program> --json`.

   Keep up to two compatible items ready per delivery lane when supply permits (PLAN-R14).

## 7. Freeze and measure

1. Apply the configured intake policy. During a freeze, record exceptions and defer unrelated findings to the owning backlog. Otherwise re-plan the affected path when intake changes.
2. A pull request that finishes part of a ticket references it and does not close it. The pull request that finishes the ticket closes it.
3. Run `team-retro`. Progress is `path_closed` net of `intake_new`, verified on the default branch.

## 8. Re-plan triggers

Go back to step 1 when `team-retro` reports any of: `net_closed_minus_new` negative twice, a count disagreement, an idle path ticket, a wrong blocker edge from a lane, or a gate ticket completing. Re-plan the affected batches only.
