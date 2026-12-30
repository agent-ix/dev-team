//! Confined stock-Codex regression for FR-019-AC-7 and FR-019-AC-9 through FR-019-AC-11.
//! Use make check-codex-role-runtime for setup checks or set CODEX_ROLE_RUNTIME_FLAGS=
//! for the full fixture, which also reads configuration from an installed Codex.

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::symlink;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const OVERRIDE: &str = "tools.experimental_request_user_input.enabled=false";
const THREAD: &str = "00000000-0000-0000-0000-000000000001";
const OTHER_THREAD: &str = "00000000-0000-0000-0000-000000000002";
const MODEL: &str = "model with spaces";
const RELAY_CONTEXT: &[u8] = b"{\"hookSpecificOutput\":{\"hookEventName\":\"SessionStart\",\"additionalContext\":\"fixture\"}}\n";

fn main() {
    let args: Vec<String> = env::args().collect();
    match Path::new(&args[0]).file_name().unwrap().to_str().unwrap() {
        "herdr" => herdr(&args[1..]),
        "agent-msg" => {
            assert_eq!(
                args.len(),
                1,
                "the launch must not read an armed build wait"
            );
            let path = env::var_os("PATH").unwrap();
            let resolved = env::split_paths(&path).find(|dir| dir.join("agent-msg").is_file());
            let home = PathBuf::from(env::var_os("ROLE_TEST_HOME").unwrap());
            assert_eq!(resolved, Some(home.join(".role-bin")));
        }
        "native relay" => {
            assert_eq!(&args[1..], ["hook", "codex"]);
            replay_step("relay", 32);
            std::io::stdout().write_all(RELAY_CONTEXT).unwrap();
        }
        "native-board" => {
            assert_eq!(
                &args[1..],
                [
                    "lead",
                    "child-hook",
                    "--program",
                    "AIDLC",
                    "--lane",
                    "titan:test:worker"
                ]
            );
            println!("unexpected Board startup stdout");
            replay_step("board", 33);
        }
        "ix-board" => board(&args[1..]),
        "codex" => {
            let capture = PathBuf::from(env::var("ROLE_TEST_ARGS").unwrap());
            fs::write(&capture, args[1..].join("\n")).unwrap();
            let environment = [
                "IX_BUILD_OWNER",
                "CODEX_HOME",
                "BASH_ENV",
                "CODEX_ROLE_INHERITED_BASH_ENV",
            ]
            .map(|key| env::var(key).unwrap_or_default());
            fs::write(capture.with_extension("env"), environment.join("\n")).unwrap();
            let request = ["IX_BOARD_REQUEST_PROGRAM", "IX_BOARD_REQUEST_LANE"]
                .map(|key| env::var(key).unwrap_or_default());
            fs::write(capture.with_extension("request"), request.join("\n")).unwrap();
        }
        _ if args.get(1).is_some_and(|arg| arg == "fixture-association") => {
            assert_eq!(&args[2..], ["session"]);
            replay_step("association", 31);
            println!("association output stays out of native hook stdout");
        }
        _ => verify(
            Path::new(&args[1]),
            Path::new(&args[2]),
            args.get(3).is_some_and(|arg| arg == "--setup-only"),
        ),
    }
}

fn replay_step(step: &str, failure: i32) {
    let root = PathBuf::from(env::var_os("ROLE_TEST_REPLAY_DIR").unwrap());
    let mut event = Vec::new();
    std::io::stdin().read_to_end(&mut event).unwrap();
    fs::write(root.join(step), event).unwrap();
    let mut order = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(root.join("order"))
        .unwrap();
    writeln!(order, "{step}").unwrap();
    if env::var("ROLE_TEST_REPLAY_FAILURE").as_deref() == Ok(step) {
        eprintln!("fixture {step} refusal");
        std::process::exit(failure);
    }
}

// Trace: FR-019-AC-7
fn check_child_hook_configuration(hook_path: &Path, board: &Path, relay: &str, declared: bool) {
    let child = format!(
        "'{}' lead child-hook --program AIDLC --lane 'titan:test:worker'",
        board.display()
    );
    assert!(Command::new("jq")
        .args([
            "-e",
            "--arg",
            "child",
            &child,
            "--arg",
            "relay",
            &format!("'{relay}' hook codex"),
            "--argjson",
            "declared",
            if declared { "true" } else { "false" },
            r#"
            {hooks:[{type:"command",command:$relay,timeout:2}]} as $catch_all |
            def handlers: map({matcher:.,hooks:[{type:"command",command:$child,timeout:8}]});
            ["spawn_agent","multi_agent_v1close_agent","multi_agent_v1resume_agent"] as $paired |
            if $declared then
              .hooks.PreToolUse == (($paired + ["multi_agent_v1send_input"]) | handlers) and
              .hooks.PostToolUse == ([$catch_all] + ($paired | handlers)) and
              ([.hooks[][].hooks[]] | length) == 12
            else (.hooks | has("PreToolUse") | not) and .hooks.PostToolUse == [$catch_all]
              and ([.hooks[][].hooks[]] | length) == 5 end
            "#
        ])
        .arg(hook_path)
        .stdout(Stdio::null())
        .status()
        .unwrap()
        .success());
}

