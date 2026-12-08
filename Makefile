IX_BOARD ?= ix-board

.PHONY: check-skills

# Fails on any ix-board or agent-msg subcommand or flag a skill cites that the
# installed tools do not have. Required before every release.
check-skills:
	$(IX_BOARD) skills check skills/
