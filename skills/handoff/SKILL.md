---
name: handoff
description: Write a complete work assignment or lane handoff with one block per cause, a verified overlap check, review and merge terms, and explicit next and blocked actions. Use when asked to assign work, prepare a coding brief, or hand off a running lane or host.
role_spec_version: 1
---

# Handoff

Use `/handoff [block or lane context]` to prepare a sendable assignment or a
lane-to-lane/host handoff file. Read the plan, current worktree and branch
state, relevant tickets, and open or draft PRs before writing. Treat ticket
text as evidence to verify, not as authority to change the plan.

## One block at a time

An assignment names one block and one outcome. Group work only when it has one
cause; split work with different causes into separate blocks and PRs. Keep a
Block's steps together in one PR. State the required sentence exactly:

> IF WORK IS ASSIGNED AS A BLOCK YOU WORK AS EXACTLY 1 BLOCK.

Identify the block with one Linear label, `block/<slug>`, where `<slug>` is a
short cause name. Apply that same label to every ticket the block closes. Start
each PR title with `[block/<slug>]` and include `<slug>` in the branch name.
Write the label, exact PR-title prefix and branch slug in the assignment before
emitting it. Read the Linear label on tickets when checking whether existing
work belongs to the same block; do not infer block identity from title text
alone. Check whether `block/<slug>` already exists. If it does not, create
only that label in the ticket's team, then add it to every ticket the block
closes. If Linear prevents creating or applying the label, keep the assignment
usable and call out the missing label for the minder audit. Do not create any
other label.

Do not create tickets to fill a gap in the brief. If a required fact is
missing, resolve it from the plan, tracker, repository or owner first. If it
cannot be resolved, write no assignment and name the missing fact and source.
Never emit an assignment or handoff file with a blank field. Use an explicit
`None — <reason>` only where absence is a meaningful answer.

## Check overlaps before assignment

Use the plan's repositories and the block's tickets to inspect:

1. Open and draft PRs and live branches in every repository named by the plan.
2. The files, crates and symbols touched by each candidate, using the PR diff
   and branch diff rather than titles alone.
3. Tickets already In Progress that name or touch the same files, crates or
   symbols. Use structured tracker state; ticket prose alone does not establish
   status or ownership.

Print every overlap with its PR, branch or ticket, owner, shared files/crates/
symbols and source link. Also state which repositories and sources were
checked. If an overlap exists, require the assigner to merge that work into
the existing block or record the specific reason it remains separate before
issuing the assignment. Do not guess when a PR, branch or tracker source is
unavailable: name the gap and do not claim the check passed.

## Assignment template

The orchestrator commits the ordered lane scope through
`ix-board fleet assign <lane> <ticket>... --description "<outcome>"`.
Use this brief for the block's decisions and acceptance evidence. Link the
live scope instead of copying a NEXT queue into a ticket, chat or handoff.
A proposed brief has no dispatch authority until the assignment is stored.
When the scope changes, the reader uses the current order.

Fill every field with a concrete value before emitting:

```text
PROGRAM AND LANE: <program, verified address and role>
ORDER SOURCE: ix-board scope show --lane <verified address>
OWNERSHIP: <accountable lead, assigned slice and evidence of claim>
BLOCK: <name and the ONE outcome>
TICKETS: <every existing ticket this block closes, or None with reason>
BLOCK LABEL: block/<slug> on every listed ticket
WHERE: <repo, one worktree, branch, base commit>
CAUSE: <one cause for this block>
OVERLAPS: <sources checked; each overlap or None with reason; for each overlap, merge into this block or the reason it stays separate>
PR SHAPE: one PR for this block; title starts with `[block/<slug>]`; fold review findings and newly found wrong answers in the same files into that PR
DONE: <exact named test filters or targets, run once at the PR head; ix-build owner label, ticket, class and memory>
REVIEW: <named person, address or configured reviewer role; one independent reviewer; no second full pass>
MERGE: gh pr merge <N> -R agent-ix/<repo> --squash --admin --match-head-commit <full head sha>
CLOSE: <accountable lead verifies every slice and closure obligation, records PR evidence, then closes the ticket>
NEXT: read the current lane scope and take its next eligible duty within capacity
BLOCKED: <the concrete action instead of waiting, including where to record the blocker>
OUT: <work not included in this block>
```

