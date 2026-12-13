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
  <img src="images/recovery-light.svg" alt="The Stop hook and the minder check the same duty before asking a lead to continue.">
</picture>

## Check the lane

1. Open a terminal on the configured host. Run the checks from any directory.

   ```sh
   ix-board fleet status --program QSL --json
   ```

   Match the lane address. Respect pauses. Compare the open turn, relay queue and branch activity separately. Queued input can arrive while the lead works. A quiet branch alone cannot prove the lead stopped.

2. Compare the two assignments in the same terminal.

   ```sh
   ix-board scope status --program QSL --json
   ix-board scope status --lane luna:QSL:luna-codex-1 --json
   ```

   Verify that the ticket belongs to the program and lane. Check the ticket's blockers and open pull requests.

3. Check the worker report.

   ```sh
   agent-msg work --lead luna:QSL:luna-codex-1 snapshot
   ```

   Match the lead session and exact worker ID to the latest harness activity. A native child can have an empty pane and session in the relay report.

   Check whether the child resumed after it finished. If two names could refer to one child, ask the lead to verify both keys. Leave uncertain records in place. A completed review may still need a verdict posted on the ticket.

4. Find the next duty.

   ```sh
   ix-board lead check --program QSL --lane luna:QSL:luna-codex-1
   ```

   Read `action`, `next` and `subject`. For `CHECK_REVIEW`, verify whether the reviewer posted the verdict on the ticket. For `CHECK_BUILD`, inspect the failure on the named revision. Give the minder any missing or stale evidence from `gaps`.

5. Preview recovery without sending a reminder.

   ```sh
   ix-board lead recover --program QSL --lane luna:QSL:luna-codex-1
   ```

   Record the result. A duplicate means the same duty already received a claim. Let the minder verify progress on the next scheduled check. Never send a second prompt to compensate for delayed delivery.

## Result

You have a specific next action, a named wait or a missing source to investigate. A reviewer with an empty request queue can stay available.
