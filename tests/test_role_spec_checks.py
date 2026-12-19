"""Dev-team's own role-spec checks (FR-006), over rows as `quire extract` emits them."""

import importlib.util
import os
import shutil
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
_spec = importlib.util.spec_from_file_location(
    "check_role_specs", ROOT / "scripts" / "check_role_specs.py"
)
checks = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(checks)


def metric(**over):
    row = {
        "id": "MIND-M01",
        "name": "Missed idle minutes",
        "source": "dev-team:ledger",
        "query": "ledger.missed_idle_minutes",
        "unit": "minutes/day",
        "target": "30",
        "direction": "lower",
    }
    row.update(over)
    return "\t".join(row[c] for c in checks.METRIC)


def evaluation(**over):
    row = {
        "id": "MIND-R01-E1",
        "rule": "MIND-R01",
        "source": "dev-team:ledger",
        "trigger": "ledger.investigate_lane_actions",
        "method": "deterministic",
        "ref": "ledger.investigate_lane_unexecuted_ticks",
        "reviewer": "evaluator",
        "comparator": "=",
        "value": "0",
        "unit": "ticks",
        "cadence": "dev-team:tick",
    }
    row.update(over)
    return "\t".join(row[c] for c in checks.EVALUATION)


JUDGEMENT = dict(
    id="MIND-R01-E2",
    source="dev-team:transcript",
    method="judgement",
    ref="rubric-minder@18#failed-probe",
    reviewer="director",
    comparator=">=",
    value="2",
    unit="score",
    cadence="daily",
)


def run(metrics=None, evaluations=None):
    record = {
        "metrics": metrics if metrics is not None else [metric()],
        "evaluations": evaluations if evaluations is not None else [evaluation()],
    }
    return checks.check_role_record(record)


class RoleSpecChecks(unittest.TestCase):
    def assertError(self, result, fragment):
        errors, _ = result
        self.assertTrue(any(fragment in e for e in errors), errors)

    def test_a_dev_team_role_passes(self):
        """FR-006-AC-1: dev-team values pass its own checks."""
        cadences = ["dev-team:tick", "dev-team:session-end", "PT3H", "daily", "weekly"]
        evals = [evaluation(id=f"MIND-R01-E{i}", cadence=c) for i, c in enumerate(cadences, 1)]
        evals.append(evaluation(**JUDGEMENT))
        self.assertEqual(run(evaluations=evals), ([], []))

    def test_a_source_or_cadence_outside_the_closed_lists_fails(self):
        """FR-006-AC-2: the dev team's evidence sources and cadences are closed."""
        self.assertError(run(evaluations=[evaluation(source="document")]), "evidence source")
        self.assertError(run(evaluations=[evaluation(source="ledger")]), "evidence source")
        self.assertError(run(metrics=[metric(source="dev-team:slack")]), "evidence source")
        self.assertError(run(evaluations=[evaluation(cadence="monthly")]), "cadence")
        self.assertError(run(evaluations=[evaluation(cadence="tick")]), "cadence")

    def test_a_missing_trigger_target_or_query_fails(self):
        """FR-006-AC-3: dev-team evaluations need a trigger, metrics a query and target."""
        self.assertError(run(evaluations=[evaluation(trigger="")]), "no trigger")
        self.assertError(run(metrics=[metric(query="")]), "no query")
        self.assertError(run(metrics=[metric(target="")]), "no target")

    def test_judgement_every_tick_fails_and_all_judgement_warns(self):
        """FR-006-AC-4: no judgement each tick; an all-judgement rule is a warning."""
        tick = dict(JUDGEMENT, cadence="dev-team:tick")
        self.assertError(run(evaluations=[evaluation(**tick)]), "every tick")
        errors, warnings = run(evaluations=[evaluation(**JUDGEMENT)])
        self.assertEqual(errors, [])
        self.assertEqual(warnings, ["MIND-R01: every evaluation is judgement"])

    def test_the_reviewer_must_fit_the_method(self):
        """FR-006-AC-9: evaluator grades deterministic rows; director or team-retro judgement."""
        self.assertError(run(evaluations=[evaluation(reviewer="director")]), "reviewer")
        wrong = dict(JUDGEMENT, reviewer="evaluator")
        self.assertError(run(evaluations=[evaluation(**wrong)]), "reviewer")
        for who in ("director", "team-retro"):
            ok = dict(JUDGEMENT, reviewer=who)
            self.assertEqual(run(evaluations=[evaluation(**ok)])[0], [])

    def test_a_metric_query_reused_by_an_evaluation_fails(self):
        """FR-006-AC-10: a metric query equal to an evaluation query names both ids."""
        reused = evaluation(ref="ledger.missed_idle_minutes")
        errors, _ = run(evaluations=[reused])
        self.assertTrue(any("MIND-M01" in e and "MIND-R01-E1" in e for e in errors), errors)
        trigger_only = evaluation(trigger="ledger.missed_idle_minutes")
        self.assertEqual(run(evaluations=[trigger_only])[0], [])


class Placement(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)

    def write(self, rel, kind, ident):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f"---\nid: {ident}\ntype: {kind}\n---\n# x\n")

    def test_role_specs_and_rubrics_live_in_their_folders(self):
        """FR-006: role specs in spec/roles/, rubrics in spec/rubrics/ with a rubric- id."""
        self.write("spec/roles/minder.md", "RoleSpec", "MIND")
        self.write("spec/rubrics/rubric-minder.md", "Rubric", "rubric-minder")
        self.assertEqual(checks.check_placement(self.root), [])
        self.write("docs/minder.md", "RoleSpec", "MIND")
        self.write("spec/roles/rubric-x.md", "Rubric", "rubric-x")
        self.write("spec/rubrics/minder-quality.md", "Rubric", "minder-quality")
        errors = checks.check_placement(self.root)
        self.assertEqual(len(errors), 3, errors)


@unittest.skipUnless(
    os.environ.get("SPEC_ARTIFACTS_PROCESS_MODULE"),
    "set SPEC_ARTIFACTS_PROCESS_MODULE (and QUIRE) to run against this repository",
)
class ThisRepository(unittest.TestCase):
    def test_every_role_spec_passes(self):
        """FR-006-AC-1: this repository's role specs pass under quire extract."""
        argv = [
            "--quire",
            os.environ.get("QUIRE", "quire"),
            "--module",
            os.environ["SPEC_ARTIFACTS_PROCESS_MODULE"],
            str(ROOT),
        ]
        self.assertEqual(checks.main(argv), 0)


if __name__ == "__main__":
    unittest.main()