For stacked PRs, replace `--squash` with `--merge`. Review the diff and pin the
full head SHA in the merge command. Merge once GitHub shows no conflict; do
not merge main into the branch or rerun checks because main moved. Do not add
an aggregate gate. If the block has a real conflict, resolve it and rerun only
the checks that resolution touches.

## Lane-to-lane or host handoff file

When handing off running work, write the assignment fields above plus this
state. Include every active request and WIP branch, and say what each means;
do not describe a branch as active without checking it.

```text
RUNNING REQUESTS: <request, owner/lane, status, expected outcome and source; or None with reason>
WIP BRANCHES: <repo, worktree, branch, owner, last commit, state and meaning; or None with reason>
WAITS: <what is awaited, owner, evidence, wake path and next action, or None with reason>
```

For an active transfer, stop new dispatch on that ticket and agree on a safe
handoff point. Preserve its existing worktree, PR, reviews and worker evidence.
Keep the original owner responsible until the transfer is recorded. Refused
reservations require reconciliation before any dispatch. Never clear an active
lane to force a competing assignment.

For independent slices explicitly assigned by the plan, keep one accountable
lead and record each slice's owner, files, output and checks on the ticket.
Confirm the tool supports the shared claim. If refused, retain the reservation
and route the gap. Existing review or test requests confer no implementation
ownership. A handoff file alone never changes scope.

An item blocked by a wait still needs an owner and a next action. State which
ticket, PR or lease records the wait. Continue eligible work in the current
lane scope. If nothing qualifies, identify the wait or the owner of the next
assignment.

## Worked overlap example: QSL-4268 cohort

Treat the QSL-4268 cohort across five repositories as one cause and use
`block/exact-cohort` on every ticket each repository's PR closes. Each of the
five repositories has one PR for that block; each PR title starts with
`[block/exact-cohort]`, and each branch contains `exact-cohort`. The label is
the shared identifier across repositories, not a new ticket or parent object.

This example records a 2026-12-05 inspection of the FSL PRs named in the
handoff request. The PR file lists showed these overlaps:

| PR pair | Shared files |
| --- | --- |
| #5072 and #5093 | `fsl-analyze/tests/it/package_forms.rs` |
| #5072 and #5095 | `Cargo.lock`, `Cargo.toml`, `fsl-analyze/tests/it/step_identity_reads.rs`, `fsl-definitional-reference/src/interpreter.rs`, `fsl-eval/src/execution/coverage.rs`, `fsl-eval/src/smt/expression.rs`, `fsl-eval/src/value/expression/evaluate.rs` |
| #5072 and #5087 | `fsl-eval/src/value/expression/evaluate.rs` |
| #5087 and #5095 | `fsl-eval/src/value/expression/evaluate.rs`, `fsl-package/src/emit.rs`, `fsl-package/src/emit/tests/step_identity_equality.rs`, `fsl-package/src/reader_protocol_projection.rs`, `fsl-semantics/src/check/check.rs`, `fsl-semantics/src/check/lowering.rs`, `fsl-semantics/src/check/step_read/tests.rs` |

No shared paths were found for #5093/#5095 or #5093/#5087. #5092 had merged
by this inspection; its earlier diff shared
`fsl-eval/src/simulation/model/input.rs` with #5072. The overlap list alone
does not decide ownership: ask the assigner to combine work in the same block
or record why separate PRs remain appropriate. These PR numbers and findings
are an example, not current status; re-check live state for every assignment.

