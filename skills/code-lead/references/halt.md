# Declare a halt

In a native session launched with `--require-halt`, put one plain `HALT`
line in the final response for each assigned ticket. Use evidence the
controller can verify. Put the JSON on the same line as `HALT`. The
declaration applies in Codex and Claude. A coder or reviewer subagent uses
it when the parent has configured the native `SubagentStop` hook and the
guard can resolve the child's assigned ticket. Other subagents follow the
parent harness handback path. An empty queue verified by the coordinator
needs no declaration.

```text
HALT {"ticket":"SWM-123","state":"done","evidence":"https://github.com/agent-ix/example/pull/42@HEAD"}
HALT {"ticket":"SWM-123","state":"blocked","blocker":"SWM-124","evidence":"linear:SWM-124"}
HALT {"ticket":"SWM-123","state":"waiting","job":"build-digest","wake":"wake-id"}
HALT {"ticket":"SWM-123","state":"handed_off","recipient":"server:workspace:tab","receipt":"original-id"}
```

- **Done.** Verify the role's required output on the current candidate. A
  coder verifies the pushed change and required tests. A reviewer records
  the exact-head review and dispositions in the ticket. The code lead
  verifies checks, independent review and the merge when required. Use the
  PR URL, `@` and the full head SHA for PR-backed evidence. The coordinator
  cites `linear:TICKET` for verified tracker completion.
- **Blocked.** Name the active recorded blocker and its evidence. For an
  authorized active lane pause with a reason, use `operator-pause` and
  evidence `pause:<recorded Unix timestamp in milliseconds>`.
- **Waiting.** Name the live job and the registered wake that will resume
  this assignment. Use the existing wake path. Begin an existing session
  wake prompt with `RESUME TICKET JOB` so it can be matched. If the harness
  cannot supply a verified live wake, keep work active or use another
  disposition supported by evidence.
- **Handed off.** Name the verified recipient and the ticket-bound relay
  receipt. Verify the recipient holds the assignment and the `acted`
  event names the same ticket and current recipient session. Cite its
  `original_id` from `agent-msg log --receipts --json`. For a transfer
  without ticket-attributed receipts, wait for delivery and acknowledgment.
  Have the current recipient send `HANDOFF-ACCEPT TICKET ORIGINAL_ID` as
  the first line of a direct relay reply. Check that the recipient holds
  the ticket before declaring the handoff.

The Stop guard records its decision. If it requests a correction, continue
the assigned work or supply verifiable evidence. Honor operator interrupts
and pauses under the existing control rules.
