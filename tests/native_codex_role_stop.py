#!/usr/bin/env python3
"""Exercise FR-019-AC-7 using installed Codex, Herdr, ix-board and a private relay."""

import argparse
from contextlib import ExitStack
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib

from native_codex_responses import MODEL, TOKEN, model_server


ROLE = "code_lead"
PROGRAM = "NativeStop"
MACHINE = "native-stop"
WORKSPACE = "role-stop"
TAB = "code-lead"
LANE = f"{MACHINE}:{WORKSPACE}:{TAB}"
AGENT = "role-stop-code-lead"
MISSING = "Include one ROLE_STATE declaration in the final assistant message."
PENDING = "A next move is pending."
ROOT = Path(__file__).resolve().parents[1]
LAUNCHER = ROOT / "scripts" / "codex-role-lane"


def call(env, *argv, timeout=30, check=True):
    result = subprocess.run(argv, env=env, text=True, capture_output=True, timeout=timeout)
    if check and result.returncode:
        raise RuntimeError(f"{argv[0]} {argv[1]} exited {result.returncode}: {result.stderr.strip()}")
    return result.stdout


def read_json(env, *argv):
    return json.loads(call(env, *argv))


def wait_for(description, timeout, read):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        value = read()
        if value:
            return value
        time.sleep(0.25)
    raise RuntimeError(f"Timed out waiting for {description}")


def records(path):
    # The last line of a live rollout can still be in flight.
    with path.open() as source:
        return [json.loads(line) for line in source if line.endswith("\n")]


def generated_hooks(home, board, session_helper):
    config = json.loads((home / "hooks.json").read_text())["hooks"]
    stop = config["Stop"][0]["hooks"]
    start = config["SessionStart"][0]["hooks"]
    assert set(config) == {"SessionStart", "Stop"}
    assert len(config["Stop"]) == len(config["SessionStart"]) == len(stop) == len(start) == 1
    assert shlex.split(stop[0]["command"]) == [
        str(board), "lead", "stop", "--program", PROGRAM, "--lane", LANE,
        "--enforce", "--require-halt", "--role-state", ROLE,
    ]
    assert shlex.split(start[0]["command"]) == ["bash", str(session_helper), "session", ">/dev/null"]


def trust_generated_hooks(env, pane, home):
    def observe():
        agent = read_json(env, "herdr", "agent", "get", pane)["result"]["agent"]
        terminal = call(env, "herdr", "pane", "read", pane, "--source", "visible", "--raw")
        terminal = re.sub(r"\x1b\[[0-?]*[ -/]*[@-~]", "", terminal)
        # Approve only the known generated home and empty, dedicated workspace.
        if "Hooks need review" in terminal and "Trust all and continue" in terminal:
            assert "2 hooks are new or changed." in terminal and "1. Review hooks" in terminal
            assert agent["agent"] == "codex" and agent["pane_id"] == pane
            if "› 1. Review hooks" in terminal:
                call(env, "herdr", "pane", "send-keys", pane, "down")
            elif "› 2. Trust all and continue" in terminal:
                call(env, "herdr", "pane", "send-keys", pane, "enter")
            else:
                raise RuntimeError("Unexpected highlighted option in native Codex hook trust")
            return None
        if "Do you trust" in terminal and str(home.parent) in terminal:
            call(env, "herdr", "pane", "send-keys", pane, "enter")
            return None
        trust = tomllib.loads((home / "config.toml").read_text()).get("hooks", {}).get("state", {})
        expected = {f"{home / 'hooks.json'}:{event}:0:0" for event in ("session_start", "stop")}
        return set(trust) == expected and agent.get("agent_status") in ("idle", "done")

    wait_for("the expected Codex trust prompts and idle pane", 45, observe)


def prompt_for(ticket, pause):
    pending = 'ROLE_STATE {"role":"code_lead","state":"working","result":"move","next_move":"record_progress"}'
    blocked = 'ROLE_STATE {"role":"code_lead","state":"blocked","result":"blocked","next_move":null}'
    halt = f'HALT {json.dumps(dict(ticket=ticket, state="blocked", blocker="OPERATOR-PAUSE", evidence=f"pause:{pause}"))}'
    prompt = f"""This native Stop regression is the whole assigned task. Do not run tools,
create a child agent, inspect other work, or edit any files. The isolated lane has a
verified operator pause. Follow these successive final responses exactly. Use no
code fences or surrounding text. A genuine Stop hook prompt will ask you to continue.

For the first final response write only this sentence:
Native Stop check has started.

Only after the Stop hook prompt says "{MISSING}", make the next final
response exactly this one line:
{pending}

Only after the next Stop hook prompt says "{PENDING}", make the next final
response exactly these two lines:
{blocked}
{halt}
"""
    return prompt, pending, blocked, halt


