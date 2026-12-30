# From ticket blockers to a working wave plan

Use this pass for initial planning and repairs. For a review or simulation, keep the proposed changes separate from live state. The planner owns the graph. The coordinator owns assignments.

## 1. Save the starting evidence

Read the whole program, including projects with no ready tickets. Record the scope, tracker freshness, open IDs, external blockers, current plan revision, active assignments and holds. Check pagination. Compare sets of IDs, since equal counts can hide a duplicate and an omission.

```bash
ix-board program show <program>
ix-board scope status --program <program> --json
ix-board plan --program <program> show --json
ix-board factory view --program <program> --section why_not_moving
```

The stored plan does not query the tracker. Resolve discrepancies before editing the affected rows. Keep already delivered work as evidence. Keep deferred work visible with its release condition.

## 2. Work backwards from each acceptance test

Write one row per batch with its outcome, members, repositories and files, required inputs, evidence of completion, reviewer needs and unresolved questions. For each candidate predecessor ask which test would fail or which required decision would be invalid without its output.

| Finding | Record |
|---|---|
| A ticket consumes a specific artifact | Tracker blocker and corresponding in-plan ticket dependency |
| A shared gate must pass before a batch starts | Explicit batch wait with the gate and reason in the handoff |
| Two writers overlap or a reviewer is scarce | Ownership or capacity constraint in scheduling |
| An external decision, environment or witness is missing | Hold or external blocker, resolver and release evidence |
| The link is only a preference or a suspected dependency | Rank or open question until verified |

Group work that lands and is verified together. Split independently accepted stages if one must land before another starts. Preserve the design owner of a cross-repository Block. After a split check both halves, their consumers and verification scopes. A copied input list cannot express a new dependency between the halves.

## 3. Derive waves before fitting capacity

Map each ticket to its batch. Lift open ticket edges across batch boundaries and union them with explicit waits. Inspect internal edges for an impossible finish-before-start condition. An out-of-plan ticket dependency can be informational only. Enforce unresolved external inputs through the actual dispatch path, for example a tracker gate in tracker mode or a lifecycle hold in plan mode. Verify the consumer is ineligible. Reject unknown local endpoints, duplicate ownership, self-waits and cycles. Check the combined graph before publishing and again on read-back. Individual writes may accept a cycle mixing ticket edges and batch waits. Report its edge path and withhold the affected work.

Roots are wave one. Every other batch is one wave after its latest predecessor. A wide first wave calls for an input review, never an arbitrary width limit. Separate held roots and their descendants from runnable work. Rank runnable work by gate impact, supported duration estimates and priority. Fit it to compatible staffed lanes, reviewer availability and build limits. A scenario must name its assumptions and leave unresolved waits undated.

## 4. Publish the smallest safe change

Check the installed command help. For an authorized write, reuse existing membership and preserve unrelated fields. Use the latest observed revision on each mutation. On conflict re-read and recompute the remaining diff. These are individual operations, so verify any partial result before resuming.

```bash
ix-board plan --program <program> --revision <n> radius set <ticket> --depends-on <input>
ix-board plan --program <program> --revision <n> batch waits-on <consumer> <producer> <other-gate>
ix-board plan --program <program> --revision <n> batch verify <consumer> --target <test> --review-method <method> --review-scope <scope>
```

Replace each placeholder with current evidence. Supply the complete replacement list for each edited field. An empty waits-on list clears it. Keep in-plan ticket prerequisites even if the display needs explicit batch waits. Check the installed version's derived edges before adding redundant waits. Preserve active work and holds. Leave the configured assignment mode intact.

## 5. Prove the result at three boundaries

1. **Plan** — Read back the revision and compare membership and both kinds of dependency. Check every gate has a path from its required inputs. A second pass should propose zero edits.
2. **Dispatch** — Compare the `why_not_moving` holds from `factory view` with the scoped ready queue and, for a real lane, run `ix-board plan --program <program> next --lane <address>`. Explain any disagreement before dispatch. Report ready but unstaffed work separately. A populated chart alone proves no assignment.
3. **Display** — Match program and revision. Compare the feed's predecessor IDs with the plan, then inspect the rendered rows and connectors. Check that dated successors start after required finishes. Distinguish omitted lines, missing data and missing capacity. Report the first runnable outcomes, their owners or staffing gaps, the next gate and each hold.

## Rehearsal

A and B deliver independent contracts. C consumes A. D consumes C and B. E needs an outside witness. F needs E. One available engineer can handle A through D.

Expect roots A, B and held E. Wave two contains C and waiting F. Wave three contains D. One engineer can run A, C, B, D without inventing a C-to-B edge. With zero lanes A and B remain structurally ready. E and F remain undated in either case. If C and D began in one batch, splitting them must retain B as an input to D and add C. With A → C a ticket edge and C → D a batch wait, the planner must reject D as an input to A before writing because it would form A → C → D → A.
