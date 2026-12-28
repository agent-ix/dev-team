# Factory lifecycle for coder

Generated from the KB lifecycle and the dev-team role spec.
The active Stop hooks need the managed process case source to use these
moves for enforcement. Until it is installed, follow the current role
procedure and use this guide as a reference.

Use the current assigned case and its recorded moves. Commands and producer
results become evidence after the process controller records the move.
A wait needs a live registered resume for the assigned case and session.
At start, after a recorded move and after a Stop refusal, use the current
state and next command supplied for the case. If live evidence differs
from the recorded move, report the discrepancy with its artifact or event
and follow the next permitted move. A discrepancy under observation
leaves an event for review.

## SM-CODE-FACTORY-CHANGE

Owned states: Assigned, Building, Fixing.
Wait states: Blocked, Escalated.
The prior owned state is recorded in `resumes_to`.

| Move | Command or producer | Evidence |
|---|---|---|
| `block` | Managed process exception adapter | Closed probe result, named owner and registered resume |
| `freeze_for_review` | `gh pr create --head <branch>` | Pushed exact head and required test receipts on the prescribed environment |
| `refreeze` | Repository push and review request adapter | Updated head, resolved findings and fresh required checks |
| `start_build` | Managed worktree and build adapter | Same assigned case, worktree and native session generation |
