---
name: change-evidence
description: Requirement tags for changed code and tests, and the comparison a dependency version move must carry. Use when writing or reviewing a change in a repository that has requirement specs and a trace library, or a change that moves the pin, rev, tag or lockfile entry of something from another Agent IX repository.
---

# Change evidence

Two rules about what a pull request must show. Both exist so a reviewer can
check the change against its requirements and its dependencies without
re-deriving them. Coders follow them; reviewers check the PR's lists against
the diff.

## Requirement tags

Applies in repositories that have requirement specs and a trace library
(`ix-trace-rs` or the Python or TypeScript equivalent).

- Every new test carries a trace tag for the criteria it asserts, such as
  `#[trace("FR-106-AC-80")]`.
- A new or changed function that implements an acceptance criterion carries
  `#[implements("FR-106-AC-80")]` or the language's equivalent. In Rust write
  `use ix_trace_rs::implements;` and use the bare attribute: a path-qualified
  one compiles but the tools do not read it.
- Name the criterion, not only the requirement. Tag only what the code really
  implements; if unsure, leave it untagged and say so. `implements` is never
  test evidence. Tag as you touch code; mass backfill only when ticketed.

When you change code that has no requirement tags:

1. Find each changed function's criteria from nearby comments,
   `quire trace --file <path>` and the tests that call it.
2. Find related code that may need the same change: callers, the other route,
   the producer or checker, sibling functions, other code implementing the same
   criterion.
3. Run the added and edited tests, the named filters from the repository's
   test-selection recipe where it has one, and the tests for the criteria of
   the functions you changed. Focused tests only.
4. Tag what you changed, and related code you confirmed shares a criterion.
5. In the PR, list the criteria, the related code you checked and the tests
   run.

Put tags in the same PR as a separate commit, or in a tag-only PR that merges
into the feature branch or `main`. A tag-only PR gets light checks: the diff
adds only `implements` markers and their imports; the compile check passes on
the touched crates including test targets; `quire trace` lists every new tag as
`implements`; no test runs; one reviewer checks the ids. Any other changed line
means the normal checks.

## Dependency version moves

Applies when a change moves the revision or version of something from another
Agent IX repository: a library, a shared spec or schema, grammar or test data.

1. Record the old and new revision.
2. Fetch the dependency and list what changed between them
   (`git diff --name-status <old> <new>`). For code, name the public items that
   changed.
3. Search this repository for references to each changed file or item.
4. Run the tests that refer to them, selected by name or module filter. Focused
   tests only.
5. In the PR, give both revisions, the changed files and items referenced here,
   and the tests run. If nothing refers to any of them, say so.
