# Declare a halt

In a native session launched with `--require-halt`, put one plain `HALT`
line in the final response for each assigned ticket. Use evidence the
controller can verify. Put the JSON on the same line as `HALT`. The
declaration applies in Codex and Claude. A coder or reviewer subagent uses
it when the parent has configured the native `SubagentStop` hook and the
guard can resolve the child's assigned ticket. Other subagents follow the
parent harness handback path. An empty queue verified by the coordinator
needs no declaration.

The declaration is evidence for the Stop check. Case-based verification
of the assigned lifecycle and its recorded moves still needs a trusted
process source. A question, a pending approval or a queued job alone
does not close an obligation. A stand-in cannot satisfy a required live
check.

## Examples

```text
HALT {"ticket":"SWM-123","state":"done","evidence":"https://github.com/agent-ix/example/pull/42@HEAD"}
HALT {"ticket":"SWM-123","state":"blocked","blocker":"SWM-124","evidence":"linear:SWM-124"}
HALT {"ticket":"SWM-123","state":"waiting","job":"build-digest","wake":"wake-id"}
HALT {"ticket":"SWM-123","state":"handed_off","recipient":"server:workspace:tab","receipt":"original-id"}
```

## Usage

When the managed process source supplies the assigned case, report its current
role state at session start, after each recorded move, after a recovery wake,
and after a Stop refusal. Use the exact role, state, result, and permitted next
move it returns:

```text
ix-board role-state --role code_lead --state ready --result move --next-move assign
ROLE_STATE {"role":"code_lead","state":"ready","result":"move","next_move":"assign"}
```

Copy the command's one `ROLE_STATE` stdout line into the current final
response, alongside the ticket's `HALT` line. Include `--next-move` only for
`move`, with the exact permitted move. Use `terminal` only when the controller
returns it after verifying current evidence, settled obligations, and no live
resume. It is the only process case completion result. `waiting`, `blocked`,
`unknown`, `ambiguous`, and `no_applicable_transition` leave the case open.
The command's exit codes are `0` for terminal, `10` for move, `11` for
waiting, `12` for blocked, `13` for unknown, `14` for ambiguous, `15` for no
applicable transition, and `2` for invalid input.

Configure each scoped native Stop hook with this role-specific command:

```sh
ix-board lead stop --program PROGRAM --lane server:workspace:tab --enforce --require-halt --role-state code_lead
```

Replace `PROGRAM` and `server:workspace:tab` with the assigned program and
exact lane. Use `coder` or `reviewer` in place of `code_lead` for those role
sessions. For either OpenShell harness, pass `--assignment-file` with the
protected assignment path. Add `--assignment-harness claude` for Claude.
Codex is the default.
The role-state line reports process output. The authoritative process records
moves and verifies effects. The host Stop guard checks current authority, and
the scoped OpenShell hook reports an accepted declaration as waiting on the
coordinator. On a recovery wake or Stop refusal, reread the authoritative case
before choosing or reporting its current move. If the assigned case source is
unavailable, report it as a blocker and leave guarded moves pending.

- **Done.** Verify the role's required output on the current candidate. A
  coder verifies the pushed change and required tests. A reviewer records
  the exact-head review and dispositions in the ticket. The code lead
  verifies checks, independent review and the merge when required. Use the
  PR URL, `@` and the full head SHA for PR-backed evidence. The coordinator
  cites `linear:TICKET` for verified tracker-only completion. This guard
  version has no source to verify reviewer `done` or a coordinator's
  PR-backed `done`. Keep the assignment open
  or use a different disposition with verified evidence. A repository
  approval by itself does not establish who completed the assigned review.
- **Blocked.** Name the active recorded blocker and its evidence. For an
  authorized active lane pause with a reason, use `operator-pause` and
  evidence `pause:<recorded Unix timestamp in milliseconds>`.
- **Waiting.** Name the live job and the registered wake that will resume
  this assignment. Use the existing wake path. Begin an existing session
  recurring wake prompt with `RESUME TICKET JOB` so it can be matched. The
  guard requires a native five-field schedule with at most 30 minutes
  between wakes. A parent wake does not resume a child. If the harness
  cannot supply a verified live wake, keep work active or use another
  disposition supported by evidence.
- **Handed off.** Name the verified recipient and the ticket-bound relay
  receipt. Verify the recipient holds the assignment and the `acted`
  event names the same ticket and current recipient session. Cite its
  `original_id` from `agent-msg log --receipts --json`. Use the authorized
  assignment path that supplies ticket attribution. An ordinary reply
  without a recipient-session-bound receipt cannot verify the handoff.

The Stop guard records its decision. If it requests a correction, continue
the assigned work or supply verifiable evidence. Honor operator interrupts
and pauses under the existing control rules.

The coordinator also checks fresh staffing and outstanding actions. A
quiet scheduler wake leaves eligible work open until a working lane is
verified. Follow the current coordinator check when the guard reports a
staffing or source obligation.
