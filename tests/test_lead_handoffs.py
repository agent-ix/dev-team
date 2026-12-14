"""Check the assignment and review examples that role authors actually copy."""

import json
import re
import shlex
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def skill(name):
    return (ROOT / "skills" / name / "SKILL.md").read_text()


class LeadHandoffs(unittest.TestCase):
    def test_one_dispatch_order(self):
        handoff = skill("handoff")
        self.assertIn("ORDER SOURCE: ix-board scope show --lane", handoff)
        actions = re.findall(r"^NEXT: (.+)$", handoff, re.MULTILINE)
        self.assertGreaterEqual(len(actions), 2)
        for action in actions:
            self.assertIn("current lane scope", action)
            self.assertNotRegex(action, r"[A-Z]+-\d+")
        self.assertIn("ix-board scope show --lane", skill("code-lead"))
        self.assertIn("ix-board fleet assign", skill("fleet-orchestrator"))
        for description in re.findall(r'--description "([^"]+)"', skill("program-setup")):
            self.assertNotRegex(description, r"[A-Z]+-\d+")

    def test_request_binding_examples(self):
        lines = re.findall(r"^ix-board program lane bind .+$", skill("program-setup"), re.M)
        commands = [shlex.split(line) for line in lines]
        roles = {args[args.index("--role") + 1]: args for args in commands}
        for role in ("reviewer", "integrator"):
            for field in ("--domain", "--ticket", "--request", "--scope-set-at-ms"):
                self.assertIn(field, roles[role])
        queue = roles["integrator"]
        self.assertEqual(queue[queue.index("--request") + 1], "train-queue")
        self.assertNotIn("--pr", queue)
        self.assertIn("--pr", roles["reviewer"])

    def test_review_examples_link_verdict_to_pr(self):
        # FR-017-AC-7. Both examples are comments, never separate notifications.
        examples = re.findall(
            r"^<!-- (reviewer(?:-dispositions)?) repo=example-org/example-repo (.+?) -->\n+([^\n]+)",
            skill("reviewer"),
            re.MULTILINE,
        )
        self.assertEqual({kind for kind, _, _ in examples}, {"reviewer", "reviewer-dispositions"})
        for kind, fields, heading in examples:
            self.assertIn("id=SR-014 ", fields)
            self.assertIn("head=<full-commit-hash>", fields)
            if kind == "reviewer":
                self.assertIn("pr=example-repo#42", fields)
                self.assertEqual(heading, "**SR-014 · #42 · FAIL**")
            else:
                self.assertIn("mergeable=yes", fields)
                self.assertEqual(heading, "**SR-014 · #42 · PASS**")

    def test_host_versions_agree(self):
        def version(file):
            return json.loads((ROOT / file).read_text())["version"]

        marketplace = json.loads((ROOT / ".claude-plugin/marketplace.json").read_text())
        dev_team = next(item for item in marketplace["plugins"] if item["name"] == "dev-team")
        for path in ("plugin.json", ".claude-plugin/plugin.json", ".codex-plugin/plugin.json"):
            self.assertEqual(version(path), dev_team["version"])
