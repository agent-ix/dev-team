---
type: how-to
---
# Contributing to dev-team

To change a role for all hosts, edit its shared skill and verify the instructions against the installed tools.

## Before you start

Read the [fleet coordination model](spec/fleet-coordination-model.md) for the role boundaries and the [monitoring contract](spec/department-monitoring.md) for evidence.

## Role changes

1. Open a terminal at the root of your clone with `ix-board` and `agent-msg` on the search path.
2. Align the [role specification](spec/roles/), its [rubric](spec/rubrics/) and its [skill](skills/). When a grading rule changes, update rubric versions and the evaluation references together.
3. Run the examples against the commands your readers have installed.
4. Check the subcommands and flags from the same terminal, and validate the role specifications and rubrics.

```sh
make check-skills
make check-role-specs
```

Confirm each command's effect separately before publishing instructions.

## Diagrams

The figures use the primary [ix-diagrams](https://github.com/agent-ix/ix-diagrams) definitions format. Install the renderer with access to the private repository.

```sh
CARGO_NET_GIT_FETCH_WITH_CLI=true cargo install --locked --git https://github.com/agent-ix/ix-diagrams --rev c87252b5dc9fe0e276e3b4462218a0ac9d46ef6d ix-diagrams --bin ixd
```

Edit [figures.json](docs/images/figures.json) and regenerate both themes from the repository root.

```sh
make figures
make figures-check
```

Check the light and dark images at desktop and phone widths. Keep each image's alternate text identical to its label. Commit the definitions, generated images and manifest together.

## Release

Update the plugin version in `plugin.json`, `.claude-plugin/plugin.json`, `.claude-plugin/marketplace.json` and `.codex-plugin/plugin.json`. Update changed skill versions in [the catalog](skills/index.json). Run `make check-release-skills KB_LIFECYCLE_ROOT=<approved-policy-checkout>`. This checks the published guides against the lifecycle and role records selected for the release before running the skill and harness checks.

Claude Code loads its own manifest. Codex and Copilot use the portable root manifest. The Codex manifest also supports older loaders. OpenCode reads the catalog.

The [Agent IX marketplace](https://github.com/agent-ix/agent-plugins) pins reviewed plugin versions. Preserve [historical gate telemetry](skills/code-lead/references/gate-log.md) for retrospective comparisons.

## Result

The skill check reports zero findings. The figure check confirms that both themes match the definitions.
