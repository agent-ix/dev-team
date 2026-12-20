---
type: readme
---
# dev-team

[![Agent IX Plugins](https://github.com/agent-ix/agent-plugins/raw/refs/heads/main/assets/agent-ix-plugins.svg)](https://github.com/agent-ix/agent-plugins)
[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

dev-team is a plugin that gives coding agents distinct roles in a software project.

You can approve a short list of tickets and let the tools assign work as a lane opens up. A code lead handles implementation and review.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/delivery-dark.svg">
  <img alt="The planner defines the work, the orchestrator assigns it, and the code lead coordinates coding and independent review." src="docs/images/delivery-light.svg">
</picture>

## Getting started

Choose an agent host and a repository you can read. Planning and status reports use Linear and [ix-board](https://github.com/agent-ix/ix-board). Coordinating several leads also requires [ix-relay](https://github.com/agent-ix/ix-relay).

### Install

Run the commands for your host in a terminal.

**Claude Code**

```sh
claude plugin marketplace add agent-ix/agent-plugins
claude plugin install dev-team@agent-ix
```

**Codex**

```sh
codex plugin marketplace add agent-ix/agent-plugins
codex plugin add dev-team@agent-ix
```

**GitHub Copilot CLI**

```sh
copilot plugin install agent-ix/dev-team
```

**OpenCode** uses the [skill catalog](https://raw.githubusercontent.com/agent-ix/dev-team/main/skills/index.json). Add `https://raw.githubusercontent.com/agent-ix/dev-team/main/skills/` to the `skills` array in `opencode.jsonc`.

Start a fresh session so the host loads the skills. [Check your setup](setup.md) if a skill or command is missing.

## Usage

In a repository, ask the [repository auditor](skills/repo-auditor/SKILL.md) a question it can answer by reading files. The auditor checks `origin/main` and cites evidence.

```text
/repo-auditor Which files define the skills in this repository?
```

In dev-team, each skill has a `SKILL.md` file under [skills](skills/). Compare the auditor's answer with the [catalog](skills/index.json).

## Choose a role

Choose the role that owns the next decision.

- **Plan a project.** Ask [team-planner](skills/team-planner/SKILL.md) to define deliverables, dependencies and acceptance criteria.
- **Deliver a change.** Give [code-lead](skills/code-lead/SKILL.md) a bounded assignment. The lead dispatches a coder and an independent reviewer.
- **Keep a program moving.** Run [coordinator](skills/coordinator/SKILL.md) for a program to assign its planned work and act on stalled lanes.
- **Report progress.** Ask [status-report](skills/status-report/SKILL.md) what remains and who owns the next step.

Read the [guides](docs/index.md) to inspect a program or browse the [skill reference](docs/skills.md). The [coordination model](spec/fleet-coordination-model.md) defines roles, scope, events and stop decisions.

## Coordination tools

ix-relay records changes from Claude and Codex. ix-board checks the affected lane against its assignment, open reviews and current worker activity. The minder investigates gaps.

A planner can [approve a fixed queue](docs/how-it-works.md#approved-queues) and authorize individual project starts. The [setup guide](skills/program-setup/SKILL.md#fixed-approvals) explains how to preview each action before enabling it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/evidence-dark.svg">
  <img alt="The minder compares lane activity with tracker and pull request evidence before routing a blocker." src="docs/images/evidence-light.svg">
</picture>

## Building and testing

The plugin loads Markdown directly. From a clone with the [contributor tools](CONTRIBUTING.md) installed, check the skill commands and diagrams.

```sh
make check-skills
make check-role-specs
make figures-check
```

`make check-role-specs` needs `quire` and the spec-artifacts-process module. Point `SPEC_ARTIFACTS_PROCESS_MODULE` at the module directory if it is not in `~/.ix/filament/modules`.

## Contributing

Read the [contribution guide](CONTRIBUTING.md) for role specifications, example checks and releases.

## License

[MIT](LICENSE). See [content rights](CONTENT_RIGHTS.md).
