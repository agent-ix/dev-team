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

if __name__ == "__main__":
    unittest.main()
