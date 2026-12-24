# Harness mapping: Claude Code vs Codex

Both harnesses can run this skill with nothing else installed. Use the row for
the harness you're actually running in.

## Claude Code

- Dispatch a subagent: the `Agent` tool. Pick the `subagent_type` by the ticket's
  recorded level: `dev-team:coder` (coder `routine`), `dev-team:coder-hard` (coder `hard`),
  `dev-team:reviewer` (review). The plugin ships them in `agents/`;
  each preloads its role skill. A `fork` inherits your full context instead of
  starting fresh.
- Run in background: subagents launched with the `Agent` tool already run in
  the background; you're notified when one finishes. No extra flag needed.
- Resume the same subagent: `SendMessage` to its agent ID or name. This is how
  a fix round reaches the original coder with its context intact.
- Halt a subagent: the `TaskStop` tool.
- Message another leader: `SendMessage` reaches sessions on the same machine,
  and sessions on another machine only through Remote Control on the same
  account. Separate accounts per machine means it is same-machine in
  practice; for a leader under a different account, fall through to the
  herdr step below.
- Skills load from: an installed plugin's `skills/` tree (added via
  `/plugin marketplace add` + `/plugin install`), or a project's own
  `.claude/skills/`.

## Codex

- Level-selected agents: `coder`, `coder-hard` and `reviewer` are defined in
  `codex-agents/` ([setup](../../../setup.md#install-the-role-agents)).
  A Codex session spawns a custom agent only when a parent session names it;
  `codex exec` has no flag to select one. A leader running as a Codex session
  may ask for the agent by name. Wherever a named agent cannot be used, which
  includes every detached `codex exec` below, dispatch by skill plus brief: the
  brief names the role skill (`/coder` or `/reviewer`) and carries the ticket
  facts, and the model and effort come from the org's Codex config.
- Dispatch a subagent: run it detached, capturing both a session id and a
  report file:
  `codex exec -C <worktree> -s workspace-write --json -o <worktree>/.report.md "<brief>" > <log>.jsonl &`
  Read the session id from the first event in `<log>.jsonl`, and the
  subagent's final report from `<worktree>/.report.md`. Do not pass `--worktree`: the leader already
  created the worktree. A push step needs network access, and
  whether `workspace-write` grants that depends on the org's sandbox config.
- Run in background: `codex exec` runs to completion in its own process; the
  trailing `&` above backs it with an ordinary OS background job. Codex has no
  separate background flag.
- Resume the same subagent: `codex exec resume <SESSION_ID> "<message>"`, run
  from inside that subagent's own worktree. `codex exec resume` has no `-C` or
  `-s`; pass any config override with `-c` instead. Never pass `--last` when
  more than one lane is running in parallel — it resumes whatever session the
  daemon considers most recent, not necessarily yours.
- Halt a subagent: kill its background process. `codex exec` has no separate
  halt command.
- List subagent sessions: `codex agents` browses all agent sessions on the
  shared local app-server daemon.
- Review a PR: `codex exec review` runs Codex's own review pass against the
  current repository; this is what `/code-review` means on Codex.
- Message another leader: Codex has no cross-session send command. Use the
  messaging order below.
- Skills load from the installed `dev-team` plugin (`codex plugin add
  dev-team@agent-ix-dev-team`), not from the reviewed repository. Resolve
  the skill by name; do not assume a cache version or workstation path.

## Cross-machine leader messaging (either harness)

When herdr is on PATH, use it to reach a leader on another machine, regardless
of which harness either leader runs in:

```
herdr --machine <machine> agent prompt <agent-name> "from <your-lead-name>: <message>" --wait --timeout <ms>
```

The machine flag is a global option, not a flag of `agent prompt`. Saved machines come from `herdr machine list`.

herdr types the message into the receiver's chat as if typed by hand, so
always sign it with your lead name. `--wait --timeout <ms>` waits for the
target to reach idle, done or blocked (or pass `--until` for a specific
state) and fails on timeout. If the target agent is already blocked, herdr
rejects the submission up front with `agent_blocked`, before sending
anything — treat that as "not delivered", not as a stall to retry blindly.
When herdr is not on PATH, skip this step and fall through to the ticket step
in the messaging order below.

## Messaging order

The code lead messages only its planner (see the Communication section in
SKILL.md). Send by, in order, falling through only when the previous step is
unavailable:

1. `ix-relay`, if it is installed.
2. Your harness's own cross-session messaging, if it has one.
3. The herdr command above, for a lead on another machine.
4. Otherwise, record the message as a comment on the ticket and tell the owner
   to relay it.
