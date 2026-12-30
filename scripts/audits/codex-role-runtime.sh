#!/bin/sh
# trace: FR-019-AC-10
set -eu

repo=$(CDPATH= cd "$(dirname "$0")/../.." && pwd -P)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/dev-team-role.XXXXXXXX")
trap 'rm -rf "$tmp"' 0
mkdir "$tmp/fixture"
"${RUSTC:-rustc}" --edition 2021 "$repo/tests/codex_role_runtime.rs" -o "$tmp/runtime-check"
"$tmp/runtime-check" "$repo/scripts/codex-role-lane" "$tmp/fixture" "$@"
