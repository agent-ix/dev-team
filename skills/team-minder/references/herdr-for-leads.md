# Herdr for leads

This page is a relay procedure; it moves to the ix-relay tool skills.

Use for configured ground-truth reads and authorized standing-order input, not status polling or bypassing MIND-R27. Before pane control, verify `HERDR_ENV=1`; otherwise report missing verified context and stop pane control. Read `herdr --skill` if its instructions are not already loaded. The installed binary's `--help` is authoritative.

## Find the lane and read its tail

```bash
herdr --machine <configured-machine> agent list
herdr --machine <configured-machine> agent get <unique-agent-name>
herdr --machine <configured-machine> agent read <unique-agent-name> --source recent-unwrapped --lines 40
herdr --machine <configured-machine> pane read <returned-pane-id> --source recent-unwrapped --lines 40
```

Omit `--machine` for the current configured server. Match the lane's configured live agent name exactly in the list, then use the returned pane id or unique name on that same server. Do not guess pane ids, use sidebar order, rename a lane or target the focused pane. Ambiguous/missing matches are a blocker. Agent names and pane ids are Herdr handles, not relay addresses; relay identity remains the verified three-part `server:workspace:tab`.

`agent read` resolves a recognized agent; `pane read` reads the raw terminal. An old label or `agent_status` is not proof of work. Compare tail changes, builds and remote artifacts as [checkin.md](checkin.md) requires.

## Submit allowed text safely

Prefer `agent prompt` for a recognized input-ready agent: it handles literal paste and Enter, and refuses a detected blocked dialog. Do not send to an active or blocked agent merely to test it.

```bash
herdr --machine <configured-machine> agent prompt <unique-agent-name> '<literal allowed one-line message>'
```

For an intentionally raw pane submission, after reading and verifying the target/input state:

```bash
herdr --machine <configured-machine> pane send-text <returned-pane-id> '<literal allowed one-line message>'
herdr --machine <configured-machine> pane send-keys <returned-pane-id> Enter
herdr --machine <configured-machine> pane read <returned-pane-id> --source detection --lines 16
```

`send-text` pastes text; it does not submit. Codex panes need Enter after a paste and some need a second Enter: if the first read shows the pasted text still in the input buffer, send Enter once more, then read again. Do not blindly double-submit after activity began or retry the message. Use shell single quoting for literal text without single quotes; for arbitrary text read the prepared message file into a quoted argument (`"$(cat <message-file>)"`), never interpolate it as shell source or use `eval`. Do not place backticks or substitutions inside double-quoted message literals.

Confirm new Working activity with a fresh `agent get` plus pane tail showing that the prompt was consumed and a turn started. A successful write/queued receipt is not proof of a running turn; Working is not proof of artifact progress. If stalled, record both readings and route the failure rather than resending blindly. Do not answer a permission/login/question UI unless exactly one standing order authorizes that answer (MIND-R11–R14, MIND-R19).
