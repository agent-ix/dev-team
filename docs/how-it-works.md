---
type: concept
---
# How assignments work

A scope is an ordered set of initiatives, projects or tickets assigned to a program or a lead. It can include a short description.

You can use scope to determine who owns a change while several agents work on it.

## Before you start

You should know how your team records tickets and reviews pull requests.

## Programs and lanes

A **program** groups people and agents around one authorized goal. A **lane** is a place on the program roster for a lead. Its address names a server, workspace and tab.

The planner chooses the work in the program. The orchestrator allocates part of that work to each delivery lane. One coordinator can fill both roles.

A code lead dispatches workers within its lane. The lead remains responsible for closing the ticket, even when another agent reviews the change.

## Assignments and activity

A lane can have two assigned tickets, both already in progress. Their order gives priority. A review or build result determines what the lead can do now.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/scope-dark.svg">
  <img alt="Two assigned tickets can have different next actions even when the ready queue is empty." src="images/scope-light.svg">
</picture>

## A common misreading

An empty ready queue can look like a finished program. In a program with a parser under review, the scoped report can show both of these fields.

```json
"ready_queue": []
```

```json
"open_by_state": [{"count": 2, "state": "In Progress"}]
```

The queue lists new starts. The project still has two active tickets.

## Example

A reviewer finds a parser bug while a build checks the error messages. The lead can assign the fix immediately and keep the build running.

When the fix lands, the parser ticket can close if its acceptance checks pass. The assignment keeps both references. The next report shows the remaining build.

If another lane helps with the parser, the plan names each lane's separate contribution. One lead verifies both contributions before closing the shared ticket.

## Next steps

- [Read a program](read-a-program.md)
- [Investigate a stopped lead](stopped-lead.md)
- [Skill reference](skills.md)