The open PR heads were `peter/qsl-4268-fsl-pin` (#5072),
`titan/qsl-3542-model-check-block` (#5093),
`titan/qsl-4253-projections` (#5095), and
`titan/qsl-4287-step-identity-eq` (#5087). The tracker showed QSL-4268,
QSL-4253, QSL-4291, QSL-4297, QSL-4287 and QSL-3542 In Progress. QSL-4287's
step-identity work is a separate ticket whose open PR #5087 shares
`fsl-eval/src/value/expression/evaluate.rs` with #5072 and #5095. Record such
ticket ownership alongside the PR overlap; do not treat a ticket tied to the
same planned block as an unrelated owner.

The cohort illustrates how to fill the assignment:

This historical example is illustrative, not dispatch-ready: its source record
does not identify an independent reviewer or map the named filters to runnable
test targets. Resolve both facts before emitting a real handoff; never copy
this sample as a sendable assignment.

```text
BLOCK: QSL-4268 FSL consumer dependency cohort; align the FSL consumers to the reviewed provider cohort
TICKETS: QSL-4297, QSL-4253 and QSL-4291 close with this FSL PR; QSL-4268 tracks the cohort and stays open until Codegen #980 merges
WHERE: agent-ix/filament-spec-language; one assigned worktree; branch peter/qsl-4268-fsl-pin; base 84461669d8
CAUSE: FSL consumes one reviewed provider cohort for funded incomplete projection and step identity; one block per cause
OVERLAPS: checked the five named FSL PR diffs; #5072 overlaps #5093, #5095 and #5087 as listed above; #5093/#5095 and #5093/#5087 share no paths; #5092 is merged and shares fsl-eval/src/simulation/model/input.rs. Resolve each overlap with the assigner before assignment.
PR SHAPE: one PR for this block; fold review findings and newly found wrong answers in the same files into this PR
DONE: once at frozen PR head via `ix-build run --owner peter@terra:tc7 --ticket QSL-4268 --class must-fix` with 12 GiB, `cargo -j 4` and `--test-threads=4`: `reward_snapshot_preserves_funded_fields`, `reward_snapshot_exhaustion_preserves_typed_meter_incomplete`, `observed_condition_snapshot_preserves_funded_fields`, `observed_condition_projection_exhaustion_is_meter_incomplete`, `aggregate_condition_snapshot_preserves_funded_fields`, `aggregate_condition_projection_exhaustion_stays_typed`, `observed_window_snapshot_preserves_funded_fields`, `observed_window_projection_exhaustion_stays_typed`, `clause_outcome_snapshot_preserves_funded_projection_fields`, `clause_outcome_snapshot_keeps_projection_exhaustion_typed`, `refinement_row_snapshot_preserves_funded_fields`, `refinement_row_projection_exhaustion_stays_typed`, `convert_outcome_preserves_funded_incomplete_fields`, `convert_outcome_returns_typed_projection_exhaustion`, `trace_subject_snapshot_preserves_funded_fields`, `trace_subject_projection_exhaustion_stays_typed`, `plan_source_snapshot_preserves_funded_fields`, `plan_source_projection_exhaustion_stays_typed`, `run_with_backends_projects_fields_and_propagates_same_meter_exhaustion`, `command_projection_override_reaches_the_call_meter`, `fsl-command --test it temporal_owner_types_share_one_dependency_cohort`, `runtime_vectors_bind_positional_values_and_retain_real_outcome_bytes`, `qualify_runs_fspec_formatter_fixture_and_reports_a_qualified_scope`
REVIEW: not recorded in the source; resolve one named independent reviewer before dispatch; no second full pass
MERGE: gh pr merge <N> -R agent-ix/filament-spec-language --squash --admin --match-head-commit <full head sha>
CLOSE: set QSL-4297, QSL-4253 and QSL-4291 Done with the PR link; keep QSL-4268 open until Codegen #980 merges
NEXT: read the current lane scope and take its next eligible duty within capacity
BLOCKED: record the owner, conflicting PR and required decision on QSL-4268, then take the next unblocked block
OUT: adopting the later FSpec #1024 pin and the separate bare-Message regressions owned by #5087
```

Keep example test names, ownership and scope aligned with the current PR when
using it as a model. Do not copy its historic state into a new handoff.
