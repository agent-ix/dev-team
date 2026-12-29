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
the scoped OpenShell hook acknowledges an accepted `done` or `blocked`
declaration as `waiting-on-coordinator`. On a recovery wake or Stop refusal,
reread the authoritative case before choosing or reporting its current move.
If the assigned case source is unavailable, report it as a blocker and leave
guarded moves pending.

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
- **Waiting.** Follow [Waiting for a build](#waiting-for-a-build) to
  verify the live job and registered wake that will resume this assignment.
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

## Waiting for a build

Use the authorized build queue. Submit with `ix-build submit` when the
configured route supports detached submission. Set `--ticket` to the
assigned ticket. Take any independent moves the current assignment allows
while the job runs.

- **Herdr Codex.** The verified program coordinator runs the watcher for
  the exact lead lane. The worker reads the current `WAIT_REGISTERED` result
  for its ticket and native session and copies `codex_wake.job` and
  `codex_wake.wake` into the `HALT` declaration. The `job` field identifies
  the running attempt and `wake` starts with `codex-wake:`. A queue request
  ID or a queued build cannot establish a live registered wait.

  ```sh
  ix-board lead recover --program PROGRAM --lane server:workspace:tab --watch --enforce --codex-wake --json
  ```

- **Registered Claude host session.** Use an authorized native recurring
  wake in the current session with a prompt beginning `RESUME TICKET JOB`.
  The host guard matches the registered wake ID and requires a five-field
  schedule with at most 30 minutes between wakes.

For either host path, verify that the wake belongs to this ticket and
session and that no other assigned move is available. Use the current
`ROLE_STATE` with result `waiting` when the authoritative case provides it
and declare the ticket's `HALT` as `waiting`. Stop verifies the evidence
before the turn ends. A parent wake does not resume a child. If a verified
wake is unavailable, route the gap once to the lead or coordinator and take
any other authorized move. Use another disposition only when its evidence
supports it. On wake, re-read the original build result and current case
before advancing.

For OpenShell with `--assignment-file`, when a build needs a wake, route the
ticket and exact build request once to the coordinator through the existing
continuation path. Continue eligible work. Declare `done` with the assigned
repository's PR URL in `evidence` or `blocked` with a `reason` when supported
by the current assignment evidence.
