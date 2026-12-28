# Factory lifecycle for coder

Generated from the KB lifecycle and the dev-team role spec.
Use the current assigned case and its recorded moves. Commands and producer
results become evidence after the process controller records the move.
A wait needs a live registered resume for the assigned case and session.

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
