# Process audit — every two hours

Run this procedure from the audit schedule, never create schedules here (MIND-R28). Use configured record paths, recipients, tracker projects, plan and host policies. Append a timestamped audit record with the evidence window and next correction owner/ETA.

## Failing tools — always first (MIND-R26)

This section is mandatory even when all tools work. Start with fresh `ix-board fleet status --json`, `ix-board fleet tick --json`, and `ix-board fleet contracts check --json`: retain commands, exits, `complete`, lane count, every class, `stale_order` flag, defect, notice and contract violation. Execute and route every action this committed tick emits exactly once through [tick.md](tick.md), recording run/action id and execution; an audit must never consume a rung without routing it. Exit 0 means all lane classes are determined; notices do not make a run incomplete. A missing command or non-zero/incomplete result is a failure to report, not an empty healthy fleet. For `UNKNOWN`, inspect the pane first and never push work. Report contradictions and source contract violations as ix-board project tool faults, not lane faults.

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

List **every** misreport, outage or unusable tool since the prior audit, including resolved ones. Each entry requires exact invocation, time, expected/actual readings, status/stderr, evidence, impact, ticket, owner/ETA and labelled fallback. For every entry lacking either a ticket in the configured feedback/tooling project or an actionable message to `<tooling-lead address>`, file/send it now. A broken deterministic tool or a fleet contract violation is HIGH. A notice, including an unlisted producer version, is not a defect; track it as a notice unless evidence shows a contract violation. Put all still-open deterministic failures at the top of **every** tick, check-in and audit report until a ground-truth retest passes. Use existing tickets for persistent defects, preserving each occurrence.

After one audit interval without a named owner **and** ETA (either missing), escalate through the configured orchestrator/operator decision route with the ticket and elapsed time. Do not quietly rely on hand evidence or claim a queued tooling message was delivered. State which tools work, fail or remain untested, and the hand fallback actually used.

## Audit the minder (MIND-R25)

Reread check-in and escalation records, scheduler listing and actual run evidence for the full two-hour window:

- Did every scheduled 30-minute check-in happen on time, and did tick/audit loops remain live? List scheduled versus actual times, missing/late runs and their correction.
- Did any minder check-in verdict remain SUSPECT or IDLE-CONFIRMED for two consecutive check-ins? Did the same-pass correction result in a remote artifact? List every breach and current owner/action. Keep these verdicts separate from lane classes; UNKNOWN remains unknown and cannot count as working or idle.
- Was any ticket quiet for two hours (no relevant pushed commit, PR change, ticket comment or merge) while its lane was reported working? Read the destinations again; do not trust “posted” claims or build activity.
- Do the two ground-truth lane samples per host agree with the recorded check-in verdicts? Record both readings and route discrepancies as tool/process defects.
- Which PRs merged versus the configured plan and dependencies? Count delivery against planned work, not commits/tests as substitutes. Name blocked chains and route sequencing decisions without merge/rebase instructions.
- How many incoming escalations were avoidable? Cite the rule that answered each and the one-line coaching sent once. Count the minder's own messages and any scope/etiquette breaches, including repeated reminders within an hour.
- Was every spare agent routed to the orchestrator and assigned its next item from the plan, or was plan exhausted sent to the planner? Check memory reserve, PSI/pressure, swap, queue waits, disk floor and policy capacity. Explain any resource that could not safely take build work; use review capacity where suitable.

For each failure name cause, correction made, owner and verification evidence. Fix the configured process file when the procedure failed; propose a change to the owning repository skill if that is the cause, keeping site-specific values in config. Never report success merely because a correction was sent.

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

## Tool friction is a skill defect (MIND-R29)

List friction since the last audit even when no outage occurred: commands that took several tries, undocumented output fields, flags discovered by trial, hard-to-use tools and missing guidance/skills. Record the **exact failing invocation**, version, exit/stderr or misleading output, attempts, what the skill lacked and the owning skill/repository.

For **each** entry, update/file a correction to the owning skill, or file a ticket to create one if none exists; record the patch/PR or ticket, owner and next action. If another lane already owns that skill fix, link its ticket and evidence rather than making competing edits. Never silently substitute a manual workaround. Keep tool defects under MIND-R26 and skill usability defects here, cross-linking when both apply. An empty friction list must say that none was observed, not omit the section.

## Report

Start with the failing-tools section: HIGH findings, functioning/untested tools, ticket ids, owners/ETAs and fallback. Then report **succeeding** or **failing**, cadence, repeat suspects, quiet tickets, ground-truth sample results, merges versus plan, avoidable escalation count/coaching, spare agents and host health, tool friction and skill corrections. Include the cause and correction for each failure, and the process-file change made. Preserve incomplete evidence as unavailable rather than grading it healthy.
