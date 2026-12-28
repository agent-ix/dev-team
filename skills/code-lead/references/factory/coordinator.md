# Factory lifecycle for coordinator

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

## SM-CODE-FACTORY-COORDINATOR

Owned states: Opened, Working.
Wait states: Waiting.

| Move | Command or producer | Evidence |
|---|---|---|
| `begin` | `ix-board coordinator check --program <program> --json` | Fresh inventory and source coverage for the pinned program and coordinator |
| `record_progress` | Existing coordinator check and fleet action receipts | Exact case, action and current provider result or authority decision |
| `register_wait` | Managed session controller's wake-registration producer | Live resume identity, target session generation, owner and due event |
| `resume` | Managed session controller's resume producer | Exact registered event or withdrawal plus fresh program check |
| `settle` | Managed process controller's completion producer | Computed guard facts and immutable evidence identifiers for this revision |
