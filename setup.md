---
type: how-to
---
# Check your setup

To diagnose a missing skill or command, check your agent host and the tools required by the role.

## Before you start

[Install dev-team](README.md#install) and start a fresh agent session. Use a repository and tracker account you have permission to read.

## Check local setup

1. Open a terminal in your repository. Confirm that the remote points to the expected project.

   ```sh
   git remote -v
   ```

2. Open the host's skill picker. Compare the available skills with the [catalog](docs/skills.md). If the plugin is missing, check which marketplace the host uses.

3. For planning and reports, install [ix-board](https://github.com/agent-ix/ix-board) and its companion plugin. Check the executable and your access to Linear.

   ```sh
   ix-board --version
   ix-board --help
   ```

   Read your project with the same account you use for planning. If a credential store denies access, use your team's approved credential source. Keep keys out of reports.

4. For multiple leads, check [ix-relay](https://github.com/agent-ix/ix-relay) from the lead's terminal.

   ```sh
   agent-msg whoami --json
   ```

   Match the reported address to the server, workspace and tab. Resolve a missing binding before assigning work.

5. For review and specification methods, check the companion plugin named by the skill. [dev-tools](https://github.com/agent-ix/dev-tools) supplies review methods. [Quoin](https://github.com/agent-ix/quoin) supplies specification methods.

## Install the role agents

Claude Code gets the `coder`, `coder-hard` and `reviewer` agents from the plugin; nothing else to install.

Codex plugins do not ship agents. Copy the files in `codex-agents/` into the project-scope agents directory, `.codex/agents/`, of the directory your lanes start from.

```sh
mkdir -p .codex/agents
cp <path-to-dev-team>/codex-agents/*.toml .codex/agents/
```

Start a fresh Codex session there and ask it to list its agents. Each agent loads the matching dev-team skill, so the plugin must also be installed.

### Configure a Herdr Codex worker lane

From the dev-team checkout, declare one worker role for a lane on its local Herdr server. Save the definition as a JSON file.

```json
{
  "role": "code_lead",
  "lane": "titan:dev:aidlc-session",
  "program": "AIDLC",
  "hooks": ["board_stop", "herdr_session", "relay"]
}
```

Use `code_lead`, `coder`, or `reviewer`. The `board_stop` grant is required and binds the guard to the declared program, lane, and role. The `herdr_session` grant associates the native session with its pane. The `relay` grant requires `herdr_session` and registers the relay after native association. Each grant may appear once.

The optional `child_dispatch` grant adds paired `spawn_agent` hooks for a `code_lead` with `board_stop`, `herdr_session`, and `relay`. Every generated `code_lead` home sets `tools.experimental_request_user_input.enabled = false`, which disables both native question tools in Codex 0.180.0. The launcher enforces that setting over trusted project configuration on both start and resume. Regenerate an existing lead's configuration in a new role home to apply this setting.

Generate the private Codex home with the declared hooks and current FR-019 role guidance. The home links the host's existing file login and lock. Keep the dev-team checkout and helper binaries available while the lane uses this home.

```sh
scripts/codex-role-lane setup "$role_home" "$role_definition" \
  "$ix_board_bin" "$agent_msg_bin" "$herdr_session_script" "$HOME/.codex"
```

Supply absolute paths for the home and granted helper files. Use `-` for each ungranted helper. To resume a host thread, append the exact `$HOME/.codex/sessions/YYYY/MM/DD/rollout-….jsonl` path to setup. Only that rollout is linked. Generate a new home when moving a lane to a different definition.

### Managed admission

`factory-roles managed-setup` runs the same setup and then records the M25
declaration and the verified home. It needs the assigned lane's verified Relay
identity, the Board and Relay grants, and a pinned `ix-board` that has
`coordinator case-binding-v2`. The declaration on stdin names the program, role,
assignment, case, profile `codex` and the generator revision, which is
`sha256:` followed by the digest of `scripts/codex-role-lane`.

```sh
factory-roles managed-setup "$journal" "$PWD/scripts/codex-role-lane" "$role_definition" \
  "$ix_board_bin" "$agent_msg_bin" "$herdr_session_script" "$HOME/.codex" < declaration.json
```

With the target pane at its shell prompt, launch into its exact Herdr pane ID and give the agent a name. The launcher checks the configured Herdr socket and the lane's workspace and tab labels before starting in the requested checkout. Append the thread UUID to resume the linked thread.

```sh
scripts/codex-role-lane launch "$role_home" "$pane_id" "$agent_name" \
  "$checkout" "$model" "$effort"
```

The launcher sets `IX_BUILD_OWNER` to the exact lane in the role definition for
both new and resumed Codex processes. Child `ix-build` commands inherit that
owner unless an explicit `--owner` is supplied.

For a role with private startup activated, `launch` pins the role PATH and Bash startup in the native Codex shell environment. It runs a local shell action inside the idle Codex pane to verify the exact role link and the executable used by the Stop hook. The check requires a fresh private receipt from the same pane and foreground process, and it checks the native thread against the requested or observed identity. If the check fails, inspect the started pane before retrying. Regenerate a role home whose private startup predates this check.

Setup also generates a private `agent-msg` link for a role with the `relay` grant, using the same supplied Relay executable as its hooks. Launch verifies both native paths through the same shell action. This lets Board tool subprocesses resolve the configured Relay executable. Earlier homes without the Relay pin retain their original startup. Generate a new role home to activate both pins.

On explicit resume of an activated code lead with the `child_dispatch`, `board_stop`, `herdr_session` and `relay` grants, `launch` checks for an exact stock native attachment. If none exists, the pinned Board prepares the same native shell probe to attest the resumed process. Launch reads back the verified Board receipt before proceeding. This check makes no model request. The ordinary watcher handles Relay enrollment. The controlled build-restart check separately verifies the original scoped wait and the fresh Relay work binding for the replacement process. If the proof fails or the pane has a conflicting stock identity, inspect the resumed pane before retrying.

The command returns after detecting and naming the intended Codex process. Review and approve the generated commands if the dedicated home prompts for hook trust. Launch defaults to the `workspace-write` sandbox and `on-request` approvals. Set `CODEX_ROLE_SANDBOX_MODE` and `CODEX_ROLE_APPROVAL_POLICY` to the lane's approved settings when they differ.

Set `CODEX_ROLE_BOARD_CACHE_PATH` to an existing absolute board cache file when the Stop guard uses a nondefault cache.

#### Run the native Stop regression

From a Herdr pane, run this opt-in integration check with stock Codex, the installed
Herdr Codex integration, ix-board with role-state Stop, agent-msg, Redis and a
current private tracker cache. Use an existing ticket you can read.

```sh
python3 tests/native_codex_role_stop.py --board "$ix_board_bin" \
  --board-cache "$board_cache" --ticket "$ticket" --scripted-model
```

The check launches the generated code-lead home on a disposable Herdr session.
It scopes the ticket and records an operator pause on a temporary local Redis
socket. It leaves the tracker ticket and the shared relay untouched. A pass
requires two native Stop continuations in one Codex turn, then a completed
Codex turn backed by the accepted blocked disposition in the ix-board journal.
Scripted input sends exact assistant responses over loopback with synthetic
credentials. The native Codex rollout provides the refusal evidence.
Use `--model "$model"` in place of `--scripted-model` to probe a real model
through the linked host login. That run depends on the model following the
exact response sequence.

## Department monitoring

For a retrospective, run the help command in the same terminal.

```sh
ix-board retro --help
```

Check for `snapshot`, `delta` and `backfill`. Follow the [retrospective configuration guide](https://github.com/agent-ix/ix-board/blob/main/docs/retro.md) for project selection, repositories and thresholds. Keep the configuration and reports outside the repository. Use the same team and projects for collection and assessment.

## Result

The host lists the requested skill. The role can read its required sources. Report any missing command, credential or evidence source separately.

## Community help

For a reproducible plugin defect, share the skill name, plugin version, agent host, expected result and actual error in the [Agent IX Discord](https://discord.gg/k8DVhuYBR2). Remove credentials and private data. Agents need permission before posting on anyone's behalf.
