"""Tests for declarative Codex worker lane generation."""

import json
import os
import shlex
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[1]
GENERATOR = REPO / "scripts/codex-role-lane"
LANE = "titan:dev:worker"
PROGRAM = "AIDLC"


@unittest.skipUnless(shutil.which("jq"), "Codex lane setup requires jq")
class CodexRoleDefinition(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.host = self.root / "host"
        self.host.mkdir()
        (self.host / "auth.json").write_text("{}\n")
        (self.host / "auth.lock").touch()
        self.definition = self.root / "role.json"
        self.home = self.root / "dedicated home"
        self.binaries = self.root / "bin"
        self.binaries.mkdir()
        self.env = os.environ.copy()
        self.env.pop("BASH_ENV", None)
        self.env["PATH"] = f"{self.binaries}:{self.env['PATH']}"
        self.env["HOME"] = str(self.host)
        self.make_helper(
            "herdr",
            """test "$*" = "status server --json" || exit 1
printf '%s\\n' '{"running":true,"compatible":true,"socket":"/fixture/herdr.sock"}'
""",
        )
        self.board = self.make_helper("board worker")
        self.relay = self.make_helper("agent-msg")
        self.herdr_hook = self.make_helper("herdr session")

    def make_helper(self, name, commands="exit 0\n"):
        path = self.binaries / name
        path.write_text("#!/bin/sh\n" + commands)
        path.chmod(0o700)
        return str(path)

    def define(self, role, grants):
        definition = {"role": role, "program": PROGRAM, "lane": LANE, "hooks": grants}
        self.definition.write_text(json.dumps(definition))
        return definition

    def generate(self, relay="-", herdr_hook="-", home=None, board=None):
        return subprocess.run(
            [
                GENERATOR,
                "setup",
                home or self.home,
                self.definition,
                board or self.board,
                relay,
                herdr_hook,
                self.host,
            ],
            env=self.env,
            capture_output=True,
            text=True,
            timeout=5,
        )

    @pytest.mark.trace("FR-019-AC-7")
    def test_declared_identity_and_grants_generate_current_role_config(self):
        cases = (
            (
                "code_lead",
                "code-lead",
                ["relay", "board_stop", "herdr_session"],
                self.relay,
                self.herdr_hook,
                {"SessionStart", "UserPromptSubmit", "PostToolUse", "Stop"},
                2,
            ),
            (
                "coder",
                "coder",
                ["board_stop", "herdr_session"],
                "-",
                self.herdr_hook,
                {"SessionStart", "Stop"},
                1,
            ),
            ("reviewer", "reviewer", ["board_stop"], "-", "-", {"Stop"}, 1),
        )
        for role, skill, grants, relay, herdr_hook, events, stop_handlers in cases:
            with self.subTest(role=role):
                home = self.root / role
                self.define(role, grants)
                setup = self.generate(relay, herdr_hook, home)
                self.assertEqual(setup.returncode, 0, setup.stderr)
                self.assertEqual((home / "sessions").stat().st_mode & 0o777, 0o700)
                self.assertEqual((home / "auth.json").readlink(), self.host / "auth.json")
                config = tomllib.loads((home / "config.toml").read_text())
                guidance = config["developer_instructions"]
                self.assertIn(str(REPO / f"skills/{skill}/SKILL.md"), guidance)
                self.assertIn("FR-019-role-turn-state-machine.md", guidance)
                self.assertIn("ROLE_STATE", guidance)
                hooks = json.loads((home / "hooks.json").read_text())["hooks"]
                self.assertEqual(set(hooks), events)
                stop = hooks["Stop"][0]["hooks"]
                self.assertEqual(len(stop), stop_handlers)
                self.assertEqual(
                    shlex.split(stop[-1]["command"]),
                    [
                        self.board, "lead", "stop", "--program", PROGRAM, "--lane", LANE,
                        "--enforce", "--require-halt", "--role-state", role,
                    ],
                )
                if "relay" in grants:
                    self.assertEqual(shlex.split(stop[0]["command"]), [self.relay, "hook", "codex"])
                    session_start = hooks["SessionStart"][0]["hooks"]
                    self.assertEqual(len(session_start), 1)
                    self.assertEqual(
                        shlex.split(session_start[0]["command"]),
                        ["bash", str(GENERATOR), "session-start", self.herdr_hook, self.relay],
                    )

    @pytest.mark.trace("FR-019-AC-7")
    def test_invalid_definitions_never_create_a_home(self):
        valid = self.define("reviewer", ["board_stop"])
        cases = (
            json.dumps({**valid, "extra": "arbitrary command"}),
            json.dumps({**valid, "role": "coordinator"}),
            json.dumps({**valid, "lane": "missing:segment"}),
            json.dumps({**valid, "program": "AIDLC\n"}),
            json.dumps({**valid, "hooks": []}),
            json.dumps({**valid, "hooks": ["board_stop", "board"]}),
            json.dumps({**valid, "hooks": ["board_stop", "board_stop"]}),
            json.dumps({**valid, "hooks": ["board_stop", "relay"]}),
            json.dumps(valid) + json.dumps(valid),
            json.dumps(valid)[:-1] + ', "role":"coder"}',
            json.dumps(valid)[:-1] + ', "hooks":["board_stop"]}',
        )
        for contents in cases:
            with self.subTest(definition=contents):
                self.definition.write_text(contents)
                setup = self.generate()
                self.assertNotEqual(setup.returncode, 0)
                self.assertIn("Invalid role definition", setup.stderr)
                self.assertFalse(self.home.exists())

    @pytest.mark.trace("FR-019-AC-7")
    def test_setup_refuses_a_role_bin_symlink(self):
        outside = self.root / "outside"
        outside.mkdir()
        self.home.mkdir()
        (self.home / ".role-bin").symlink_to(outside, target_is_directory=True)
        self.define("reviewer", ["board_stop"])
        setup = self.generate()
        self.assertNotEqual(setup.returncode, 0)
        self.assertIn("role-private directory", setup.stderr)
        self.assertEqual(list(outside.iterdir()), [])

    @pytest.mark.trace("FR-019-AC-7")
    def test_setup_refuses_a_sessions_symlink_before_chmod(self):
        outside = self.root / "outside-sessions"
        outside.mkdir()
        outside.chmod(0o775)
        self.home.mkdir()
        (self.home / "sessions").symlink_to(outside, target_is_directory=True)
        self.define("reviewer", ["board_stop"])
        setup = self.generate()
        self.assertNotEqual(setup.returncode, 0)
        self.assertIn("sessions directory", setup.stderr)
        self.assertEqual(outside.stat().st_mode & 0o777, 0o775)
        self.assertEqual(list(outside.iterdir()), [])

    @pytest.mark.trace("FR-019-AC-7")
    def test_regeneration_is_idempotent_and_grant_changes_do_not_edit_hooks(self):
        host_hooks = self.host / "hooks.json"
        host_hooks.write_text('{"hooks":{} }\n')
        self.define("code_lead", ["board_stop", "relay", "herdr_session"])
        setup = self.generate(self.relay, self.herdr_hook)
        self.assertEqual(setup.returncode, 0, setup.stderr)
        hooks = self.home / "hooks.json"
        installed = hooks.read_bytes()
        self.define("code_lead", ["herdr_session", "board_stop", "relay"])
        setup = self.generate(self.relay, self.herdr_hook)
        self.assertEqual(setup.returncode, 0, setup.stderr)
        self.assertEqual(hooks.read_bytes(), installed)
        self.define("code_lead", ["board_stop"])
        setup = self.generate()
        self.assertNotEqual(setup.returncode, 0)
        self.assertIn("Role configuration differs", setup.stderr)
        self.assertEqual(hooks.read_bytes(), installed)
        self.assertEqual(host_hooks.read_text(), '{"hooks":{} }\n')

    @pytest.mark.trace("FR-019-AC-7")
    def test_launch_sets_exact_lane_owner_for_start_and_resume_child_environment(self):
        self.define("reviewer", ["board_stop"])
        setup = self.generate()
        self.assertEqual(setup.returncode, 0, setup.stderr)

        state = self.root / "herdr-running"
        env_capture = self.root / "codex-env.txt"
        argv_capture = self.root / "codex-argv.bin"
        shell_capture = self.root / "codex-shell-board.txt"
        checkout = self.root / "checkout with spaces"
        checkout.mkdir()
        model = "model with spaces"
        thread = "01a2c000-1234-5678-9abc-0123456789ab"
        launch_env = self.env.copy()
        self.make_helper("ix-board", "exit 0\n")
        inherited_bash_env = self.root / "host-bash-env"
        inherited_marker = self.root / "host-bash-env-sourced"
        inherited_bash_env.write_text(
            f'''printf 'sourced\\n' >> {shlex.quote(str(inherited_marker))}
PATH={shlex.quote(str(self.binaries))}:${{PATH}}
export PATH
ix-board() {{ :; }}
shopt -s expand_aliases
alias ix-board='echo wrong-board'
'''
        )
        launch_env.update(
            {
                "IX_BUILD_OWNER": "host-fallback-must-not-win",
                "ROLE_LAUNCH_STATE": str(state),
                "ROLE_ENV_CAPTURE": str(env_capture),
                "ROLE_ARGV_CAPTURE": str(argv_capture),
                "ROLE_SHELL_CAPTURE": str(shell_capture),
                "BASH_ENV": str(inherited_bash_env),
                "ROLE_TEST_CWD": str(checkout),
                "ROLE_TEST_MODEL": model,
                "ROLE_TEST_THREAD": "",
            }
        )

        herdr = r'''set -eu
case "${1:-} ${2:-}" in
  "status server") printf '%s\n' '{"running":true,"compatible":true,"socket":"/fixture/herdr.sock"}' ;;
  "api snapshot") printf '%s\n' '{"result":{"snapshot":{"panes":[{"pane_id":"w1:p1","workspace_id":"ws-1","tab_id":"tab-1"}],"workspaces":[{"workspace_id":"ws-1","label":"dev"}],"tabs":[{"tab_id":"tab-1","workspace_id":"ws-1","label":"worker"}]}}}' ;;
  "agent list") printf '%s\n' '{"result":{"agents":[]}}' ;;
  "agent get") printf '%s\n' '{"result":{"agent":{"pane_id":"w1:p1","agent":"codex"}}}' ;;
  "agent rename") exit 0 ;;
  "pane process-info")
    if [ -e "$ROLE_LAUNCH_STATE" ]; then
      printf '{"result":{"process_info":{"pane_id":"w1:p1","shell_pid":1,"foreground_processes":[{"pid":2,"name":"codex","cwd":"%s","argv":["codex","--no-daemon","%s","%s"]}]}}}\n' "$ROLE_TEST_CWD" "$ROLE_TEST_MODEL" "$ROLE_TEST_THREAD"
    else
      printf '%s\n' '{"result":{"process_info":{"pane_id":"w1:p1","shell_pid":1,"foreground_processes":[{"pid":1,"name":"bash"}]}}}'
    fi ;;
  "pane run") touch "$ROLE_LAUNCH_STATE"; bash -c "$4" ;;
  *) printf 'unexpected fake Herdr command: %s\n' "$*" >&2; exit 99 ;;
esac
'''
        self.make_helper("herdr", herdr)
        self.make_helper(
            "codex",
                '''printf "%s\\n%s\\n%s\\n%s\\n" "$IX_BUILD_OWNER" "$CODEX_HOME" "${BASH_ENV:-}" "${CODEX_ROLE_INHERITED_BASH_ENV:-}" > "$ROLE_ENV_CAPTURE"
printf "%s\\0" "$@" > "$ROLE_ARGV_CAPTURE"
bash -c 'board=$(command -v ix-board); printf "%s\\n" "$board"; readlink "$board"' >> "$ROLE_SHELL_CAPTURE"
bash -lc 'board=$(command -v ix-board); printf "%s\\n" "$board"; readlink "$board"' >> "$ROLE_SHELL_CAPTURE"
''',
        )

        for resume_thread in (None, thread):
            state.unlink(missing_ok=True)
            argv_capture.unlink(missing_ok=True)
            env_capture.unlink(missing_ok=True)
            shell_capture.unlink(missing_ok=True)
            launch_env["ROLE_TEST_THREAD"] = resume_thread or ""
            command = [
                str(GENERATOR),
                "launch",
                str(self.home),
                "w1:p1",
                "role-agent",
                str(checkout),
                model,
                "high",
            ]
            if resume_thread:
                command.append(resume_thread)
            launched = subprocess.run(
                command,
                env=launch_env,
                capture_output=True,
                text=True,
                timeout=5,
            )
            self.assertEqual(launched.returncode, 0, launched.stderr)
            self.assertEqual(
                env_capture.read_text().splitlines(),
                    [LANE, str(self.home), str(self.home / ".role-bin/codex-bash-env"), str(inherited_bash_env)],
            )
            self.assertEqual(
                shell_capture.read_text().splitlines(),
                [str(self.home / ".role-bin/ix-board"), self.board] * 2,
            )
            self.assertEqual((self.home / ".role-bin/ix-board").readlink(), Path(self.board))
            argv = argv_capture.read_bytes().split(b"\0")[:-1]
            self.assertIn(model.encode(), argv)
            self.assertEqual(argv.count(model.encode()), 1)
            self.assertEqual(b"resume" in argv, resume_thread is not None)
            if resume_thread:
                self.assertIn(resume_thread.encode(), argv)

        self.assertEqual(len(inherited_marker.read_text().splitlines()), 8)

        # A role home created before the private startup file existed must
        # retain its inherited startup until setup is run again.
        shutil.rmtree(self.home / ".role-bin")
        legacy_bash_env = self.home / ".bash_env"
        legacy_bash_env.write_text("# preserved legacy startup\n")
        board_b = self.make_helper("board B")
        attempted_upgrade = self.generate(board=board_b)
        self.assertNotEqual(attempted_upgrade.returncode, 0)
        self.assertIn("Role configuration differs", attempted_upgrade.stderr)
        self.assertEqual(legacy_bash_env.read_text(), "# preserved legacy startup\n")
        self.assertFalse((self.home / ".role-bin").exists())
        inherited_bash_env.write_text(
            f"PATH={shlex.quote(str(self.binaries))}:${{PATH}}\nexport PATH\n"
        )
        (self.binaries / "ix-board").unlink()
        (self.binaries / "ix-board").symlink_to(self.board)
        state.unlink()
        shell_capture.unlink()
        launch_env["ROLE_TEST_THREAD"] = ""
        launched = subprocess.run(
            [str(GENERATOR), "launch", str(self.home), "w1:p1", "role-agent",
             str(checkout), model, "high"],
            env=launch_env,
            capture_output=True,
            text=True,
            timeout=5,
        )
        self.assertEqual(launched.returncode, 0, launched.stdout + launched.stderr)
        self.assertEqual(
            env_capture.read_text().splitlines(),
            [LANE, str(self.home), str(inherited_bash_env), ""],
        )
        self.assertEqual(
            shell_capture.read_text().splitlines(),
            [str(self.binaries / "ix-board"), self.board] * 2,
        )

        # A second role can explicitly suppress an inherited startup; a
        # symlink alias to its own startup must also avoid recursive sourcing.
        second_home = self.root / "second role"
        self.define("reviewer", ["board_stop"])
        board_b = self.make_helper("board B")
        setup = self.generate(home=second_home, board=board_b)
        self.assertEqual(setup.returncode, 0, setup.stderr)
        state.unlink()
        shell_capture.unlink()
        launch_env["CODEX_ROLE_INHERITED_BASH_ENV"] = ""
        launched = subprocess.run(
            [str(GENERATOR), "launch", str(second_home), "w1:p1", "role-agent",
             str(checkout), model, "high"],
            env=launch_env,
            capture_output=True,
            text=True,
            timeout=5,
        )
        self.assertEqual(launched.returncode, 0, launched.stdout + launched.stderr)
        self.assertEqual(
            env_capture.read_text().splitlines(),
            [LANE, str(second_home), str(second_home / ".role-bin/codex-bash-env"), ""],
        )
        self.assertEqual(
            shell_capture.read_text().splitlines(),
            [str(second_home / ".role-bin/ix-board"), board_b] * 2,
        )
        marker_count = len(inherited_marker.read_text().splitlines())

        state.unlink()
        shell_capture.unlink()
        startup = second_home / ".role-bin/codex-bash-env"
        startup_alias = self.root / "startup-alias"
        startup_alias.symlink_to(startup)
        launch_env["CODEX_ROLE_INHERITED_BASH_ENV"] = str(startup_alias)
        launched = subprocess.run(
            [str(GENERATOR), "launch", str(second_home), "w1:p1", "role-agent",
             str(checkout), model, "high"],
            env=launch_env,
            capture_output=True,
            text=True,
            timeout=5,
        )
        self.assertEqual(launched.returncode, 0, launched.stdout + launched.stderr)
        self.assertEqual(len(inherited_marker.read_text().splitlines()), marker_count)


if __name__ == "__main__":
    unittest.main()
