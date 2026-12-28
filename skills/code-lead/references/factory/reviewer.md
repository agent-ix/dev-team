# Factory lifecycle for reviewer

Generated from the KB lifecycle and the dev-team role spec.
The active Stop hooks need the managed process case source to use these
moves for enforcement. Until it is installed, follow the current role
procedure and use this guide as a reference.

Use the current assigned case and its recorded moves. Commands and producer
results become evidence after the process controller records the move.
A wait needs a live registered resume for the assigned case and session.

## SM-CODE-FACTORY-REVIEW

Owned states: Requested.
Wait states: none.

| Move | Command or producer | Evidence |
|---|---|---|
| `record_clean` | `ix-board review post` with the exact head, method and typed review artifact | Protected receipt linking the assigned reviewer, exact current head, method and clean verdict |
| `record_with_findings` | `ix-board review post` with the exact head, method and typed review artifact | Protected receipt linking the assigned reviewer, exact current head, method and open findings |
