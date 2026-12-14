"""Every role agent has a Claude and a Codex wrapper naming the same skill."""

import json
import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROLE_SKILL = {"reviewer": "reviewer", "coder": "coder", "coder-hard": "coder"}
ROLES = list(ROLE_SKILL)


def claude_skills(role):
    text = (ROOT / "agents" / f"{role}.md").read_text()
    front = re.match(r"---\n(.*?)\n---\n", text, re.S).group(1)
    self_name = re.search(r"^name: (.+)$", front, re.M).group(1).strip()
    block = re.search(r"^skills:\n((?:  - .+\n?)+)", front + "\n", re.M)
    skills = re.findall(r"- (\S+)", block.group(1)) if block else []
    return self_name, skills


def codex_agent(role):
    return tomllib.loads((ROOT / "codex-agents" / f"{role}.toml").read_text())


class RoleAgents(unittest.TestCase):
    def test_agent_dirs_hold_exactly_the_roles(self):
        self.assertEqual(sorted(p.stem for p in (ROOT / "agents").glob("*.md")), sorted(ROLES))
        self.assertEqual(
            sorted(p.stem for p in (ROOT / "codex-agents").glob("*.toml")), sorted(ROLES)
        )

    def test_wrappers_name_the_same_existing_skill(self):
        index = json.loads((ROOT / "skills" / "index.json").read_text())
        known = {s["name"] for s in index["skills"]}
        for role in ROLES:
            name, skills = claude_skills(role)
            codex = codex_agent(role)
            self.assertEqual(name, role)
            self.assertEqual(codex["name"], role)
            self.assertEqual(len(skills), 1, role)
            self.assertIn(skills[0], known, role)
            self.assertEqual(skills[0], ROLE_SKILL[role], role)
            self.assertIn(
                f"dev-team {skills[0]} skill", codex["developer_instructions"], role
            )
            for key in ("description", "model", "model_reasoning_effort"):
                self.assertTrue(codex.get(key), f"{role}: {key}")

    def test_reviewer_cannot_edit(self):
        text = (ROOT / "agents" / "reviewer.md").read_text()
        for tool in ("Edit", "Write", "NotebookEdit"):
            self.assertRegex(text, rf"disallowedTools:.*\b{tool}\b")


if __name__ == "__main__":
    unittest.main()