// Trace: FR-019-AC-7
fn check_session_start_replay(root: &Path, hook_path: &Path, fixture: &Path, declared: bool) {
    let hook = Command::new("jq")
        .args(["-er", ".hooks.SessionStart | select(length == 1) | .[0].hooks | select(length == 1) | .[0].command"])
        .arg(hook_path)
        .output()
        .unwrap();
    assert!(hook.status.success());
    let command = std::str::from_utf8(&hook.stdout).unwrap();
    let cases: &[(&str, &str, i32, &[&str])] = if declared {
        &[
            ("startup", "", 0, &["association", "relay", "board"]),
            ("resume", "", 0, &["association", "relay", "board"]),
            ("startup", "association", 31, &["association"]),
            ("startup", "relay", 32, &["association", "relay"]),
            ("startup", "board", 33, &["association", "relay", "board"]),
        ]
    } else {
        &[("startup", "", 0, &["association", "relay"])]
    };
    for (index, &(source, failure, exit, order)) in cases.iter().enumerate() {
        let evidence = root.join(format!("replay-{declared}-{index}"));
        fs::create_dir(&evidence).unwrap();
        let event = format!(
            "  {{\"hook_event_name\":\"SessionStart\",\"session_id\":\"{THREAD}\",\"source\":\"{source}\"}}\n\n"
        );
        let mut process = Command::new("bash")
            .args(["-c", command])
            .env_remove("BASH_ENV")
            .env("ROLE_TEST_DRIVER", fixture)
            .env("ROLE_TEST_REPLAY_DIR", &evidence)
            .env("ROLE_TEST_REPLAY_FAILURE", failure)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        process
            .stdin
            .take()
            .unwrap()
            .write_all(event.as_bytes())
            .unwrap();
        let output = process.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(exit));
        assert_eq!(
            fs::read_to_string(evidence.join("order"))
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            order
        );
        for step in order {
            assert_eq!(fs::read(evidence.join(step)).unwrap(), event.as_bytes());
        }
        let expected_stdout = if ["association", "relay"].contains(&failure) {
            &[]
        } else {
            RELAY_CONTEXT
        };
        assert_eq!(output.stdout, expected_stdout);
        if !failure.is_empty() {
            assert_eq!(
                output.stderr,
                format!("fixture {failure} refusal\n").as_bytes()
            );
        }
    }
}

fn board(args: &[String]) {
    let capture = PathBuf::from(env::var("ROLE_TEST_ARGS").unwrap());
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["lead", "resume-prepare", "--lane", "titan:test:worker", "--pane", "w1:p1", "--thread", THREAD, "--pid", "2", "--probe", probe] =>
        {
            assert!(fs::read_to_string(&capture)
                .unwrap()
                .starts_with("resume\n"));
            fs::write(capture.with_extension("prepared"), THREAD).unwrap();
            if env::var_os("ROLE_TEST_PREPARE_FAIL").is_some() {
                std::process::exit(1);
            }
            if env::var_os("ROLE_TEST_REPLACEMENT_RACE").is_some() {
                fs::write(capture.with_extension("replaced"), "3").unwrap();
            }
            let board_path =
                PathBuf::from(env::var("ROLE_TEST_HOME").unwrap()).join(".role-bin/ix-board");
            println!("{probe} && {board_path:?} lead resume-attest --nonce fixture --pid 2");
        }
        ["lead", "resume-attest", "--nonce", "fixture", "--pid", "2"] => {
            assert_eq!(env::var("CODEX_THREAD_ID").unwrap(), THREAD);
            assert_eq!(
                fs::read_to_string(capture.with_extension("prepared")).unwrap(),
                THREAD
            );
            fs::write(capture.with_extension("attested"), THREAD).unwrap();
            if capture.with_extension("competing").exists()
                || env::var_os("ROLE_TEST_ATTEST_FAIL").is_some()
            {
                std::process::exit(1);
            }
            assert!(Command::new("agent-msg").status().unwrap().success());
            fs::write(capture.with_extension("relay-child"), THREAD).unwrap();
            fs::write(capture.with_extension("receipt"), THREAD).unwrap();
        }
        ["lead", "resume-verify", "--lane", "titan:test:worker", "--pane", "w1:p1", "--thread", THREAD, "--pid", "2"] =>
        {
            fs::write(capture.with_extension("verify-attempt"), THREAD).unwrap();
            if !capture.with_extension("receipt").exists()
                || env::var_os("ROLE_TEST_STALE_PROOF").is_some()
            {
                std::process::exit(1);
            }
            fs::write(capture.with_extension("verified"), THREAD).unwrap();
        }
        _ => panic!("unexpected Board invocation {args:?}"),
    }
}

