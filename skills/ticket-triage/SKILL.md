---
name: ticket-triage
description: Triage a batch of new tickets as REAL, FOLD, DUPLICATE, or CANCEL using deterministic Linear, ix-board, and GitHub evidence before taking any ticket action. Never creates tickets.
---

# Ticket Triage

Triage each supplied ticket once. The output is a table with one row per ticket: identifier, verdict, evidence-based reason, and the exact action. Print the complete table before making any state, relation, or comment changes. Never create a ticket.

## Decision rule

- **REAL** — a named test or gate row is red on current `main`; a shipped path returns a wrong answer or crashes; or a review finding falsifies a claim already merged. Keep or move the ticket to the team's active intake state and comment with the failing test/path and evidence.
- **FOLD** — the report adds no separate cause and belongs in an existing open ticket or block. Name that ticket, add one concise note there, then move the incoming ticket to Canceled with a comment pointing to the fold target. Do not create another ticket.
- **DUPLICATE** — the same cause is already tracked by an existing ticket. Name the canonical ticket and link this ticket to it with the duplicate relation.
- **CANCEL** — a nit, deferred capability, or unsupported report that does not meet REAL and has no useful fold. Move the ticket to Canceled and state the reason in a short comment.

Use the strictest matching outcome: a reproducible failure on current `main` or a falsified merged claim is REAL even if another ticket mentions nearby code. FOLD only when the cause is the same. A shared file or test name alone does not prove a duplicate. Do not turn uncertain evidence into REAL; use FOLD only when an open owner exists, otherwise CANCEL and state what could not be verified.

## Evidence pass

1. Read the supplied identifiers and fetch them together with `ix-board issues <ID>... --json`. Use the returned title, description, state, labels, relations, blockers, and linked PRs as the batch record. If an issue is missing or the result is incomplete, report that and do not guess.
2. For every candidate REAL or possible FOLD/DUPLICATE, extract the specific cause, repository, file paths, named test or gate row, and claimed base revision from the issue. Search structured Linear fields with `ix-board search "<distinctive terms>" --json`, then inspect likely existing tickets with `ix-board issues <ID>... --json`. Search comments only when needed with `linear issue query --team <TEAM> --search "<terms>" --search-comments --json`.
3. Check whether the same cause has an open block label: inspect the issue labels and query `linear issue query --team <TEAM> --label "block/<slug>" --state triage --state backlog --state unstarted --state started --limit 0 --json`. Treat the label as evidence of an existing block owner, not as proof that a different failure is the same cause.
4. Check open GitHub PRs for the implicated repository, file, test name, and cause. Use `gh pr list --repo agent-ix/<repo> --state open --search "<distinctive test or file>" --json number,title,url,headRefName`. Follow linked PRs from the issue and compare the changed files when the search finds a candidate.
5. A named historical failure is not enough by itself. Verify the named test on current `main` in the owning repository, using that repository's focused test instructions. Record the exact revision and command/result. If a review finding is offered instead, inspect the finding and merged diff to establish that it falsifies a merged claim. Never run a broad suite just to triage one report.
6. Decide all verdicts and exact actions, print the complete table, and only then apply them. REAL keeps the issue active; FOLD adds one short note to the named open issue/block and moves the incoming issue to Canceled with a fold-target note; DUPLICATE adds the duplicate relation to the canonical issue; CANCEL moves the issue to Canceled with a concise reason. Do not close tickets or add relations before the table is visible. If a write fails, report it and do not silently substitute another action.

## Output

Start with the evidence scope and revision(s) checked, then print exactly one row per input ticket:

| Ticket | Verdict | Reason | Exact action |
| --- | --- | --- | --- |
| QSL-123 | REAL | `crate::test_name` fails on `<revision>`; repro command exits 101 | Keep In Progress; comment: `...` |

Reasons must name the evidence. Actions must include the target ticket for FOLD/DUPLICATE and the state/comment/relation to apply. If evidence is incomplete, say what is unavailable and choose only an action justified by what was observed.

After the table, report action results separately from verdicts. Do not create tickets, automatically close anything before printing the verdict table, or widen a report into new scope.
