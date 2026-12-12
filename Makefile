IX_BOARD ?= ix-board

.PHONY: check-skills

# Fails on any ix-board or agent-msg subcommand or flag a skill cites that the
# installed tools do not have. Required before every release.
check-skills:
	$(IX_BOARD) skills check skills/

IXD ?= ixd

.PHONY: figures figures-check
figures:
	$(IXD) build docs/images/figures.json --out docs/images

figures-check:
	$(IXD) build docs/images/figures.json --out docs/images --check
