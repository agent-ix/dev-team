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
Block's steps together in one PR per repository, and say so in the assignment:
split PRs re-review the same files and collide with each other.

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
