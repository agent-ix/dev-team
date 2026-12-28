# Factory lifecycle for code-lead

Generated from the KB lifecycle and the dev-team role spec.
Use the current assigned case and its recorded moves. Commands and producer
results become evidence after the process controller records the move.
A wait needs a live registered resume for the assigned case and session.

## SM-CODE-FACTORY-CHANGE

Owned states: Ready, InReview.
Wait states: Blocked, Escalated.
The prior owned state is recorded in `resumes_to`.

| Move | Command or producer | Evidence |
|---|---|---|
| `assign` | `ix-board plan assign <ticket> --lane <lane>` | Ready case revision and verified lane reservation |
| `block` | Managed process exception adapter | Closed probe result, named owner and registered resume |
| `merge` | Protected merge provider | Current exact head, required reviews and dispositions, passing checks and authority |
