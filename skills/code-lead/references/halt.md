# Declare a halt

Before ending a factory turn, put one plain `HALT` line in the final
response for each ticket covered by this invocation. Use the current
assignment and the evidence references the controller can verify. Put the
JSON on the same line as `HALT`. The rule applies in Codex and Claude.

```text
HALT {"ticket":"SWM-123","state":"done","evidence":"https://github.com/agent-ix/example/pull/42@HEAD"}
HALT {"ticket":"SWM-123","state":"blocked","blocker":"SWM-124","evidence":"linear:SWM-124"}
HALT {"ticket":"SWM-123","state":"waiting","job":"build-digest","wake":"wake-id"}
HALT {"ticket":"SWM-123","state":"handed_off","recipient":"server:workspace:tab","receipt":"message-id"}
```

- **Done.** Verify the role's required output on the current candidate. A
  coder verifies the pushed change and required tests. A reviewer records
  the exact-head review and dispositions in the ticket. The code lead
  verifies checks, independent review and the merge when required. The
  coordinator checks completed work and remaining obligations.
- **Blocked.** Name the active recorded blocker and its evidence. A guess,
  missing source or unrecorded dependency does not establish a blocker.
- **Waiting.** Name the live job and the registered wake that will resume
  this assignment. Use the existing wake path. A running job by itself
  does not establish a resumption path.
- **Handed off.** Name the verified recipient and the relay receipt for the
  ticket. Confirm that the recipient has the assignment. Enqueue alone
  does not establish transfer.

For a PR-backed result, use the exact PR URL followed by `@` and its full
head SHA. For a session wake, begin its prompt with `RESUME TICKET JOB` so
the verifier can match it to the declared job and ticket.

The Stop guard records its decision. If it requests a correction, continue
the assigned work or supply verifiable evidence. Honor operator interrupts
and pauses under the existing control rules.
