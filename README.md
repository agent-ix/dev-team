# dev-team

[![Agent IX Plugins](https://github.com/agent-ix/agent-plugins/raw/refs/heads/main/assets/agent-ix-plugins.svg)](https://github.com/agent-ix/agent-plugins)
[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

dev-team is a set of engineering role and monitoring skills for coding agents.

Plan work, run coding and review lanes, and inspect department bottlenecks with
evidence, owners and next actions.

See the [fleet coordination model](docs/fleet-coordination-model.md) for role boundaries, scope, evidence, stop decisions and rollout scenarios.

## Setup

If this plugin is uninitialized or a command fails, follow the [plugin setup guide](setup.md) for its required CLIs, configuration, and local diagnosis.

## Community help

If the setup checks leave a reproducible Agent IX dev-team bug that blocks progress, [join the Agent IX Discord](https://discord.gg/k8DVhuYBR2). Community help is a last resort for Agent IX product bugs, not a help desk for local credentials, machine setup, third party tools, or unrelated projects. See [setup.md](setup.md#community-help) for what to include.

## Skills

| Skill | Action |
| --- | --- |
| `team-planner` | Turn an idea into a structured Linear plan with dependencies and ready tickets. |
| `code-lead` | Run a team's coding lane through specs, coding, review, and merge. |
| `team-minder` | Run the fleet minder loop from `ix-board fleet status`: push next tickets to idle lanes, answer covered dialogs, route defects and escalate on a fixed ladder. |
| `fleet-orchestrator` | Run the fleet orchestrator loop: assign exact ticket chains or Blocks with `ix-board fleet assign`, close coverage gaps and find each host's sustainable lane count. |
| `team-retro` | Measure on a schedule whether a team's work is landing on its gate tickets, score each role, and name the repeating loops. |
| `department-health` | Inspect planning, flow, churn and capacity across selected teams or projects. |
| `coder` | Implement an assigned ticket in its worktree and open the PR. |
| `reviewer` | Run applicable review methods and record findings against a PR and ticket. |
| `feature-request` | Record a new capability request as a buildable Linear ticket. |
| `repo-auditor` | Answer a bounded, read-only repository measurement question with cited evidence. |
| `spec-steward` | Own the spec-gap queue, resolve implementation blockers, and cancel ceremony. |
| `feature-feedback` | Report observed strengths, friction, and gaps after using a feature. |
| `handoff` | Write complete block assignments and lane handoff files with overlap checks and explicit next steps. |
| `feature-check` | Check delivered behavior against each ticket acceptance criterion. |
| `status-report` | Report program progress, blockers, and next actions from Linear evidence. |
| `program-reviewer` | Run a seven-step program review and publish an evidence-backed HTML report. |
| `program-manager` | Start or attach a program team and handle due work through ix-board cadence. |
| `program-setup` | Create a program and set its roles, scope, `lanes` roster, lane scopes, Stop hook, wakeup and retro config, and list where each setting lives. |

`team-planner` and `status-report` use Linear and ix-board for structured project status and blockers. `reviewer` can invoke review methods from `dev-tools` and specification methods from Quoin when installed. `coder` can use `dev-tools:rust-style` for Rust work. Get companion plugins from the [Agent IX marketplace](https://github.com/agent-ix/agent-plugins) and install them as `ix-board@agent-ix`, `dev-tools@agent-ix`, or `quoin@agent-ix` when the corresponding methods are needed. The role skills report unavailable methods rather than inventing results.

`team-retro` runs the `ix-board retro` commands (`snapshot`, `delta`, `backfill`) on a schedule, so it needs an `ix-board` build that includes them (`ix-board retro --help` lists them). It stores its data under `~/.local/state/team-retro` (or `$TEAM_RETRO_HOME`), outside every repository. `code-lead` retains `scripts/team-gate` for historical gate and re-pin telemetry; per-PR merges use targeted checks and one independent review. For the log format, see `skills/code-lead/references/gate-log.md`.

`department-health` reads the same snapshots and deltas for selected scopes.
It shows supported class assessments, trends, evidence and corrective owners.
Check the installed command surface and configuration in the
[setup guide](setup.md); missing metrics remain explicitly unavailable.

The planner accepts a new idea as well as an existing program or lane scope. For a large system it establishes domain boundaries, architecture layers, specifications, tests, and blocker relations before dispatching executable tickets. Its current source workflow came from Agent IX; check your own tracker and governance before applying it elsewhere.

## Install

The repository is one plugin. The same `skills/` tree is used by all four hosts.

| Host | Install |
| --- | --- |
| Claude Code | `claude plugin marketplace add agent-ix/agent-plugins` then `claude plugin install dev-team@agent-ix` |
| Codex | `codex plugin marketplace add agent-ix/agent-plugins` then `codex plugin add dev-team@agent-ix` |
| GitHub Copilot CLI | `copilot plugin install agent-ix/dev-team` |
| OpenCode | Add `"https://raw.githubusercontent.com/agent-ix/dev-team/main/skills/"` to the `skills` array in your `opencode.jsonc`; the URL serves this repository's `skills/index.json` catalog. |

Claude uses `.claude-plugin/plugin.json`, Codex and Copilot use the root portable `plugin.json`, and OpenCode uses the remote skill catalog. The [Agent IX public marketplace](https://github.com/agent-ix/agent-plugins) pins reviewed versions for Claude and Codex. The `.codex-plugin/plugin.json` file supports older Codex plugin loaders. No host-specific copy of a skill is maintained.

## Release

1. Install the `ix-board` and `agent-msg` versions the skills target.
2. Run `make check-skills` (`ix-board skills check skills/`). It fails on any
   `ix-board` or `agent-msg` subcommand or flag a skill cites that the installed
   tools do not have. A release needs 0 findings.
3. Set the same version in `plugin.json`, `.claude-plugin/plugin.json`,
   `.claude-plugin/marketplace.json` and `.codex-plugin/plugin.json`, and the
   version of each changed skill in `skills/index.json`.

## License

MIT. See [LICENSE](LICENSE). See [CONTENT_RIGHTS.md](CONTENT_RIGHTS.md) for source-content rules.
