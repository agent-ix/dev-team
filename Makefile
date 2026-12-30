IX_BOARD ?= ix-board
KB_LIFECYCLE_ROOT ?= ../kb

.PHONY: check-skills check-lifecycle-skills check-release-skills

# Fails on any ix-board or agent-msg subcommand or flag a skill cites that the
# installed tools do not have, and unless every role has a Claude and a Codex
# wrapper naming the same skill.
check-skills:
	$(IX_BOARD) skills check skills/
	python3 -m unittest tests.test_role_agents

check-lifecycle-skills:
	$(PYTHON) "$(KB_LIFECYCLE_ROOT)/scripts/export_lifecycle_execution.py" --check --role-specs spec/roles --skills skills/code-lead/references/factory

check-release-skills: check-lifecycle-skills check-skills

IXD ?= ixd

.PHONY: figures figures-check
figures:
	$(IXD) build docs/images/figures.json --out docs/images

figures-check:
	$(IXD) build docs/images/figures.json --out docs/images --check

QUIRE ?= quire
SPEC_ARTIFACTS_PROCESS_MODULE ?= $(HOME)/.ix/filament/modules/spec-artifacts-process

.PHONY: check-role-specs

# Dev-team's own role-spec checks (FR-006) on top of the general RoleSpec and
# Rubric types: closed evidence-source and cadence lists, the reviewer each
# method allows, required triggers, targets and queries, distinct metric and
# evaluation queries, and the spec/roles/ and spec/rubrics/ folders.
check-role-specs:
	$(QUIRE) validate --module $(SPEC_ARTIFACTS_PROCESS_MODULE) spec/roles/*.md spec/rubrics/*.md
	python3 scripts/check_role_specs.py --quire $(QUIRE) --module $(SPEC_ARTIFACTS_PROCESS_MODULE) .
	SPEC_ARTIFACTS_PROCESS_MODULE=$(SPEC_ARTIFACTS_PROCESS_MODULE) QUIRE=$(QUIRE) python3 -m unittest tests.test_role_spec_checks

PYTHON ?= python3
# An already admitted job can clear this prefix and run the same fixture in its lease.
IX_BUILD_RUN ?= ix-build run --class point --units 4 --memory 8GB --
RUSTC ?= rustc
CODEX_ROLE_RUNTIME_FLAGS ?= --setup-only

.PHONY: check-codex-role-runtime test

check-codex-role-runtime:
	$(IX_BUILD_RUN) sh -eu -c '\
		tmp=$$(mktemp -d "$${TMPDIR:-/tmp}/dev-team-role.XXXXXXXX"); \
		trap '"'"'rm -rf "$$tmp"'"'"' 0; \
		mkdir "$$tmp/fixture"; \
		rustc=$$1; repo=$$2; shift 2; \
		"$$rustc" --edition 2021 "$$repo/tests/codex_role_runtime.rs" -o "$$tmp/runtime-check"; \
		"$$tmp/runtime-check" "$$repo/scripts/codex-role-lane" "$$tmp/fixture" "$$@"' \
		sh "$(RUSTC)" "$(CURDIR)" $(CODEX_ROLE_RUNTIME_FLAGS)

# Every pytest and unittest module under tests/, plus the Rust role setup fixture.
test: check-codex-role-runtime
	$(PYTHON) -m pytest tests
