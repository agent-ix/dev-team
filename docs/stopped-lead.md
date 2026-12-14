---
type: how-to
---
# Investigate a stopped lead

To decide whether a stopped lead needs work, check its assignment and the activity of its workers.

## Before you start

Use the program key and lane address from [the roster](read-a-program.md#step-2-read-the-roster). Replace `QSL` and `luna:QSL:luna-codex-1` with those values.

Check that `ix-board lead recover --help` and `agent-msg work recover --help` are available. If either command is missing, ask the minder to verify the rollout before using automatic recovery.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/recovery-dark.svg">
  <img src="images/recovery-light.svg" alt="The Stop hook and the watcher check the same duty before asking a lead to continue.">
</picture>

## Check the lane

1. Open a terminal on the configured host. Run the checks from any directory.

   ```sh
   ix-board fleet status --program QSL --json
   ```

   Match the lane address. Respect pauses. Compare the open turn, relay queue and branch activity separately. Queued input can arrive while the lead works. A quiet branch alone cannot prove the lead stopped.

   An idle session may still own open PRs. For example, a reviewer can
   finish after the lead ends its turn. Check for new evidence on every
   assigned ticket before treating a lead as available.

2. Compare the program and the ordered assignment in the same terminal.

   ```sh
   ix-board scope status --program QSL --json
   ix-board scope status --lane luna:QSL:luna-codex-1 --json
   ```

   Verify that the ticket belongs to the program and lane. Check the ticket's
   blockers and open pull requests. The current lane scope supplies the order.
   When a handoff comment lists different tickets, use the verified scope and
   route unresolved ownership conflicts to the orchestrator. Continue unrelated
   duties. Never add an unassigned ticket because a comment says NEXT.

3. Check worker activity and the next duty.

   ```sh
   ix-board lead check --program QSL --lane luna:QSL:luna-codex-1
   ```

   Read `worker_reconciliation` for each observed worker. Check the parent session and worktree when the ticket is unknown. A worker can resume after finishing. A returned review may still need a verdict on the ticket.

   Read `action`, `next` and `subject`. For `CHECK_REVIEW`, verify whether the reviewer posted the verdict on the ticket. For `CHECK_BUILD`, inspect the failure on the named revision. Give the minder any missing or stale evidence from `gaps`.

   After a wake, look up the named ticket in `candidates`. When the watcher
   already claimed a reminder, `next` can be null and the status can be
   `ALREADY_PROMPTED`. Confirm the action still applies.

   | Evidence | What to check |
   |---|---|
   | A reviewer posted FAIL | Match the marked comment to the linked PR and its current head. A stale review cannot request changes on a newer head. |
   | The train has a READY line | Check the [train binding](../skills/program-setup/SKILL.md#train-intake), the source ticket, the exact PR head and later dispositions. A draft cannot enter the train. |
   | A reviewer has no request | Leave the seat available. Check the coordinator's request binding if work was expected. |

4. Preview recovery without sending a reminder.

   ```sh
   ix-board lead recover --program QSL --lane luna:QSL:luna-codex-1
   ```

   A duplicate means the same duty already received a claim. Check the next recorded change for progress. Never send a second prompt to compensate for delayed delivery.

## Result

You have a specific next action, a named wait or a missing source to investigate. A reviewer with an empty request queue can stay available.
