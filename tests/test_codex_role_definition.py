"""Tests for declarative Codex worker lane generation."""

import json
import os
import shutil
import subprocess
import tempfile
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

if __name__ == "__main__":
    unittest.main()
