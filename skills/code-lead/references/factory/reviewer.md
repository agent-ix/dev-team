# Factory lifecycle for reviewer

Generated from the KB lifecycle and the dev-team role spec.
Use the current assigned case and its recorded moves. Commands and producer
results become evidence after the process controller records the move.
A wait needs a live registered resume for the assigned case and session.

## SM-CODE-FACTORY-REVIEW

Owned states: Requested.
Wait states: none.

| Move | Command or producer | Evidence |
|---|---|---|
| `record_clean` | `linear issue comment add <ticket> --body-file <artifact>` | Protected receipt linking the assigned reviewer, exact current head, method and clean verdict |
| `record_with_findings` | `linear issue comment add <ticket> --body-file <artifact>` | Protected receipt linking the assigned reviewer, exact current head, method and open findings |
