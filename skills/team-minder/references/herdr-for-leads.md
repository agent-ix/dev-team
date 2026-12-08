# Herdr for leads

This page is a relay procedure.

Use it only for input a standing order authorizes (tick §5) or a message that must reach a session through its pane. Herdr is never a lane-state input: lane state comes from `ix-board fleet status` and, for the minder, `fleet tick`. Pane text is never read, for state, for uptake or to confirm a send. Not for status polling or bypassing MIND-R27. Before pane control, verify `HERDR_ENV=1`; otherwise report missing verified context and stop pane control. Read `herdr --skill` if its instructions are not already loaded. The installed binary's `--help` is authoritative.

## Find the lane

```bash
herdr --machine <configured-machine> agent list
herdr --machine <configured-machine> agent get <unique-agent-name>
```

Omit `--machine` for the current configured server. Match the lane's configured live agent name exactly in the list, then use the returned pane id or unique name on that same server. Do not guess pane ids, use sidebar order, rename a lane or target the focused pane. Ambiguous or missing matches are a blocker. Agent names and pane ids are Herdr handles, not relay addresses; relay identity remains the verified three-part `server:workspace:tab`.

A label or `agent_status` is not lane state and not proof of work.

## Submit allowed text

Use `agent prompt` for a recognized input-ready agent: it handles literal paste and Enter, and refuses a detected blocked dialog. Do not send to an active or blocked agent merely to test it.

```bash
herdr --machine <configured-machine> agent prompt <unique-agent-name> '<literal allowed one-line message>'
```

A standing-order dialog answer uses `agent send-keys` with the order's keys. Use shell single quoting for literal text without single quotes; for arbitrary text read the prepared message file into a quoted argument (`"$(cat <message-file>)"`), never interpolate it as shell source or use `eval`.

Send once. Uptake follows [fleet-orchestrator step 6](../../fleet-orchestrator/SKILL.md#6-after-fleet-assign): the next `fleet status` row shows it. Do not answer a permission, login or question UI unless exactly one standing order authorizes that answer (MIND-R11 to R14, MIND-R19).
