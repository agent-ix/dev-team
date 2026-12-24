IX_BOARD ?= ix-board

.PHONY: check-skills

# Fails on any ix-board or agent-msg subcommand or flag a skill cites that the
# installed tools do not have, and unless every role has a Claude and a Codex
# wrapper naming the same skill. Required before every release.
check-skills:
	$(IX_BOARD) skills check skills/
	python3 -m unittest tests.test_role_agents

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

.PHONY: test

# Every test module under tests/ (pytest runs the unittest ones too). Needs pytest, and Python 3.11 or newer for TOML.
test:
	$(PYTHON) -m pytest tests
