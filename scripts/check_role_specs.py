#!/usr/bin/env python3
"""Dev-team's own checks over its role specs and rubrics (FR-006).

The general `RoleSpec` and `Rubric` types in spec-artifacts-process accept any
business's values. This repository narrows them to the dev team's factory:
closed evidence-source and cadence lists, a reviewer fixed by the method, a
required trigger, target and query, distinct metric and evaluation queries,
and fixed folders. The checks read the rows that `quire extract` emits, so no
table parser lives here (FR-007-AC-6).

Usage: check_role_specs.py [--quire QUIRE] --module DIR [ROOT]
Exit 1 on any error; warnings are printed and do not change the exit code.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

NS = "dev-team:"
EVIDENCE_SOURCES = {
    NS + s
    for s in (
        "ledger",
        "relay-receipts",
        "hook-events",
        "linear",
        "github",
        "transcript",
        "ix-board-metric",
    )
}
CADENCES = {NS + "tick", NS + "session-end", "PT3H", "daily", "weekly"}
REVIEWERS = {"deterministic": {"evaluator"}, "judgement": {"director", "team-retro"}}
ROLE_DIR = "spec/roles"
RUBRIC_DIR = "spec/rubrics"
RUBRIC_ID = re.compile(r"^rubric-[a-z0-9]+(-[a-z0-9]+)*$")

METRIC = ("id", "name", "source", "query", "unit", "target", "direction")
EVALUATION = (
    "id",
    "rule",
    "source",
    "trigger",
    "method",
    "ref",
    "reviewer",
    "comparator",
    "value",
    "unit",
    "cadence",
)


def rows(record, table, columns):
    out = []
    for line in record.get(table, []):
        cells = line.split("\t")
        cells += [""] * (len(columns) - len(cells))
        out.append(dict(zip(columns, (c.strip() for c in cells))))
    return out


def check_role_record(record):
    """Return (errors, warnings) for one extracted RoleSpec record."""
    errors, warnings = [], []
    metrics = rows(record, "metrics", METRIC)
    evaluations = rows(record, "evaluations", EVALUATION)

    for m in metrics:
        if m["source"] not in EVIDENCE_SOURCES:
            errors.append(f"{m['id']}: evidence source '{m['source']}' is not a dev-team source")
        if not m["query"]:
            errors.append(f"{m['id']}: metric has no query")
        if not m["target"]:
            errors.append(f"{m['id']}: metric has no target")

    by_rule = {}
    for e in evaluations:
        by_rule.setdefault(e["rule"], []).append(e["method"])
        if e["source"] not in EVIDENCE_SOURCES:
            errors.append(f"{e['id']}: evidence source '{e['source']}' is not a dev-team source")
        if e["cadence"] not in CADENCES:
            errors.append(f"{e['id']}: cadence '{e['cadence']}' is not a dev-team cadence")
        if not e["trigger"]:
            errors.append(f"{e['id']}: evaluation has no trigger")
        allowed = REVIEWERS.get(e["method"], set())
        if e["reviewer"] not in allowed:
            errors.append(
                f"{e['id']}: reviewer '{e['reviewer']}' cannot grade a {e['method']} evaluation"
            )
        if e["method"] == "judgement" and e["cadence"] == NS + "tick":
            errors.append(f"{e['id']}: a judgement evaluation cannot run every tick")

    eval_queries = {e["ref"]: e["id"] for e in evaluations if e["method"] == "deterministic"}
    for m in metrics:
        if m["query"] and m["query"] in eval_queries:
            errors.append(
                f"{m['id']}: metric query '{m['query']}' is also the query of "
                f"{eval_queries[m['query']]}"
            )

    for rule, methods in sorted(by_rule.items()):
        if methods and all(x == "judgement" for x in methods):
            warnings.append(f"{rule}: every evaluation is judgement")
    return errors, warnings


def frontmatter_type(path):
    text = path.read_text(encoding="utf-8")
    match = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not match:
        return None, None
    front = match.group(1)
    kind = re.search(r"^type:\s*(\S+)\s*$", front, re.M)
    ident = re.search(r"^id:\s*(\S+)\s*$", front, re.M)
    return (kind.group(1) if kind else None), (ident.group(1) if ident else None)


def check_placement(root):
    errors = []
    for path in sorted(root.rglob("*.md")):
        rel = path.relative_to(root).as_posix()
        if rel.startswith((".git/", "tests/fixtures/")):
            continue
        kind, ident = frontmatter_type(path)
        if kind == "RoleSpec" and Path(rel).parent.as_posix() != ROLE_DIR:
            errors.append(f"{rel}: a role spec must live in {ROLE_DIR}/")
        if kind == "Rubric":
            if Path(rel).parent.as_posix() != RUBRIC_DIR:
                errors.append(f"{rel}: a rubric must live in {RUBRIC_DIR}/")
            if not ident or not RUBRIC_ID.match(ident):
                errors.append(f"{rel}: rubric id '{ident}' must start with 'rubric-'")
    return errors


def extract(quire, module, path):
    result = subprocess.run(
        [quire, "extract", "--module", str(module), str(path)],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise RuntimeError(f"{path}: quire extract failed: {result.stderr.strip()}")
    return json.loads(result.stdout)["extraction"]["records"][0]


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--quire", default="quire")
    parser.add_argument("--module", required=True, help="spec-artifacts-process module directory")
    parser.add_argument("root", nargs="?", default=".")
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()

    errors = check_placement(root)
    warnings = []
    for path in sorted((root / ROLE_DIR).glob("*.md")):
        rel = path.relative_to(root).as_posix()
        try:
            record = extract(args.quire, args.module, path)
        except RuntimeError as exc:
            errors.append(str(exc))
            continue
        errs, warns = check_role_record(record)
        errors += [f"{rel}: {e}" for e in errs]
        warnings += [f"{rel}: {w}" for w in warns]

    for w in warnings:
        print(f"warning: {w}")
    for e in errors:
        print(f"error: {e}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
