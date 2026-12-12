# Contributing to dev-team

Edit the shared skill once for all hosts. Start with the [fleet coordination model](spec/fleet-coordination-model.md) for the role boundaries and the [monitoring contract](spec/department-monitoring.md) for evidence.

## Role changes

Keep each [role specification](spec/roles/), its [rubric](spec/rubrics/) and its [skill](skills/) consistent. When a grading rule changes, update rubric versions and the evaluation references together. Run the examples against the commands your readers have installed.

Run the skill check from a clone with `ix-board` and `agent-msg` on the search path.

```sh
make check-skills
```

The check covers subcommands and flags. Confirm each command's effect separately before publishing instructions.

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

Update the plugin version in `plugin.json`, `.claude-plugin/plugin.json`, `.claude-plugin/marketplace.json` and `.codex-plugin/plugin.json`. Update changed skill versions in [the catalog](skills/index.json). Require zero findings from the skill check.

Claude Code loads its own manifest. Codex and Copilot use the portable root manifest. The Codex manifest also supports older loaders. OpenCode reads the catalog.

The [Agent IX marketplace](https://github.com/agent-ix/agent-plugins) pins reviewed plugin versions. Preserve [historical gate telemetry](skills/code-lead/references/gate-log.md) for retrospective comparisons.
