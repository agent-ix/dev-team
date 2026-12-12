---
type: how-to
---
# Investigate a stopped lead

To decide whether a stopped lead needs work, check its assignment and the activity of its workers.

## Before you start

Use the program key and lane address from [the roster](read-a-program.md#step-2-read-the-roster). Replace `QSL` and `luna:QSL:luna-codex-1` with those values.

1. Open a terminal on the configured host. Run the checks from any directory.

   ```sh
   ix-board fleet status --program QSL --json
   ```

   Match the lane address. Respect pauses. If the report lacks evidence for this lane, give the source error to the minder.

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

   Match the session and update time to the work you saw. Check whether a review, build or decision can wake the lead.

4. Give the minder the ticket and evidence if work can continue. Ask the orchestrator for another assignment when all duties have ended.

## Result

You have a specific next action, a named wait or a missing source to investigate. A reviewer with an empty request queue can stay available.