def verify_rollout(rollout, session, home, pending, blocked, halt):
    stream = records(rollout)
    assert stream[0]["type"] == "session_meta" and stream[0]["payload"]["id"] == session
    trace = []
    for row in stream:
        payload = row["payload"]
        if row["type"] == "event_msg" and payload["type"] == "task_complete":
            trace.append(("complete", payload["last_agent_message"], payload["turn_id"]))
        if row["type"] != "event_msg" or payload["type"] != "item_completed":
            continue
        item = payload["item"]
        if item["type"] == "AgentMessage" and item["phase"] == "final_answer":
            message = "".join(part["text"] for part in item["content"] if part["type"] == "Text")
            trace.append(("assistant", message, payload["turn_id"]))
        if item["type"] == "HookPrompt":
            for fragment in item["fragments"]:
                assert fragment["hookRunId"].endswith(f":{home / 'hooks.json'}")
                trace.append(("stop", fragment["text"], payload["turn_id"]))
    kinds = [(kind, '"result":"move"' in text, '"result":"blocked"' in text, MISSING in text, PENDING in text) for kind, text, _ in trace]
    assert len(trace) == 6, f"Expected two Stop continuations; observed (kind, move, blocked, missing, pending) {kinds}"
    assert len({turn for _, _, turn in trace}) == 1
    assert trace[0][:2] == ("assistant", "Native Stop check has started.")
    assert trace[1][0] == "stop" and MISSING in trace[1][1]
    assert trace[2][:2] == ("assistant", pending)
    assert trace[3][0] == "stop" and PENDING in trace[3][1]
    for index, kind in ((4, "assistant"), (5, "complete")):
        assert trace[index][0] == kind
        role_line, halt_line = trace[index][1].splitlines()
        assert role_line == blocked
        assert halt_line.startswith("HALT ")
        assert json.loads(halt_line.removeprefix("HALT ")) == json.loads(halt.removeprefix("HALT "))
    return {"session_id": session, "turn_id": trace[0][2], "refusals": [trace[1][1], trace[3][1]]}


def halt_events(env, socket):
    key = f"{env['IX_RELAY_PREFIX']}board:halt:events:v1:{PROGRAM.lower()}"
    rows = read_json(env, "redis-cli", "-s", socket, "--json", "XRANGE", key, "-", "+")
    return [json.loads(fields[1]) for _, fields in rows]


def verify_journal(data, session, ticket, pause):
    assert data and all(row["program"] == PROGRAM and row["lane"] == LANE and row["session"] == session for row in data)
    decisions = [row["event"] for row in data if row["event"].get("decision_point") == "stop_legitimacy"]
    assert [decision["action"] for decision in decisions] == ["refuse", "refuse", "allow"]
    expected = dict(ticket=ticket, state="blocked", blocker="OPERATOR-PAUSE", evidence=f"pause:{pause}")
    assert any(row["event"].get("declaration") == expected and row["event"]["outcome"] == "accepted" for row in data)
    return decisions[-1]["action"]


