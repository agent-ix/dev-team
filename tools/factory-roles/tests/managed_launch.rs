//! The managed launch path: the real generator installs the role home and the
//! built `factory-roles` binary reads it back. The pinned `ix-board` and
//! `agent-msg` and the `herdr` on PATH are stand-ins, so these tests show the
//! launcher's decisions and no working connection to Board, Relay or Herdr.
//! The `ix-board` and `agent-msg` on PATH always fail.

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const LANE: &str = "titan:dev:auditor";
const ROLE: &str = "performance_auditor";
const SUBJECT: &str = "m25/audit";

struct Lab {
    root: tempfile::TempDir,
}

impl Lab {
    fn new() -> Self {
        let lab = Self {
            root: tempfile::tempdir().unwrap(),
        };
        let bin = lab.path("bin");
        fs::create_dir(&bin).unwrap();
        fs::create_dir(lab.path("path")).unwrap();
        fs::create_dir(lab.path("host")).unwrap();
        fs::write(lab.path("host/auth.json"), "{}\n").unwrap();
        fs::write(lab.path("host/auth.lock"), "").unwrap();
        fs::write(lab.path("herdr-session"), "").unwrap();
        for unpinned in ["path/ix-board", "path/agent-msg"] {
            lab.script(unpinned, "exit 1");
        }
        lab.script(
            "path/herdr",
            "printf '%s\\n' '{\"running\":true,\"compatible\":true,\"socket\":\"/fixture/herdr.sock\"}'",
        );
        lab.script("bin/agent-msg", &format!("echo '{LANE}  (location)'"));
        lab.binding("audit-case-revision");
        lab
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().canonicalize().unwrap().join(name)
    }

    fn script(&self, name: &str, body: &str) {
        let path = self.path(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    }

    /// The Board M12 reply, with the case revision under test.
    fn binding(&self, case_revision: &str) {
        let reference = |kind: &str, issuer: &str, id: &str| json!({"kind": kind, "issuer": issuer, "issued_id": id});
        let assignment = reference("assignment", "Board", "audit-order");
        let binding = json!({
            "assignment": assignment,
            "assignment_revision": "order-1",
            "case": reference("case", "Board", "audit-1"),
            "case_revision": case_revision,
            "role_definition": reference("RoleDefinition", "Board", ROLE),
            "role_definition_revision": "role-1",
            "task_kind_definition": reference("TaskKindDefinition", "Board", "load-audit"),
            "task_kind_definition_revision": "kind-1",
            "assignment_epoch": {"assignment": assignment, "epoch": 3},
            "program_revision": {
                "subject": reference("program", "Board", "AIDLC"),
                "revision": "program-1",
            },
        });
        self.script("bin/ix-board", &format!("echo '{binding}'"));
    }

    fn generator() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../scripts/codex-role-lane")
            .canonicalize()
            .unwrap()
    }

    fn declaration(&self, hooks: &[&str]) -> Value {
        let home = self.path("home");
        let digest: String = Sha256::digest(fs::read(Self::generator()).unwrap())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let generator = json!({
            "issuer": "dev-team/launcher",
            "id": "codex-role-lane",
            "revision": format!("sha256:{digest}"),
        });
        let record =
            |id: &str, revision: &str| json!({"issuer": "Board", "id": id, "revision": revision});
        json!({
            "occurrence": {"issuer": "dev-team/launcher", "id": "audit-launch"},
            "subject": SUBJECT,
            "revision": "none",
            "version": 1,
            "body": {
                "scope": {
                    "program": record("AIDLC", "program-1"),
                    "role": record(ROLE, "role-1"),
                    "profile": {
                        "issuer": "dev-team/launcher",
                        "id": "codex",
                        "revision": generator["revision"],
                    },
                    "lane": LANE,
                    "assignment": {"Assigned": {
                        "order": record("audit-order", "order-1"),
                        "epoch": "3",
                        "task_kind": record("load-audit", "kind-1"),
                        "case": record("audit-1", "audit-case-revision"),
                    }},
                },
                "home": {
                    "location": home,
                    "sessions": home.join("sessions"),
                    "board": self.path("bin/ix-board"),
                    "relay": self.path("bin/agent-msg"),
                    "hooks": hooks,
                    "generator": generator,
                },
                "route": "Start",
                "preparation_bound": 30,
            },
        })
    }

