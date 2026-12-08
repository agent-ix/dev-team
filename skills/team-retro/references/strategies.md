# Strategies

Each strategy has a trigger, an owned action and an outcome to inspect. Use
emitted ix-board flags/assessments for quantitative triggers below; never compute
a missing trigger from raw values. Thresholds and review policy come from current
scope configuration. Apply only the strategy that matches supported evidence.

| Strategy | Trigger | Action | Shows up in |
|---|---|---|---|
| Count the path | Emitted busy-without-landing finding | Name gates, read the ix-board blocker path and staff it first | Emitted path-progress improvement |
| Freeze intake | `net_closed_minus_new` negative; lanes filing tickets faster than closing | Open a new ticket only for a path blocker or a main-breaker; record other findings as comments on the owning ticket; measure closed minus new | `intake_new` falling |
| One count | Two sources give different open counts | Pick one structured query, state it with every number, and tag every ticket with a project and milestone | `source_count_disagreement` 0 |
| Fix the graph | A lane reports a blocker edge that is wrong or missing | Run a seam pass (see [backlog-to-waves](../../team-planner/references/backlog-to-waves.md) step 3), correct the Linear edges to match the code, route other teams' needs to their owners as asks | fewer re-plans |
| Merge-out first | Many open pull requests, work waiting to land | Land the reviewed pull requests before starting new work; close their tickets against the merged change | `prs_ready_unmerged` 0 |
| Split large pull requests | `prs_oversize` above 0, rounds climbing | Where a size limit is configured, split a Point or Batch by area before review; never split a Block (steps are commits) unless the task, ticket, project or owner says otherwise; one owner per area; stacked pull requests land in order | `prs_oversize` 0, `fix_rounds_max` falling |
| Tier the review | Emitted review bottleneck | Apply current authorized review policy with one reviewer; fix findings in original PR | Comparable cycle-time trend |
| Targeted checks per pull request | Emitted repeated-gate breach | Run targeted checks and one independent review once per PR; no aggregate gate, gate record or waiver for omitting it | Gate-policy assessment resolved |
| Fix main regressions | `main_red_incidents` above 0 | Author lane fixes the regression its merge caused; a separate rolling lane tests main. Merge after targeted checks and review when GitHub shows no conflict, pinned to the full reviewed head; no recheck solely because main advanced | `main_red_minutes` 0 |
| Verify delivery | A lane IDLE with tickets in its scope in `fleet status` | The minder acts on that row under [fleet-orchestrator step 6](../../fleet-orchestrator/SKILL.md#6-after-fleet-assign); confirm delivered work by PR head or SHA | The lane leaves IDLE, or an explicit blocker |
| Verify done | `path_closed_unverified` or `done_reopened` above 0 | Partial pull requests reference the ticket instead of closing it; count a ticket done only when its change is on the default branch | both 0 |
| Decide in lane | The same decision requested repeatedly | Make the call with a recorded reason; escalate to the user only an action that needs the user's authority, once, with a recommendation | `decisions_open` 0 |
| One directory per ticket | `worktrees_prunable` or `disk_bytes` growing, duplicate clones | One worktree per ticket shared by coder, reviewer and gate; remove it at merge | `worktrees_prunable` 0 |
| Plan ahead with read-only agents | Seams found during coding | Before dispatch, run read-only design agents per cluster (state, build order, edge cases, dependency changes, undecided spec points, stale tickets) and apply their corrections to the graph | fewer reopened or re-ordered tickets |
