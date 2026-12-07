Read and apply the [first rule in SKILL.md](../SKILL.md) before this audit.

# Process audit — every two hours

Run this procedure from the audit schedule, never create schedules here (MIND-R28). First run the [coordinator guard](../SKILL.md#coordinator-guard) step. Records are in `~/.local/state/dev-team/<program>/`; recipients, tracker projects, plan and host policies come from the [program settings table](../../program-setup/SKILL.md#where-each-setting-lives). Append a timestamped audit record with the evidence window and next correction owner/ETA.

## Failing tools — always first (MIND-R26)

This section is mandatory even when all tools work. Start with fresh `ix-board fleet status --json`, `ix-board fleet tick --json`, and `ix-board fleet contracts check --json`: retain commands, exits, `complete`, lane count, every class, `stale_order` flag, defect, notice and contract violation. Execute and route every action this committed tick emits exactly once through [tick.md](tick.md), recording run/action id and execution; an audit must never consume a rung without routing it. Require `complete: true`, no defects and trustworthy scoped rows for health claims; exit 0 alone is insufficient. Notices do not make a run incomplete. A missing command or incomplete result is a failure to report, not an empty healthy fleet. For `UNKNOWN`, inspect the pane first and never push work. Report contradictions and source contract violations as ix-board project tool faults, not lane faults.

Test **each** status/check tool used in this window against independent ground truth. Sample two distinct lanes per host (all lanes if fewer than two; record the shortfall), comparing pane + actual process/build state + remote git/ticket artifacts with the tool's claims. Test the check itself, not just its cached record.

| Tool/source | Ground-truth comparison |
|---|---|
| Fleet status/tick | Configured lane roster, direct lane evidence, committed actions and their execution; account for missing/undetermined lanes. |
| Fleet source contracts | `ix-board fleet contracts check --json` producer versions, capture results, violations and unlisted-version notices versus the configured source adapters and fixtures. |
| Herdr agent state/pane labels | Read the actual pane tail and process/session association; labels/timers alone are not progress. See [herdr-for-leads.md](herdr-for-leads.md). |
| Shared build status (`ix-build`) | Request owner/id/state versus actual command/process and terminal outcome; finished or cancelled entries must not masquerade as live work. |
| Relay doctor/delivery | Compare diagnostics and receipts for real authorized handoffs with destination evidence. Distinguish queued, delivered and acknowledged; no artificial status polls or duplicate sends. If no delivery sample exists, mark delivery untested with a follow-up owner. |
| Relay hooks and metrics source | Compare source timestamps, hook events, scrape freshness and probe health with observed lane activity; missing/unreadable series are unavailable, not zero. |
| Any other status/check tool used | Name the independent source, observation time and expected versus actual result. Untested is not “working.” |

List **every** misreport, outage or unusable tool since the prior audit, including resolved ones. Each entry requires exact invocation, time, expected/actual readings, status/stderr, evidence, impact, ticket, owner/ETA and labelled fallback. For every entry lacking either a ticket in the configured feedback/tooling project or an actionable message to the tooling lead in `setup.toml`, file/send it now. A broken deterministic tool or a fleet contract violation is HIGH. A notice, including an unlisted producer version, is not a defect; track it as a notice unless evidence shows a contract violation. Put all still-open deterministic failures at the top of **every** tick, check-in and audit report until a ground-truth retest passes. Use existing tickets for persistent defects, preserving each occurrence.

After one audit interval without a named owner **and** ETA (either missing), escalate through the configured orchestrator/operator decision route with the ticket and elapsed time. Do not quietly rely on hand evidence or claim a queued tooling message was delivered. State which tools work, fail or remain untested, and the hand fallback actually used.

## Audit the minder (MIND-R25)

Before any claim that "no work is available", "nothing unheld" or a lane is "idle", take a fresh inventory in this same pass: open tickets by state, blocker relations, open PRs and lane panes. Cite each source query and its UTC observation time in the audit log, and link the claim to that inventory. Stale or unavailable evidence cannot support the claim. Review every such claim in the audit window against the inventory taken in its originating pass; a claim without it is a finding, even if a later inventory agrees. Record and correct unsupported claims with verified facts.

Reread check-in and escalation records, scheduler listing and actual run evidence for the full two-hour window. Read at least the last four check-ins:

- Did every scheduled 30-minute check-in happen on time, and did tick/audit loops remain live? List scheduled versus actual times, missing/late runs and their correction.
- Did any minder check-in verdict remain SUSPECT or IDLE-CONFIRMED for two consecutive check-ins? Did the same-pass correction result in a remote artifact? List every breach and current owner/action. Keep these verdicts separate from lane classes; UNKNOWN remains unknown and cannot count as working or idle.
- Was any ticket quiet for two hours (no relevant pushed commit, PR change, ticket comment or merge) while its lane was reported working? Read the destinations again; do not trust “posted” claims or build activity.
- Do the two ground-truth lane samples per host agree with the recorded check-in verdicts? Record both readings and route discrepancies as tool/process defects.
- Which PRs merged versus the configured plan and dependencies? Count delivery against planned work, not commits/tests as substitutes. Name blocked chains and route sequencing decisions without merge/rebase instructions.
- How many incoming escalations were avoidable? Cite the rule that answered each and the one-line coaching sent once. Count the minder's own messages and any scope/etiquette breaches, including repeated reminders within an hour.
- Which check-in fields (A to G) were missing or `NOT-READ`? Which idle lanes stayed unassigned for more than one tick? Which in-scope tickets were canceled or parked? Which questions went to the owner that a rule answered (MIND-R31, MIND-R32)? Fix each in this audit.
- Was every spare agent routed to the orchestrator and assigned its next item from the plan, or was plan exhausted sent to the planner? Check memory reserve, PSI/pressure, swap, queue waits, disk floor and policy capacity. Explain any resource that could not safely take build work; use review capacity where suitable.

For each failure name cause, correction made, owner and verification evidence. Fix the configured process file when the procedure failed; propose a change to the owning repository skill if that is the cause, keeping program values in the [program settings](../../program-setup/SKILL.md#where-each-setting-lives). Never report success merely because a correction was sent.

## Self-review: classes of my own failure (every audit, after the tools section; MIND-R25)

Answer each class with evidence from the last two hours; a "no" needs a cited check, not a feeling. Any "yes" is a finding with a correction made in the same audit.
1. **Proxy for truth.** Did I treat a convenient view (a queue, a status table, a metric, a list) as the whole picture? Ask what the source leaves out and compare with the authoritative one.
2. **Narrowed instruction.** Did I read an instruction in the narrowest or most restrictive way (priority as exclusivity, "reduce X" as "stop X")? Prefer the reading that keeps work flowing and re-read the owner's exact words.
3. **Over-correction.** After a correction, did I stop an action instead of changing its form?
4. **Label instead of action.** Did I close a failing state with a word ("justified", "expected", "waiting") the rules do not define? A state the rules call a failure needs an action or an escalation.
5. **My own text as the cause.** Do my prompts, plans and notes still carry a rule that conflicts with the latest direct instruction? Re-read them against it.
6. **Rule conflicts and undefined terms.** Did I act on a rule that conflicts with another or on a term nothing defines, and pick the convenient reading silently? Name the conflict and report it.
7. **Measuring compliance, not outcome.** Did every check pass while the outcome failed? State the outcome and measure it directly.
8. **Unowned work.** Is any planned work without an owner, or between roles because one agent holds several? Count it, by project.
9. **Stale facts.** Did I act on a list or state I did not re-verify just now?
10. **Wrong channel or volume.** Did I give work or authority where the receiver treats it as data, answer reports that needed no answer, or send what the ticket already shows?
11. **Accepted claim.** Did I accept "done", "idle", "blocked" or "waiting" without ground truth?
12. **Skipped deterministic step.** Did I use a habit check in place of the deterministic one?
13. **Obviousness test.** What would the owner find obvious that I am not doing? If a worker idles, is every unowned planned item assigned?
14. **Known failures.** Did I repeat a known failure? The list: "nothing unheld" without a fresh inventory; a stale list used as the inventory; assigning from the backlog; stopping in-scope work; typed timestamps that no command produced; prose replies to acks; checking builds a lane can check; leaving a mergeable PR open; asking whether idle lanes should stop.

## Tool friction is a skill defect (MIND-R29)

List friction since the last audit even when no outage occurred: commands that took several tries, undocumented output fields, flags discovered by trial, hard-to-use tools and missing guidance/skills. Record the **exact failing invocation**, version, exit/stderr or misleading output, attempts, what the skill lacked and the owning skill/repository.

For **each** entry, update/file a correction to the owning skill, or file a ticket to create one if none exists; record the patch/PR or ticket, owner and next action. If another lane already owns that skill fix, link its ticket and evidence rather than making competing edits. Never silently substitute a manual workaround. Keep tool defects under MIND-R26 and skill usability defects here, cross-linking when both apply. An empty friction list must say that none was observed, not omit the section.

## Assignment and efficiency audit

The configured plan is the scope file and the lanes' `agent-msg work scope`, including the configured ix-board focus when that is the assigned scope; apply the [scope definition and query rules](../SKILL.md#invocation-and-configuration). Never hard-code focus or initiative names.

Check every assignment and stop order in the audit window against its originating pass's scope query output. An assignment names a ticket in that scope; a stop order names the ticket, its relation to the scope and the reason for stopping. An outside-scope claim explains why with query evidence; unavailable membership is not proof of exclusion. An assignment without its in-scope source ticket, or an unsupported stop order, is a finding; backlog is never a source. Record the ticket, scope query output, command, UTC observation time and any finding in the audit log. If no scope is set, or no ticket in it is available for a lane, report that to the owner with fresh query output, any configuration/query failure and inventory evidence; never fill the lane from outside the scope. Check that prior missing-scope and no-work reports included their originating pass's query output or configuration/query failure.

For the same two-hour evidence window, evaluate how work was assigned, grouped and sliced, per team and lane. Use event timestamps in `[window start, window end)` and name the exact source query, coverage and unavailable fields. Use `ix-board retro snapshot` values when the stored snapshot's team, query and window match; include the metric id, status and query. In particular, reuse `prs_per_ticket_max`, `fix_rounds_max` / `fix_rounds_total`, `pr_cycle_median_hours` / `pr_cycle_p90_hours` and `agents_idle_minutes_max` when available. A different snapshot window is context only. Do not convert an unavailable metric to zero or claim a hand count came from ix-board.

Use each block's Linear label, `block/<slug>`, as its shared identifier across
tickets and repositories. Read labels through Linear's `list_issues` label
filter when collecting block issues; include the exact label filter in the
source query. The block label must appear on every ticket the block closes,
the PR title must start with `[block/<slug>]`, and the branch must contain the
slug. The convention is plain ticket metadata, not a separate object. Do not
create missing labels during the audit.

Run the block-label checks over the tickets and linked PRs in the same audit
window, and print the flagged IDs with the query and coverage:

- flag a ticket carrying more than one distinct `block/<slug>` label;
- flag a block label whose tickets map to more than one open or merged PR in a
  repository (the block's slice ratio is PRs per repo; the expected value is
  one);
- flag any in-scope PR whose linked ticket has no `block/<slug>` label;
- flag any `block/<slug>` label whose tickets have no linked PR.

Check across all repositories named by the plan. Keep open and merged PR counts
separate, show the ticket and PR IDs behind each flag, and say when the issue
or PR attachment data is unavailable. If the installed ix-board metric does
not expose the Linear label query or these flags, report that metric as
unavailable and cite the exact command and version; do not substitute zero or
claim a hand count is ix-board output.

Report these deterministic counts and the underlying issue, block, PR or lane ids:

- **PR and ticket shape:** count PRs per ticket and tickets per PR from Linear issue-to-PR attachments and GitHub PRs created or merged in the window. Give both distributions and flag any ticket with more than two PRs. Treat each configured/recorded block as its own unit; report the block's PR count and any fix PRs separately. For file overlap, include open intervals that intersect the window even if the PR predates it.
- **Review and rework:** report review rounds and fix PRs per block from GitHub review events and PR history, joining to the recorded block/tickets. Count a review round at each submitted review decision; use ix-board `fix_rounds_*` when available (highest `round=` in matching `reviewer-dispositions` markers). Count a fix PR only when the PR record links it to the block and explicitly identifies it as a fix or response to review findings. List PRs that changed after review.
- **File overlap:** list pairs of simultaneously open PRs whose changed-file sets intersect, using GitHub's open PR file lists and their observed open intervals. Count each PR pair once and name the shared paths.
- **Assignment changes:** count blocks re-assigned or paused using Linear ownership/state history and the assignment record; list each transition and timestamp. Do not infer a reassignment from a branch, PR author or relay conversation alone.
- **Idle-with-no-block:** count incoming lane messages to the minder or orchestrator that explicitly ask what work to take next (for example, “what next?” or “what should I work on?”) while Linear/assignment records show the lane held no block at that timestamp. Report idle minutes per lane from verified Herdr activity. Distinguish observed idle from unavailable or unverified lane time.
- **Ticket discussion churn:** count Linear comments per ticket in the window. Class a comment as a status update only when its event type or body explicitly marks it as a status/progress update; class comments with new evidence, decisions, blockers or actions as substantive. Leave ambiguous comments unclassified and show that count. Flag unusually high totals (for example, more than 20 comments, or a status-update majority); cite the ticket and counts.
- **Minder messages:** count outbound minder relay messages in the window, by recipient lane and in total. Use sender identity and relay log events; keep queued, delivered and acknowledged outcomes distinct.
- **Assignment-to-merge time:** report elapsed time from each block's recorded assignment event to its associated merged PR, using Linear assignment history and GitHub merge timestamps. Keep open, unassigned or unmatched work out of the average and list it separately.
- **Assignment completeness:** for each assignment, check whether the source record states all of: block, tickets, repo/worktree/branch, PR shape, named tests, reviewer, merge command, close, next, blocked and out. Give complete/total and list missing fields by assignment.

For each finding, state the stop-gap applied to current work, the owning skill correction to make later, and the owner. Add every unresolved or material finding to the report's **raise** list, naming the follow-up skill PR where one is needed; do not create a new ticket from this audit. Reuse team-retro / ix-board retro snapshots only for fields they already compute; do not expand their metric catalog in this audit or present an unsupported hand reconstruction as a snapshot metric.

## Report

Start with the failing-tools section: HIGH findings, functioning/untested tools, ticket ids, owners/ETAs and fallback. Then report **succeeding** or **failing**, cadence, repeat suspects, quiet tickets, ground-truth sample results, merges versus plan, avoidable escalation count/coaching, spare agents and host health, tool friction and skill corrections. Include an **Assignment and efficiency audit** section with the measures and stop-gap actions above, plus a **raise** list for follow-up skill corrections. Include the cause and correction for each failure, and the process-file change made. Preserve incomplete evidence as unavailable rather than grading it healthy.
