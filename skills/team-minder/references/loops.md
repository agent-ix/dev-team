# Loops

This procedure creates and checks the scheduled loops of a role that runs on a schedule. The calling skill names its loops: the name or command, the schedule and the prompt of each.

1. **Scheduled run.** If this prompt is a loop's scheduled prompt, run only the procedure it names. Create no loop, even when the listing is empty.
2. **List.** Read the harness's scheduler listing (`CronList` in Claude Code). Keep every loop the calling skill names that is already listed.
3. **Create.** Create each named loop that is missing, the way the calling skill says: `CronCreate` with the loop name in the prompt, or the `loop` skill with the skill's command. A session's loops expire, so check the listing at every start.
4. **Record.** Unless the calling skill stops after creating, list again and record each loop's id, prompt and next run. Report a wrong cadence; do not delete or replace the loop.
5. **No scheduler.** Run one pass now, record the missing loops, and ask the user once for a scheduler, giving the command. Never start a private background loop.
