#!/usr/bin/env bash
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
root="$tmp/fixture root"
bin="$root/bin"
host="$root/host"
mkdir -p "$bin" "$host"
printf '{}\n' > "$host/auth.json"
: > "$host/auth.lock"

cat > "$bin/herdr" <<'EOF'
#!/usr/bin/env bash
[[ $* == 'status server --json' ]] || exit 1
printf '%s\n' '{"running":true,"compatible":true,"socket":"/fixture/herdr.sock"}'
EOF
cat > "$bin/ix-board" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
cat > "$bin/agent-msg" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
cat > "$bin/herdr-session" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
chmod 700 "$bin/"*
export PATH="$bin:$PATH"
export HOME="$host"

make_role() {
  local path=$1 role=$2 hooks=$3
  jq -n --arg role "$role" --argjson hooks "$hooks" \
    '{role:$role,program:"AIDLC",lane:"titan:dev:lead",hooks:$hooks}' > "$path"
}

valid="$root/valid.json"
make_role "$valid" code_lead '["board_stop","herdr_session","relay","child_dispatch"]'
home="$root/valid-home"
"$repo/scripts/codex-role-lane" setup \
  "$home" "$valid" "$bin/ix-board" "$bin/agent-msg" "$bin/herdr-session" "$host"

hooks="$home/hooks.json"
expected="'${bin}/ix-board' lead child-hook --program AIDLC --lane 'titan:dev:lead'"
jq -e --arg child "$expected" --arg relay "'${bin}/agent-msg' hook codex" '
  .hooks.PreToolUse == [
    {matcher:"spawn_agent",hooks:[{type:"command",command:$child,timeout:8}]},
    {matcher:"multi_agent_v1close_agent",hooks:[{type:"command",command:$child,timeout:8}]},
    {matcher:"multi_agent_v1resume_agent",hooks:[{type:"command",command:$child,timeout:8}]},
    {matcher:"multi_agent_v1send_input",hooks:[{type:"command",command:$child,timeout:8}]}
  ] and
  .hooks.PostToolUse == [
    {hooks:[{type:"command",command:$relay,timeout:2}]},
    {matcher:"spawn_agent",hooks:[{type:"command",command:$child,timeout:8}]},
    {matcher:"multi_agent_v1close_agent",hooks:[{type:"command",command:$child,timeout:8}]},
    {matcher:"multi_agent_v1resume_agent",hooks:[{type:"command",command:$child,timeout:8}]}
  ] and
  .hooks.UserPromptSubmit[0].hooks == [{type:"command",command:$relay,timeout:2}] and
  (.hooks.SessionStart[0].hooks[0].command | contains("herdr-session"))
' "$hooks" >/dev/null
grep -Fq 'format=aidlc-child-dispatch/1, kind=delivery or audit, tickets=[...], and task=...' \
  "$home/config.toml"

ungranted="$root/ungranted.json"
make_role "$ungranted" code_lead '["board_stop","herdr_session","relay"]'
ungranted_home="$root/ungranted-home"
"$repo/scripts/codex-role-lane" setup \
  "$ungranted_home" "$ungranted" "$bin/ix-board" "$bin/agent-msg" "$bin/herdr-session" "$host"
jq -e '.hooks | has("PreToolUse") | not' "$ungranted_home/hooks.json" >/dev/null
jq -e '.hooks.PostToolUse[0].hooks | length == 1' "$ungranted_home/hooks.json" >/dev/null

for role in coder reviewer; do
  invalid="$root/$role.json"
  make_role "$invalid" "$role" '["board_stop","herdr_session","relay","child_dispatch"]'
  denied_home="$root/$role-home"
  if "$repo/scripts/codex-role-lane" setup \
    "$denied_home" "$invalid" "$bin/ix-board" "$bin/agent-msg" "$bin/herdr-session" "$host" \
    >"$root/$role.out" 2>"$root/$role.err"; then
    printf 'unexpected child_dispatch grant accepted for %s\n' "$role" >&2
    exit 1
  fi
  grep -Fq 'Invalid role definition' "$root/$role.err"
  [[ ! -e $denied_home ]]
done

invalid="$root/code-lead-without-herdr.json"
make_role "$invalid" code_lead '["board_stop","child_dispatch"]'
denied_home="$root/code-lead-without-herdr-home"
if "$repo/scripts/codex-role-lane" setup \
  "$denied_home" "$invalid" "$bin/ix-board" - - "$host" \
  >"$root/code-lead-without-herdr.out" 2>"$root/code-lead-without-herdr.err"; then
  printf 'child_dispatch accepted without authenticated Herdr and relay grants\n' >&2
  exit 1
fi
grep -Fq 'Invalid role definition' "$root/code-lead-without-herdr.err"
[[ ! -e $denied_home ]]

printf 'codex role child-dispatch hooks: PASS\n'