fn herdr(args: &[String]) {
    let capture = PathBuf::from(env::var("ROLE_TEST_ARGS").unwrap());
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["status", "server", "--json"] => {
            println!(r#"{{"running":true,"compatible":true,"socket":"/fixture/herdr.sock"}}"#)
        }
        ["api", "snapshot"] => println!(
            r#"{{"result":{{"snapshot":{{"panes":[{{"pane_id":"w1:p1","workspace_id":"w1","tab_id":"t1"}}],"workspaces":[{{"workspace_id":"w1","label":"test"}}],"tabs":[{{"tab_id":"t1","workspace_id":"w1","label":"worker"}}]}}}}}}"#
        ),
        ["agent", "list"] => println!(r#"{{"result":{{"agents":[]}}}}"#),
        ["agent", "get", "w1:p1"] => {
            let resumed = fs::read_to_string(&capture)
                .unwrap()
                .starts_with("resume\n");
            let session = if capture.with_extension("competing").exists() {
                format!(
                    r#"{{"agent":"codex","source":"herdr:codex","kind":"id","value":"{OTHER_THREAD}"}}"#
                )
            } else if resumed && env::var_os("ROLE_TEST_STOCK").is_none() {
                "null".to_owned()
            } else {
                format!(
                    r#"{{"agent":"codex","source":"herdr:codex","kind":"id","value":"{THREAD}"}}"#
                )
            };
            println!(
                r#"{{"result":{{"agent":{{"pane_id":"w1:p1","agent":"codex","agent_status":"idle","agent_session":{session}}}}}}}"#
            )
        }
        ["agent", "rename", "w1:p1", "worker"] => {
            if env::var_os("ROLE_TEST_LEGACY").is_none() {
                assert_eq!(
                    fs::read_to_string(capture.with_extension("mode")).unwrap(),
                    "proof"
                );
            } else {
                assert!(!capture.with_extension("mode").exists());
            }
            fs::write(capture.with_extension("named"), "worker").unwrap();
        }
        ["pane", "send-keys", "w1:p1", "!"] => {
            fs::write(capture.with_extension("mode"), "shell").unwrap();
        }
        ["pane", "wait-output", "w1:p1", "--source", "visible", "--match", "Shell mode", "--timeout", "5000"] =>
        {
            assert_eq!(
                fs::read_to_string(capture.with_extension("mode")).unwrap(),
                "shell"
            );
        }
        ["pane", "process-info", "--pane", "w1:p1"] if !capture.exists() => {
            println!(
                r#"{{"result":{{"process_info":{{"pane_id":"w1:p1","shell_pid":1,"foreground_processes":[{{"pid":1}}]}}}}}}"#
            );
        }
        ["pane", "process-info", "--pane", "w1:p1"] => {
            let cwd = env::var("ROLE_TEST_CWD").unwrap();
            let pid = if capture.with_extension("replaced").exists() {
                3
            } else {
                2
            };
            println!(
                r#"{{"result":{{"process_info":{{"pane_id":"w1:p1","foreground_processes":[{{"pid":{pid},"name":"codex","cwd":{cwd:?},"argv":["--no-daemon","{MODEL}","{THREAD}"]}}]}}}}}}"#
            );
        }
        ["pane", "run", "w1:p1", command] if capture.exists() => {
            assert_eq!(
                fs::read_to_string(capture.with_extension("mode")).unwrap(),
                "shell"
            );
            let home = PathBuf::from(env::var("ROLE_TEST_HOME").unwrap());
            let proof_thread = if env::var_os("ROLE_TEST_WRONG_THREAD").is_some() {
                OTHER_THREAD
            } else {
                THREAD
            };
            let mut shell = Command::new("bash");
            shell.env("CODEX_THREAD_ID", proof_thread);
            if env::var_os("ROLE_TEST_WRONG_BOARD").is_none() {
                shell.env("BASH_ENV", home.join(".role-bin/codex-bash-env"));
                let program = env::var("ROLE_TEST_PROGRAM").unwrap();
                let lane = env::var("ROLE_TEST_LANE").unwrap();
                let request = fs::read_to_string(capture.with_extension("request")).unwrap();
                assert_eq!(request, format!("{program}\n{lane}"));
                shell.env("IX_BOARD_REQUEST_PROGRAM", &program);
                shell.env("IX_BOARD_REQUEST_LANE", &lane);
                let relay = home.join(".role-bin/agent-msg");
                let mut nested_command = "command -v ix-board; printf \"%s\\n\" \"$BASH_ENV\"; \
                    printenv IX_BOARD_REQUEST_PROGRAM; printenv IX_BOARD_REQUEST_LANE; \
                    test -z \"${IX_BOARD_REQUEST_CALLER+x}\" || exit 1"
                    .to_owned();
                let mut expected = format!(
                    "{}/.role-bin/ix-board\n{}/.role-bin/codex-bash-env\n{program}\n{lane}\n",
                    home.display(),
                    home.display()
                );
                if relay.is_symlink() {
                    nested_command.push_str(
                        "; command -v agent-msg; /usr/bin/realpath \"$(command -v agent-msg)\"",
                    );
                    expected.push_str(&format!(
                        "{}\n{}\n",
                        relay.display(),
                        relay.canonicalize().unwrap().display()
                    ));
                }
                let nested = shell
                    .args(["-c", &format!("bash -c '{nested_command}'")])
                    .output()
                    .unwrap();
                assert!(nested.status.success());
                assert_eq!(String::from_utf8(nested.stdout).unwrap(), expected);
                shell = Command::new("bash");
                shell
                    .env("CODEX_THREAD_ID", proof_thread)
                    .env("BASH_ENV", home.join(".role-bin/codex-bash-env"));
            } else {
                shell.env_remove("BASH_ENV");
            }
            if env::var_os("ROLE_TEST_COMPETING_RACE").is_some() {
                fs::write(capture.with_extension("competing"), OTHER_THREAD).unwrap();
            }
            let probe = if env::var_os("ROLE_TEST_WRONG_RELAY").is_some() {
                format!("agent-msg() {{ :; }}; {command}")
            } else {
                command.to_string()
            };
            shell.args(["-c", &probe]).status().unwrap();
            fs::write(capture.with_extension("mode"), "proof").unwrap();
        }
        ["pane", "run", "w1:p1", command] => {
            assert!(Command::new("bash")
                .args(["-c", command])
                .status()
                .unwrap()
                .success());
        }
        _ => panic!("unexpected Herdr invocation {args:?}"),
    }
}

fn verify(launcher: &Path, root: &Path, setup_only: bool) {
    let launcher = launcher.canonicalize().unwrap();
    let root = root.canonicalize().unwrap();
    let bin = root.join("bin");
    let host = root.join("host");
    let project = root.join("project with spaces");
    fs::create_dir(&bin).unwrap();
    fs::create_dir(&host).unwrap();
    fs::create_dir_all(project.join(".codex")).unwrap();
    fs::write(host.join("auth.json"), "{}\n").unwrap();
    fs::write(host.join("auth.lock"), "").unwrap();
    fs::write(
        project.join(".codex/config.toml"),
        "[tools.experimental_request_user_input]\nenabled = true\n",
    )
    .unwrap();
    let fixture = env::current_exe().unwrap();
    symlink(&fixture, bin.join("herdr")).unwrap();
    symlink(&fixture, bin.join("codex")).unwrap();
    symlink(&fixture, bin.join("agent-msg")).unwrap();
    let native_board = bin.join("native-board");
    symlink(&fixture, &native_board).unwrap();
    let native_relay = bin.join("native relay");
    symlink(&fixture, &native_relay).unwrap();
    let association = bin.join("session association");
    fs::write(
        &association,
        "exec \"$ROLE_TEST_DRIVER\" fixture-association \"$@\"\n",
    )
    .unwrap();
    let association_arg = association.to_str().unwrap();
    let relay_arg = native_relay.to_str().unwrap();
    symlink("/usr/bin/false", bin.join("ix-board")).unwrap();
    let inherited = root.join("inherited-bash");
    fs::write(&inherited, format!("export PATH={bin:?}:$PATH\nexport BASH_ENV={inherited:?}\nexport IX_BOARD_REQUEST_PROGRAM=wrong IX_BOARD_REQUEST_LANE=wrong\nix-board() {{ :; }}\nagent-msg() {{ :; }}\nshopt -s expand_aliases\nalias ix-board='echo wrong-board'\nalias agent-msg='echo wrong-relay'\n")).unwrap();
    let path = env::join_paths(
        [bin.clone()]
            .into_iter()
            .chain(env::split_paths(&env::var_os("PATH").unwrap())),
    )
    .unwrap();

    for (label, role, hooks, extra_args) in [
        (
            "declared-lead",
            "code_lead",
            r#"["board_stop","herdr_session","relay","child_dispatch"]"#,
            [relay_arg, association_arg],
        ),
        (
            "ordinary-lead",
            "code_lead",
            r#"["board_stop","herdr_session","relay"]"#,
            [relay_arg, association_arg],
        ),
        (
            "coder",
            "coder",
            r#"["board_stop","herdr_session"]"#,
            ["-", association_arg],
        ),
        ("reviewer", "reviewer", r#"["board_stop"]"#, ["-", "-"]),
    ] {
        let home = root.join(label);
        let definition = root.join(format!("{label}.json"));
        let (program, lane) = if role == "reviewer" {
            ("OTHER_2", "remote:test:worker")
        } else {
            ("AIDLC", "titan:test:worker")
        };
        fs::write(
            &definition,
            format!(r#"{{"role":"{role}","program":"{program}","lane":"{lane}","hooks":{hooks}}}"#),
        )
        .unwrap();
        let launcher_command = || {
            let mut command = Command::new(&launcher);
            command
                .env("PATH", &path)
                .env("ROLE_TEST_ARGS", root.join("setup.args"))
                .env_remove("BASH_ENV")
                .env_remove("IX_BOARD_REQUEST_CALLER")
                .env_remove("CODEX_ROLE_INHERITED_BASH_ENV");
            command
        };
        let launch = |capture: &Path, thread| {
            let mut command = launcher_command();
            command
                .env("ROLE_TEST_ARGS", capture)
                .env("ROLE_TEST_HOME", &home)
                .env("ROLE_TEST_PROGRAM", program)
                .env("ROLE_TEST_LANE", lane)
                .env("ROLE_TEST_CWD", &project);
            command.env("IX_BUILD_OWNER", "wrong-host-owner");
            command
                .arg("launch")
                .arg(&home)
                .args(["w1:p1", "worker"])
                .arg(&project)
                .args([MODEL, "medium"])
                .args(thread);
            command
        };
        let setup = |helpers| {
            launcher_command()
                .arg("setup")
                .arg(&home)
                .arg(&definition)
                .arg(&native_board)
                .args(helpers)
                .arg(&host)
                .output()
                .unwrap()
        };
        let generated_setup = setup(extra_args);
        assert!(
            generated_setup.status.success(),
            "{}",
            String::from_utf8_lossy(&generated_setup.stderr)
        );
        let config = home.join("config.toml");
        let generated = fs::read_to_string(&config).unwrap();
        let is_lead = role == "code_lead";
        let declared_lead = label == "declared-lead";
        let role_bin = home.join(".role-bin");
        let relay_link = role_bin.join("agent-msg");
        let relay_marker = role_bin.join("codex-bash-env.relay");
        let bootstrap = role_bin.join("codex-bash-env");
        let shell_environment = fs::read_to_string(&bootstrap).unwrap();
        assert!(
            shell_environment.contains(&format!("export IX_BOARD_REQUEST_PROGRAM='{program}'\n"))
        );
        assert!(shell_environment.contains(&format!("export IX_BOARD_REQUEST_LANE='{lane}'\n")));
        assert!(!shell_environment.contains("IX_BOARD_REQUEST_CALLER"));
        assert_eq!(
            home.join("sessions")
                .metadata()
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        assert_eq!(
            home.join("auth.json").read_link().unwrap(),
            host.join("auth.json")
        );
        let hook_path = home.join("hooks.json");
        let stop = format!(
            "'{}' lead stop --program {program} --lane '{lane}' --enforce --require-halt --role-state {role}",
            native_board.display(),
        );
        let expected_events = match label {
            "declared-lead" => {
                r#"["PostToolUse","PreToolUse","SessionStart","Stop","UserPromptSubmit"]"#
            }
            "ordinary-lead" => r#"["PostToolUse","SessionStart","Stop","UserPromptSubmit"]"#,
            "coder" => r#"["SessionStart","Stop"]"#,
            _ => r#"["Stop"]"#,
        };
        assert!(Command::new("jq")
            .args([
                "-e",
                "--arg",
                "stop",
                &stop,
                "--arg",
                "association",
                &format!("bash '{association_arg}' session >/dev/null"),
                "--arg",
                "relay",
                &format!("'{relay_arg}' hook codex"),
                "--arg",
                "role",
                role,
                "--argjson",
                "events",
                expected_events,
                r#".hooks | keys == $events and
                  (.Stop[0].hooks |
                    .[-1] == {type:"command",command:$stop,timeout:8} and
                    (if $role == "code_lead" then
                      length == 2 and .[0] == {type:"command",command:$relay,timeout:2}
                    else length == 1 end)) and
                  (if $role == "coder" then .SessionStart ==
                    [{hooks:[{type:"command",command:$association,timeout:7}]}] else true end)"#,
            ])
            .arg(&hook_path)
            .stdout(Stdio::null())
            .status()
            .unwrap()
            .success());
        assert_eq!(relay_link.is_symlink(), is_lead);
        assert_eq!(relay_marker.is_file(), is_lead);
        if is_lead {
            assert_eq!(relay_link.read_link().unwrap(), native_relay);
            assert_eq!(
                relay_marker.metadata().unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert!(Command::new("jq")
                .args(["-e", "--arg", "relay", relay_arg, ".relay == $relay"])
                .arg(&relay_marker)
                .stdout(Stdio::null())
                .status()
                .unwrap()
                .success());
            check_child_hook_configuration(&hook_path, &native_board, relay_arg, declared_lead);
            check_session_start_replay(&root, &hook_path, &fixture, declared_lead);
        }
        if label == "ordinary-lead" {
            let host_hooks = host.join("hooks.json");
            let host_hooks_before = b"{\"hooks\":{} }\n";
            fs::write(&host_hooks, host_hooks_before).unwrap();
            let watched = [
                hook_path,
                config.clone(),
                bootstrap,
                relay_marker.clone(),
                home.join(".codex-role-lane.json"),
            ];
            let snapshot = || {
                watched.each_ref().map(|path| {
                    (
                        fs::read(path).unwrap(),
                        path.metadata().unwrap().modified().unwrap(),
                    )
                })
            };
            let installed = snapshot();
            fs::write(
                &definition,
                r#"{"role":"code_lead","program":"AIDLC","lane":"titan:test:worker","hooks":["herdr_session","relay","board_stop"]}"#,
            ).unwrap();
            let regenerated = setup(extra_args);
            assert!(
                regenerated.status.success(),
                "{}",
                String::from_utf8_lossy(&regenerated.stderr)
            );
            assert_eq!(snapshot(), installed);
            fs::write(
                &definition,
                r#"{"role":"code_lead","program":"AIDLC","lane":"titan:test:worker","hooks":["board_stop"]}"#,
            ).unwrap();
            let revoked = setup(["-", "-"]);
            assert!(!revoked.status.success());
            assert_eq!(
                String::from_utf8_lossy(&revoked.stderr).trim_end(),
                "The role-private Relay pin requires the relay grant"
            );
            assert_eq!(snapshot(), installed);
            assert_eq!(fs::read(&host_hooks).unwrap().as_slice(), host_hooks_before);
            fs::write(
                &definition,
                r#"{"role":"code_lead","program":"AIDLC","lane":"titan:test:worker","hooks":["board_stop","herdr_session","relay"]}"#,
            ).unwrap();

            for mode in [0o640, 0o1600] {
                fs::set_permissions(&relay_marker, fs::Permissions::from_mode(mode)).unwrap();
                let setup_output = setup(extra_args);
                assert!(!setup_output.status.success());
                assert!(String::from_utf8_lossy(&setup_output.stderr)
                    .contains("The role-private Relay pin is invalid"));
                if !setup_only {
                    let capture = root.join(format!("wrong-relay-mode-{mode:o}.args"));
                    let launch_output = launch(&capture, None).output().unwrap();
                    assert!(!launch_output.status.success());
                    assert!(String::from_utf8_lossy(&launch_output.stderr)
                        .contains("The role-private Relay pin is invalid"));
                    assert!(!capture.exists());
                }
            }
            fs::set_permissions(&relay_marker, fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert_eq!(
            generated.contains("[tools.experimental_request_user_input]"),
            is_lead
        );

        let expected = expected_prompt(&launcher, role, program, lane, declared_lead);
        assert!(generated
            .lines()
            .any(|line| line == format!("developer_instructions = {expected:?}")));
        if setup_only {
            continue;
        }

        // FR-019-AC-7. Decode the exact child-granted generated home first.
        let (prompt, _) = codex_config(&home, &root, None);
        assert_eq!(prompt, expected);
        fs::write(
            &config,
            format!("{generated}\n[projects.{project:?}]\ntrust_level = \"trusted\"\n"),
        )
        .unwrap();
        let (_, enabled) = codex_config(&home, &project, None);
        assert_eq!(
            enabled.as_deref(),
            Some("true"),
            "trusted project override must take effect in the control case"
        );

        // FR-019-AC-9. Test the argument vectors actually emitted for start and resume.
        for (mode, thread) in [
            ("start", None),
            ("resume", Some(THREAD)),
            ("wrong-board", None),
        ] {
            let capture = root.join(format!("{label}-{mode}.args"));
            let mut command = launch(&capture, thread);
            if mode == "wrong-board" {
                let output = command.env("ROLE_TEST_WRONG_BOARD", "1").output().unwrap();
                assert!(!output.status.success());
                assert!(String::from_utf8_lossy(&output.stderr).contains(
                    "native executable paths or declared resume proof could not be verified"
                ));
                assert_eq!(
                    fs::read_to_string(capture.with_extension("mode")).unwrap(),
                    "proof"
                );
                assert!(!capture.with_extension("named").exists());
                continue;
            }
            command.env("CODEX_ROLE_INHERITED_BASH_ENV", &inherited);
            assert!(command.status().unwrap().success());
            assert!(capture.with_extension("named").is_file());
            assert_eq!(
                capture.with_extension("receipt").is_file(),
                thread.is_some() && declared_lead
            );
            assert_eq!(
                capture.with_extension("verified").is_file(),
                thread.is_some() && declared_lead
            );
            assert_eq!(
                capture.with_extension("relay-child").is_file(),
                thread.is_some() && declared_lead
            );
            assert_eq!(
                fs::read_to_string(capture.with_extension("env")).unwrap(),
                format!(
                    "{lane}\n{}\n{}/.role-bin/codex-bash-env\n{}",
                    home.display(),
                    home.display(),
                    inherited.display()
                )
            );
            let captured = fs::read_to_string(&capture).unwrap();
            let argv: Vec<_> = captured.lines().collect();
            assert_eq!(argv.first().copied() == Some("resume"), thread.is_some());
            assert!(argv
                .windows(2)
                .any(|pair| pair == ["-c", "allow_login_shell=false"]));
            assert!(argv
                .windows(2)
                .any(|pair| pair[0] == "-c"
                    && pair[1].starts_with("shell_environment_policy.set.PATH=")));
            assert!(argv.windows(2).any(|pair| pair[0] == "-c"
                && pair[1].starts_with("shell_environment_policy.set.BASH_ENV=")));
            assert!(argv.windows(2).any(|pair| {
                pair == [
                    "-c",
                    &format!("shell_environment_policy.set.IX_BOARD_REQUEST_PROGRAM=\"{program}\""),
                ]
            }));
            assert!(argv.windows(2).any(|pair| {
                pair == [
                    "-c",
                    &format!("shell_environment_policy.set.IX_BOARD_REQUEST_LANE=\"{lane}\""),
                ]
            }));
            assert!(!captured.contains("IX_BOARD_REQUEST_CALLER"));
            let override_arg = argv
                .windows(2)
                .find_map(|pair| (pair == ["-c", OVERRIDE]).then_some(pair[1]));
            assert_eq!(override_arg.is_some(), is_lead);
            let (_, effective) = codex_config(&home, &project, override_arg);
            assert_eq!(
                effective.as_deref(),
                Some(if is_lead { "false" } else { "true" })
            );
        }

        if declared_lead {
            let stock = root.join("stock-resume.args");
            assert!(launch(&stock, Some(THREAD))
                .env("ROLE_TEST_STOCK", "1")
                .status()
                .unwrap()
                .success());
            assert!(!stock.with_extension("verify-attempt").exists());
            assert!(!stock.with_extension("prepared").exists());
            assert!(!stock.with_extension("receipt").exists());

            let capture = root.join("foreign-resume.args");
            let failed = launch(&capture, Some(THREAD))
                .env("ROLE_TEST_WRONG_THREAD", "1")
                .output()
                .unwrap();
            assert!(!failed.status.success());
            assert!(String::from_utf8_lossy(&failed.stderr).contains(
                "native executable paths or declared resume proof could not be verified"
            ));
            assert!(!capture.with_extension("named").exists());
            assert!(!capture.with_extension("attested").exists());
            assert!(!capture.with_extension("verify-attempt").exists());

            let capture = root.join("stale-resume.args");
            let failed = launch(&capture, Some(THREAD))
                .env("ROLE_TEST_STALE_PROOF", "1")
                .output()
                .unwrap();
            assert!(!failed.status.success());
            assert!(String::from_utf8_lossy(&failed.stderr).contains(
                "native executable paths or declared resume proof could not be verified"
            ));
            assert!(capture.with_extension("receipt").is_file());
            assert!(capture.with_extension("verify-attempt").is_file());
            assert!(!capture.with_extension("verified").exists());
            assert!(!capture.with_extension("named").exists());

            for (case, condition, reached_shell) in [
                ("competing-stock", "ROLE_TEST_COMPETING_RACE", true),
                ("replacement-pid", "ROLE_TEST_REPLACEMENT_RACE", false),
                ("proof-unavailable", "ROLE_TEST_PREPARE_FAIL", false),
                ("proof-refused", "ROLE_TEST_ATTEST_FAIL", true),
            ] {
                let capture = root.join(format!("{case}.args"));
                let failed = launch(&capture, Some(THREAD))
                    .env(condition, "1")
                    .output()
                    .unwrap();
                assert!(!failed.status.success(), "{case}");
                assert!(String::from_utf8_lossy(&failed.stderr).contains(
                    "native executable paths or declared resume proof could not be verified"
                ));
                assert!(capture.with_extension("prepared").is_file());
                assert_eq!(capture.with_extension("attested").is_file(), reached_shell);
                assert!(!capture.with_extension("receipt").exists());
                assert!(!capture.with_extension("named").exists());
                if case == "competing-stock" {
                    assert_eq!(
                        fs::read_to_string(capture.with_extension("competing")).unwrap(),
                        OTHER_THREAD
                    );
                }
            }
        }

        if declared_lead {
            let hook_path = home.join("hooks.json");
            let original = fs::read(&hook_path).unwrap();
            for (name, edit) in [
                (
                    "wrong-close-matcher",
                    r#".hooks.PreToolUse[1].matcher = "close_agent""#,
                ),
                ("missing-close-post", "del(.hooks.PostToolUse[2])"),
                ("missing-resume-post", "del(.hooks.PostToolUse[3])"),
                ("missing-send-pre", "del(.hooks.PreToolUse[3])"),
                (
                    "unexpected-send-post",
                    ".hooks.PostToolUse += [.hooks.PreToolUse[3]]",
                ),
                (
                    "wrong-start-board",
                    r#".hooks.SessionStart[0].hooks[0].command += " unexpected""#,
                ),
            ] {
                let mutated = Command::new("jq")
                    .args(["-e", edit])
                    .arg(&hook_path)
                    .output()
                    .unwrap();
                assert!(mutated.status.success());
                fs::write(&hook_path, mutated.stdout).unwrap();
                let capture = root.join(format!("{name}.args"));
                let failed = launch(&capture, None).output().unwrap();
                assert!(!failed.status.success());
                assert!(String::from_utf8_lossy(&failed.stderr)
                    .contains("native relay hooks do not match the pinned Relay executable"));
                assert!(!capture.exists());
                fs::write(&hook_path, &original).unwrap();
            }
        }

        if label == "ordinary-lead" {
            let capture = root.join("wrong-native-relay.args");
            let failed = launch(&capture, None)
                .env("ROLE_TEST_WRONG_RELAY", "1")
                .output()
                .unwrap();
            assert!(!failed.status.success());
            assert!(String::from_utf8_lossy(&failed.stderr).contains(
                "native executable paths or declared resume proof could not be verified"
            ));
            assert!(!capture.with_extension("named").exists());

            let hook_path = home.join("hooks.json");
            let generated_hooks = fs::read(&hook_path).unwrap();
            let wrong_session_relay = Command::new("jq")
                .args([
                    "-e",
                    "--arg",
                    "expected",
                    &format!(" '{relay_arg}'"),
                    "--arg",
                    "wrong",
                    " '/usr/bin/false'",
                    r#".hooks.SessionStart[0].hooks[0].command |= (
                        if endswith($expected) then rtrimstr($expected) + $wrong
                        else error("fixture must replace the configured SessionStart Relay argument")
                        end)"#,
                ])
                .arg(&hook_path)
                .output()
                .unwrap();
            assert!(wrong_session_relay.status.success());
            fs::write(&hook_path, wrong_session_relay.stdout).unwrap();
            let capture = root.join("wrong-session-start-relay.args");
            let failed = launch(&capture, None).output().unwrap();
            assert!(!failed.status.success());
            assert!(String::from_utf8_lossy(&failed.stderr)
                .contains("native relay hooks do not match the pinned Relay executable"));
            assert!(!capture.exists());
            fs::write(&hook_path, generated_hooks).unwrap();

            fs::remove_file(&relay_link).unwrap();
            symlink("/usr/bin/false", &relay_link).unwrap();
            let capture = root.join("wrong-relay-link.args");
            let failed = launch(&capture, None).output().unwrap();
            assert!(!failed.status.success());
            assert!(String::from_utf8_lossy(&failed.stderr)
                .contains("role-private Relay pin is invalid"));
            assert!(!capture.exists());

            let relay_settings = fs::read_to_string(&relay_marker).unwrap();
            fs::write(
                &relay_marker,
                relay_settings.replace(relay_arg, "/usr/bin/false"),
            )
            .unwrap();
            let capture = root.join("wrong-relay-hook.args");
            let failed = launch(&capture, None).output().unwrap();
            assert!(!failed.status.success());
            assert!(String::from_utf8_lossy(&failed.stderr)
                .contains("native relay hooks do not match the pinned Relay executable"));
            assert!(!capture.exists());

            fs::remove_file(&relay_marker).unwrap();
            fs::remove_file(&relay_link).unwrap();
            let bootstrap = role_bin.join("codex-bash-env");
            let previous = fs::read_to_string(&bootstrap).unwrap()
                .replace("builtin unset -f agent-msg 2>/dev/null || :\nbuiltin unalias agent-msg 2>/dev/null || :\n", "")
                .replace("/usr/bin/realpath", "readlink -f --")
                .replace("export IX_BOARD_REQUEST_PROGRAM='AIDLC'\nexport IX_BOARD_REQUEST_LANE='titan:test:worker'\n", "");
            fs::write(bootstrap, previous).unwrap();
            let capture = root.join("legacy-board-pin.args");
            assert!(launch(&capture, Some(THREAD)).status().unwrap().success());
            assert!(capture.with_extension("named").is_file());
            assert!(!capture.with_extension("relay-child").exists());
        }

        // FR-019-AC-7. A grant requires the pins even when neither marker is present.
        if is_lead {
            fs::rename(&role_bin, home.join("saved-role-bin")).unwrap();
            for (mode, thread) in [("start", None), ("resume", Some(THREAD))] {
                let capture = root.join(format!("{label}-without-pins-{mode}.args"));
                let output = launch(&capture, thread)
                    .env("ROLE_TEST_LEGACY", "1")
                    .output()
                    .unwrap();
                if declared_lead {
                    assert!(
                        !output.status.success(),
                        "granted lead {mode} must refuse missing pins"
                    );
                    assert!(String::from_utf8_lossy(&output.stderr)
                        .contains("The declared code-lead Board pin is unavailable"));
                    assert!(
                        !capture.exists(),
                        "Codex must not start for a granted home without pins"
                    );
                    assert!(!capture.with_extension("named").exists());
                } else {
                    assert!(
                        output.status.success(),
                        "ungranted lead {mode} may use its legacy home: {}",
                        String::from_utf8_lossy(&output.stderr)
                    );
                    assert!(capture.with_extension("named").is_file());
                    assert!(!capture.with_extension("receipt").exists());
                }
            }
        }

        if role != "reviewer" {
            continue;
        }
        let bootstrap = role_bin.join("codex-bash-env");
        let alias = root.join("private-startup-alias");
        symlink(&bootstrap, &alias).unwrap();
        for (mode, overridden) in [
            ("suppressed", Path::new("")),
            ("self-alias", alias.as_path()),
        ] {
            let capture = root.join(format!("{mode}.args"));
            assert!(launch(&capture, None)
                .env("CODEX_ROLE_INHERITED_BASH_ENV", overridden)
                .status()
                .unwrap()
                .success());
            assert!(capture.with_extension("named").is_file());
        }

        let role_board = role_bin.join("ix-board");
        fs::remove_file(&role_board).unwrap();
        symlink("/usr/bin/false", &role_board).unwrap();
        fs::write(role_bin.join("codex-bash-env.board"), "/usr/bin/false\n").unwrap();
        let capture = root.join("mismatched-stop.args");
        let failed = launch(&capture, None).output().unwrap();
        assert!(!failed.status.success());
        assert!(String::from_utf8_lossy(&failed.stderr)
            .contains("native Stop hook does not match the pinned Board"));
        assert!(!capture.exists());

        fs::remove_dir_all(&role_bin).unwrap();
        let legacy_config = home.join(".bash_env");
        fs::write(&legacy_config, "# original startup\n").unwrap();
        let upgrade = launcher_command()
            .arg("setup")
            .arg(&home)
            .arg(&definition)
            .arg("/usr/bin/false")
            .args(extra_args)
            .arg(&host)
            .output()
            .unwrap();
        assert!(!upgrade.status.success());
        assert!(String::from_utf8_lossy(&upgrade.stderr).contains("Role configuration differs"));
        assert!(!role_bin.exists());
        let capture = root.join("legacy.args");
        assert!(launch(&capture, None)
            .env("ROLE_TEST_LEGACY", "1")
            .env("BASH_ENV", &inherited)
            .status()
            .unwrap()
            .success());
        let environment = fs::read_to_string(capture.with_extension("env")).unwrap();
        assert_eq!(
            environment,
            format!("{lane}\n{}\n{}\n", home.display(), inherited.display())
        );
        assert!(!fs::read_to_string(&capture)
            .unwrap()
            .contains("shell_environment_policy.set.PATH"));
        assert_eq!(
            fs::read_to_string(legacy_config).unwrap(),
            "# original startup\n"
        );
    }
    if setup_only {
        println!("Codex generated role setup: PASS");
    } else {
        println!("Codex generated prompt and effective role launch configuration: PASS");
    }
}

fn expected_prompt(
    launcher: &Path,
    role: &str,
    program: &str,
    lane: &str,
    declared_lead: bool,
) -> String {
    let repo = launcher.parent().unwrap().parent().unwrap().display();
    let skill = if role == "code_lead" {
        "code-lead"
    } else {
        role
    };
    let mut prompt = format!(
        "You are the {role} for program {program} in lane {lane}. Read {repo}/skills/{skill}/SKILL.md and the FR-019 role-turn contract at {repo}/spec/functional/FR-019-role-turn-state-machine.md. Follow the role guidance to report current ROLE_STATE and the required ticket HALT declaration at the end of a turn."
    );
    if declared_lead {
        prompt.push_str(" For spawn_agent, set message to one JSON object with exactly format=aidlc-child-dispatch/1, kind=delivery or audit, tickets=[...], and task=...; delivery names one in-scope ticket and audit names a unique in-scope list. The native hook records the child ID. To bind a verified live undeclared child, use ix-board lead declare-child-binding --program AIDLC --lane titan:test:worker --child-id UUID with the same JSON object on stdin.");
    }
    prompt
}

fn codex_config(home: &Path, project: &Path, setting: Option<&str>) -> (String, Option<String>) {
    let mut command = Command::new("codex");
    command.args([
        "app-server",
        "--strict-config",
        "-c",
        "chatgpt_base_url=\"http://127.0.0.1:1\"",
    ]);
    if let Some(setting) = setting {
        command.args(["-c", setting]);
    }
    let mut server = command
        .env("CODEX_HOME", home)
        .env("HTTPS_PROXY", "http://127.0.0.1:1")
        .env("https_proxy", "http://127.0.0.1:1")
        .env("NO_PROXY", "")
        .current_dir(project)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdin = server.stdin.as_mut().unwrap();
    stdin.write_all(concat!(
        "{\"id\":1,\"method\":\"initialize\",\"params\":{\"clientInfo\":{\"name\":\"role-fixture\",\"version\":\"1\"}}}\n",
        "{\"method\":\"initialized\"}\n",
    ).as_bytes()).unwrap();
    writeln!(
        stdin,
        r#"{{"id":2,"method":"config/read","params":{{"cwd":{project:?},"includeLayers":true}}}}"#
    )
    .unwrap();
    // ConfigRead exposes the question setting in its raw layers and identifies
    // the winning layer through the setting's origin.
    let response = Command::new("jq")
        .args([
            "-ncer",
            r#"
        first(inputs | select(.id == 2)) | .result as $result |
        $result.origins["tools.experimental_request_user_input.enabled"] as $origin |
        [$result.config.developer_instructions,
         ([$result.layers[]? | select(.name == $origin.name and .version == $origin.version) |
           .config.tools.experimental_request_user_input.enabled] | first | tostring)] | .[]
    "#,
        ])
        .stdin(server.stdout.take().unwrap())
        .output()
        .unwrap();
    let _ = server.kill();
    server.wait().unwrap();
    assert!(
        response.status.success(),
        "config/read could not decode the generated configuration"
    );
    let values = String::from_utf8(response.stdout).unwrap();
    let mut values = values.lines();
    let prompt = values.next().unwrap().to_owned();
    let setting = values
        .next()
        .filter(|value| *value != "null")
        .map(str::to_owned);
    (prompt, setting)
}