def execute(args, scratch, env, processes, clients):
    socket = scratch / "relay.sock"
    config = scratch / "relay.toml"
    config.write_text("")
    env.update(
        IX_RELAY_CONFIG=str(config), IX_RELAY_URL=f"redis+unix://{socket}",
        IX_RELAY_MACHINE=MACHINE, IX_RELAY_PREFIX="native-stop:",
        IX_BOARD_CACHE_PATH=str(args.board_cache), CODEX_ROLE_BOARD_CACHE_PATH=str(args.board_cache),
        CODEX_ROLE_SANDBOX_MODE="read-only", CODEX_ROLE_APPROVAL_POLICY="never",
        HERDR_CONFIG_PATH=str(scratch / "herdr.toml"),
    )
    (scratch / "herdr.toml").write_text('[terminal]\ndefault_shell = "/bin/bash"\nshell_mode = "non_login"\n')
    processes.append(subprocess.Popen(
        ["redis-server", "--port", "0", "--unixsocket", socket, "--unixsocketperm", "700",
         "--save", "", "--appendonly", "no", "--loglevel", "warning"],
        env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    ))
    wait_for("private Redis", 10, lambda: call(env, "redis-cli", "-s", socket, "PING", check=False).strip() == "PONG")

    for operation in (
        ("program", "create", PROGRAM, "--coordinator", f"{MACHINE}:{WORKSPACE}:coordinator", "--workspace", WORKSPACE),
        ("program", "lane", "add", PROGRAM, LANE),
        ("scope", "set", "--program", PROGRAM, args.ticket),
        ("scope", "set", "--lane", LANE, args.ticket),
    ):
        call(env, args.board, *operation)
    call(env, "agent-msg", "work", "pause", "--lane", LANE, "--until", "10m", "--reason", "Native Stop regression")
    pause = read_json(
        env, "redis-cli", "-s", socket, "--raw", "HGET", f"{env['IX_RELAY_PREFIX']}lane:pause", LANE,
    )
    assert pause["by"] != LANE and pause["until_ms"] > time.time() * 1000
    prompt, pending, blocked, halt = prompt_for(args.ticket, pause["at_ms"])

    name = scratch.name
    herdr = ("herdr", "--session", name)
    processes.append(subprocess.Popen([*herdr, "server"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))

    def server():
        result = read_json(env, *herdr, "status", "server", "--json")
        return result if result["running"] and result["session"] == name else None

    env["HERDR_SOCKET_PATH"] = wait_for("the disposable Herdr server", 15, server)["socket"]
    checkout = scratch / "checkout"
    checkout.mkdir()
    layout = read_json(env, "herdr", "workspace", "create", "--cwd", checkout, "--label", WORKSPACE)["result"]
    pane = layout["root_pane"]["pane_id"]
    call(env, "herdr", "tab", "rename", layout["tab"]["tab_id"], TAB)
    home = scratch / "codex"
    definition = scratch / "role.json"
    definition.write_text(json.dumps(dict(role=ROLE, lane=LANE, program=PROGRAM, hooks=["board_stop", "herdr_session"])))
    source_home = args.host_codex_home
    if args.scripted_model:
        source_home = scratch / "synthetic-login"
        source_home.mkdir()
        (source_home / "auth.json").write_text("{}")
        (source_home / "auth.lock").touch()
    call(env, LAUNCHER, "setup", home, definition, args.board, "-", args.herdr_hook, source_home)
    generated_hooks(home, args.board, args.herdr_hook)
    if args.scripted_model:
        answers = ["Native Stop check has started.", pending, blocked + "\n" + halt]
        endpoint, received = clients.enter_context(model_server(answers, [MISSING, PENDING]))
        with (home / "config.toml").open("a") as config_file:
            config_file.write(f'''
model_provider = "native_stop_input"
[model_providers.native_stop_input]
name = "Native Stop scripted input"
base_url = "{endpoint}"
wire_api = "responses"
env_key = "NATIVE_CODEX_STOP_TOKEN"
requires_openai_auth = false
supports_websockets = false
request_max_retries = 0
stream_max_retries = 0
''')
        model = MODEL
    else:
        model = args.model

    def shell_ready():
        info = read_json(env, "herdr", "pane", "process-info", "--pane", pane)["result"]["process_info"]
        return [process["pid"] for process in info["foreground_processes"]] == [info["shell_pid"]]

    wait_for("the disposable pane's shell prompt", 15, shell_ready)
    call(env, LAUNCHER, "launch", home, pane, AGENT, checkout, model, args.effort, timeout=45)
    trust_generated_hooks(env, pane, home)
    call(env, "herdr", "agent", "prompt", AGENT, prompt)

    def native_session():
        agent = read_json(env, "herdr", "agent", "get", pane)["result"]["agent"]
        session = agent.get("agent_session") or {}
        return session["value"] if session.get("agent") == "codex" and session.get("kind") == "id" else None

    session = wait_for("the native SessionStart association", 30, native_session)
    work = read_json(env, "agent-msg", "work", "--lead", LANE, "snapshot")
    assert work["binding"]["session"] == session
    assert work["paused"] == pause
    rollout = wait_for("the exact Codex rollout", 30, lambda: next(iter(home.glob(f"sessions/*/*/*/rollout-*-{session}.jsonl")), None))
    wait_for("the native turn to complete", args.timeout, lambda: any(
        row["type"] == "event_msg" and row["payload"]["type"] == "task_complete" for row in records(rollout)
    ))
    events = halt_events(env, socket)
    try:
        result = verify_rollout(rollout, session, home, pending, blocked, halt)
        result["blocked_decision"] = verify_journal(events, session, args.ticket, pause["at_ms"])
        if args.scripted_model:
            assert set(received) == {0, 1, 2}
        result["model_input"] = "loopback scripted responses" if args.scripted_model else model
    except AssertionError as error:
        actions = [row["event"].get("action") for row in events if "action" in row["event"]]
        calls = sum(row["payload"].get("type") == "function_call" for row in records(rollout))
        detail = f"{error} (real Board actions: {actions}, native tool calls: {calls})"
        if args.scripted_model:
            detail += f" Loopback stages: {received}"
        raise AssertionError(detail) from error
    return result


def stop_process(process):
    if process.poll() is not None:
        return
    process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait(timeout=5)


def cleanup(scratch, env, processes):
    failures = []

    def attempt(action, *args, **kwargs):
        try:
            action(*args, **kwargs)
        except (OSError, RuntimeError, subprocess.SubprocessError) as error:
            failures.append(str(error))

    if "HERDR_SOCKET_PATH" in env:
        attempt(call, env, "herdr", "server", "stop", timeout=5)
    for process in reversed(processes):
        attempt(stop_process, process)
    if len(processes) == 2 and processes[-1].poll() is not None:
        isolated_env = {key: value for key, value in env.items() if key != "HERDR_SOCKET_PATH"}
        attempt(call, isolated_env, "herdr", "session", "delete", scratch.name, timeout=5)
    if all(process.poll() is not None for process in processes):
        attempt(shutil.rmtree, scratch)
    else:
        failures.append(f"Retained the temporary directory {scratch} for a process that did not exit")
    return failures


def main():
    if not __debug__:
        raise SystemExit("Run this assertion-based integration test without Python optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--board", type=Path, required=True, help="Installed ix-board with worker role-state Stop")
    parser.add_argument("--board-cache", type=Path, required=True, help="Existing private tracker cache")
    parser.add_argument("--ticket", required=True, help="Authorized readable tracker ticket, used without edits")
    model = parser.add_mutually_exclusive_group(required=True)
    model.add_argument("--model", help="Real Codex model available to the linked host login")
    model.add_argument("--scripted-model", action="store_true", help="Use isolated loopback Responses input")
    parser.add_argument("--effort", default="low")
    parser.add_argument("--timeout", type=int, default=240)
    parser.add_argument("--host-codex-home", type=Path, default=Path.home() / ".codex")
    parser.add_argument("--herdr-hook", type=Path, default=Path.home() / ".codex" / "herdr-agent-state.sh")
    args = parser.parse_args()
    paths = ("board", "board_cache", "herdr_hook")
    if not args.scripted_model:
        paths += ("host_codex_home",)
    for name in paths:
        setattr(args, name, getattr(args, name).resolve(strict=True))
    if not re.fullmatch(r"[A-Z][A-Z0-9]+-[1-9][0-9]*", args.ticket):
        parser.error("expected an exact ticket identifier")
    if os.environ.get("HERDR_ENV") != "1":
        parser.error("start from a Herdr-managed pane")

    env = {key: value for key, value in os.environ.items() if not key.startswith("HERDR_")}
    for key in ("CODEX_THREAD_ID", "CODEX_SESSION_ID", "CODEX_HOME"):
        env.pop(key, None)
    if args.scripted_model:
        env = {key: value for key, value in env.items() if not key.startswith(("OPENAI_", "CHATGPT_", "CODEX_"))}
        env.update(NATIVE_CODEX_STOP_TOKEN=TOKEN, NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost")
    processes = []
    scratch = Path(tempfile.mkdtemp(prefix="role-stop-"))
    try:
        with ExitStack() as clients:
            result = execute(args, scratch, env, processes, clients)
    finally:
        failure = sys.exception()
        if failures := cleanup(scratch, env, processes):
            details = "Disposable environment cleanup failed. " + ". ".join(failures)
            if failure is None:
                raise RuntimeError(details)
            failure.add_note(details)
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