    fn run(&self, arguments: &[&Path], input: &Value) -> Output {
        let path = std::env::join_paths(
            [self.path("path")]
                .into_iter()
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
        )
        .unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_factory-roles"))
            .args(arguments)
            .env("PATH", path)
            .env_remove("BASH_ENV")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn setup(&self, input: &Value) -> Output {
        let definition = self.path("definition.json");
        fs::write(
            &definition,
            json!({
                "role": ROLE,
                "program": "AIDLC",
                "lane": LANE,
                "hooks": ["board_stop", "herdr_session", "relay"],
            })
            .to_string(),
        )
        .unwrap();
        self.run(
            &[
                Path::new("managed-setup"),
                &self.path("journal.sqlite"),
                &Self::generator(),
                &definition,
                &self.path("bin/ix-board"),
                &self.path("bin/agent-msg"),
                &self.path("herdr-session"),
                &self.path("host"),
            ],
            input,
        )
    }

    fn managed(&self, id: &str, revision: &str, body: Value) -> Output {
        self.run(
            &[Path::new("managed"), &self.path("journal.sqlite")],
            &json!({
                "occurrence": {"issuer": "dev-team/launcher", "id": id},
                "subject": SUBJECT,
                "revision": revision,
                "version": 1,
                "body": body,
            }),
        )
    }
}

const GRANTS: [&str; 3] = ["board_stop", "herdr_session", "relay"];

fn refused(output: &Output, reason: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains(reason), "{stderr}");
}

#[test]
#[trace("FR-1577-AC-1", "FR-019-AC-7")]
fn a_new_role_is_installed_admitted_and_prepared_then_stops_at_runtime() {
    let lab = Lab::new();
    let declaration = lab.declaration(&GRANTS);
    for _ in 0..2 {
        let output = lab.setup(&declaration);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let hooks = fs::read_to_string(lab.path("home/hooks.json")).unwrap();
    assert!(!hooks.contains("--role-state"));

    // Dispatch needs Runtime's evidence, which has no reachable owner.
    refused(
        &lab.managed(
            "spent-elsewhere",
            "m25-local/1",
            json!({"SeatReserved": {"issuer": "ix-runtime/M27", "id": "seat", "revision": "1"}}),
        ),
        "unavailable",
    );
}

#[test]
#[trace("FR-1577-AC-1", "FR-1577-AC-6")]
fn admission_refuses_what_the_launcher_or_board_does_not_read_back() {
    // The declaration grants less than the installation holds.
    let lab = Lab::new();
    refused(
        &lab.setup(&lab.declaration(&["board_stop"])),
        "does not match",
    );

    let lab = Lab::new();
    lab.script("bin/agent-msg", "echo 'titan:dev:other  (location)'");
    refused(&lab.setup(&lab.declaration(&GRANTS)), "wrong authority");

    let lab = Lab::new();
    lab.binding("successor-revision");
    refused(&lab.setup(&lab.declaration(&GRANTS)), "does not match");

    let lab = Lab::new();
    lab.script("bin/ix-board", "exit 1");
    refused(&lab.setup(&lab.declaration(&GRANTS)), "unavailable");
}

#[test]
#[trace("FR-1577-AC-1")]
fn a_changed_hook_file_or_pin_is_not_the_installed_home() {
    let lab = Lab::new();
    let declaration = lab.declaration(&GRANTS);
    assert!(lab.setup(&declaration).status.success());
    let admission =
        |revision: &str, id: &str| lab.managed(id, revision, json!("AssignedAdmission"));

    let hook_file = lab.path("home/hooks.json");
    let original = fs::read_to_string(&hook_file).unwrap();
    let mut added: Value = serde_json::from_str(&original).unwrap();
    added["hooks"]["PreToolUse"] =
        json!([{"hooks": [{"type": "command", "command": "true", "timeout": 1}]}]);
    fs::write(&hook_file, added.to_string()).unwrap();
    refused(&admission("m25-local/1", "added-hook"), "does not match");
    fs::write(&hook_file, original).unwrap();

    let link = lab.path("home/.role-bin/ix-board");
    fs::remove_file(&link).unwrap();
    symlink(lab.path("path/herdr"), &link).unwrap();
    refused(&admission("m25-local/1", "moved-pin"), "does not match");
    fs::remove_file(&link).unwrap();
    symlink(lab.path("bin/ix-board"), &link).unwrap();

    // Restored, the assigned admission is recorded and its seat request is
    // held for Runtime, which has no reachable owner.
    refused(&admission("m25-local/1", "restored"), "unavailable");
    refused(&admission("m25-local/1", "after"), "superseded");
}
