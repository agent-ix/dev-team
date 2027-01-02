//! M25 readbacks the dev-team launcher owns, plus the Board M12 assignment read.
//!
//! The installed role home, the caller's lane identity, the Herdr pane and the
//! Board assignment are read from their owners. Runtime M26/M27 and Relay M16
//! reads have no connection a dev-team process can open, so any event that
//! needs them is refused.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_factory_contracts::identity::{QualifiedRef, SubjectRevision};
use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    Input, Record, Refusal,
    launch::{Assignment, Declaration, Event, Evidence, Home, Native, Scope, State},
    launch_store::{M25DeclarationAuthorization, M25PeerReadbacks},
    worktree_owner::{BoardCliCaseBindingReadbackV2, CaseBindingReadbackV2},
};

/// Roles for which `ix-board lead stop` accepts a role-state declaration.
const ROLE_STATE_ROLES: [&str; 4] = ["coordinator", "code_lead", "coder", "reviewer"];
const GRANTS: [&str; 4] = ["board_stop", "child_dispatch", "herdr_session", "relay"];

/// The launcher's owner reads. Board and Relay identity reads run the
/// executables pinned in the verified role home; Herdr has no role pin.
#[derive(Clone, Debug)]
pub struct LauncherOwner {
    pub herdr: PathBuf,
}

impl Default for LauncherOwner {
    fn default() -> Self {
        Self {
            herdr: "herdr".into(),
        }
    }
}

/// The role declaration installed in the home by `codex-role-lane setup`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    role: String,
    program: String,
    lane: String,
    hooks: Vec<String>,
    #[serde(rename = "socket")]
    _socket: String,
}

/// The generator's private Relay pin.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RelayPin {
    association: String,
    launcher: String,
    relay: String,
}

fn text(path: &Path) -> Result<String, Refusal> {
    let metadata = fs::symlink_metadata(path).map_err(|_| Refusal::Unknown)?;
    if !metadata.is_file() {
        return Err(Refusal::Scope);
    }
    fs::read_to_string(path).map_err(|_| Refusal::Unknown)
}

fn string(path: &Path) -> Result<String, Refusal> {
    path.to_str().map(str::to_owned).ok_or(Refusal::Scope)
}

/// An owned directory that no other user can enter.
fn private_directory(path: &Path) -> Result<(), Refusal> {
    let metadata = fs::symlink_metadata(path).map_err(|_| Refusal::Unknown)?;
    if !metadata.is_dir() || metadata.permissions().mode() & 0o077 != 0 {
        return Err(Refusal::Scope);
    }
    Ok(())
}

/// The pin a role-private link names, once it resolves to an executable file.
fn pinned_executable(link: &Path) -> Result<String, Refusal> {
    let pin = fs::read_link(link).map_err(|_| Refusal::Unknown)?;
    if !pin.is_absolute() {
        return Err(Refusal::Scope);
    }
    let target = fs::metadata(link).map_err(|_| Refusal::Unknown)?;
    if !target.is_file() || target.permissions().mode() & 0o111 == 0 {
        return Err(Refusal::Scope);
    }
    string(&pin)
}

fn word(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn handler(command: &str, timeout: u32) -> Value {
    json!({"type": "command", "command": command, "timeout": timeout})
}

/// The whole hook file the generator writes for these grants and pins.
fn granted_hooks(definition: &Definition, board: &str, pin: &RelayPin) -> Value {
    let Definition {
        role,
        program,
        lane,
        hooks,
        ..
    } = definition;
    let child = hooks.iter().any(|hook| hook == "child_dispatch");
    let mut stop = format!(
        "{} lead stop --program {program} --lane {} --enforce --require-halt",
        word(board),
        word(lane)
    );
    if ROLE_STATE_ROLES.contains(&role.as_str()) {
        stop.push_str(" --role-state ");
        stop.push_str(role);
    }
    let relay = handler(&format!("{} hook codex", word(&pin.relay)), 2);
    let mut session_start = format!(
        "bash {} session-start {} {}",
        word(&pin.launcher),
        word(&pin.association),
        word(&pin.relay)
    );
    if child {
        for argument in [board, program.as_str(), lane.as_str()] {
            session_start.push(' ');
            session_start.push_str(&word(argument));
        }
    }
    let mut post = vec![json!({"hooks": [relay]})];
    let mut installed = json!({
        "Stop": [{"hooks": [relay, handler(&stop, 8)]}],
        "SessionStart": [{"hooks": [handler(&session_start, 7)]}],
        "UserPromptSubmit": [{"hooks": [relay]}],
    });
    if child {
        let command = handler(
            &format!(
                "{} lead child-hook --program {program} --lane {}",
                word(board),
                word(lane)
            ),
            8,
        );
        let matched = |matcher: &str| json!({"matcher": matcher, "hooks": [command]});
        let paired = [
            "spawn_agent",
            "multi_agent_v1close_agent",
            "multi_agent_v1resume_agent",
        ];
        post.extend(paired.iter().map(|matcher| matched(matcher)));
        installed["PreToolUse"] = paired
            .iter()
            .chain(&["multi_agent_v1send_input"])
            .map(|matcher| matched(matcher))
            .collect();
    }
    installed["PostToolUse"] = Value::Array(post);
    json!({ "hooks": installed })
}

impl LauncherOwner {
    /// Read one installed role home. Only a home with the Board and Relay pins
    /// and exactly the hooks its grants permit is returned.
    #[implements("FR-1577-AC-1")]
    fn installed(&self, location: &str) -> Result<(Definition, Home), Refusal> {
        let root = Path::new(location);
        if fs::canonicalize(root).map_err(|_| Refusal::Unknown)? != root {
            return Err(Refusal::Scope);
        }
        private_directory(root)?;
        let sessions = root.join("sessions");
        private_directory(&sessions)?;
        let definition: Definition =
            serde_json::from_str(&text(&root.join(".codex-role-lane.json"))?)
                .map_err(|_| Refusal::Scope)?;
        let hooks: BTreeSet<String> = definition.hooks.iter().cloned().collect();
        if hooks.len() != definition.hooks.len()
            || !hooks.iter().all(|hook| GRANTS.contains(&hook.as_str()))
            || !["board_stop", "herdr_session", "relay"]
                .iter()
                .all(|grant| hooks.contains(*grant))
            || (hooks.contains("child_dispatch") && definition.role != "code_lead")
        {
            return Err(Refusal::Scope);
        }
        let bin = root.join(".role-bin");
        private_directory(&bin)?;
        let board = pinned_executable(&bin.join("ix-board"))?;
        let relay = pinned_executable(&bin.join("agent-msg"))?;
        if text(&bin.join("codex-bash-env.board"))?.trim_end_matches('\n') != board {
            return Err(Refusal::Scope);
        }
        let pin: RelayPin = serde_json::from_str(&text(&bin.join("codex-bash-env.relay"))?)
            .map_err(|_| Refusal::Scope)?;
        if pin.relay != relay {
            return Err(Refusal::Scope);
        }
        let installed: Value =
            serde_json::from_str(&text(&root.join("hooks.json"))?).map_err(|_| Refusal::Scope)?;
        if installed != granted_hooks(&definition, &board, &pin) {
            return Err(Refusal::Scope);
        }
        let generator = fs::read(&pin.launcher).map_err(|_| Refusal::Unknown)?;
        let mut revision = String::from("sha256:");
        for byte in Sha256::digest(generator) {
            write!(revision, "{byte:02x}").map_err(|_| Refusal::Unknown)?;
        }
        let home = Home {
            location: location.to_owned(),
            sessions: string(&sessions)?,
            board,
            relay,
            hooks,
            generator: Record {
                issuer: "dev-team/launcher".into(),
                id: "codex-role-lane".into(),
                revision,
            },
        };
        Ok((definition, home))
    }

    fn output(executable: &Path, arguments: &[&str]) -> Result<String, Refusal> {
        let output = Command::new(executable)
            .args(arguments)
            .output()
            .map_err(|_| Refusal::Unknown)?;
        if !output.status.success() {
            return Err(Refusal::Unknown);
        }
        String::from_utf8(output.stdout).map_err(|_| Refusal::Unknown)
    }

    fn herdr_result(&self, arguments: &[&str]) -> Result<Value, Refusal> {
        let mut reply: Value = serde_json::from_str(&Self::output(&self.herdr, arguments)?)
            .map_err(|_| Refusal::Unknown)?;
        Ok(reply["result"].take())
    }

    /// Check a scope against the installed declaration, this process's verified
    /// lane identity and the Board M12 assignment. Board answers only the
    /// assigned lane. Idle scope needs a verified joint absence of assignment
    /// and case, which Board does not publish.
    #[implements("FR-1577-AC-6")]
    fn assigned_scope(
        &self,
        scope: &Scope,
        definition: &Definition,
        home: &Home,
    ) -> Result<(), Refusal> {
        let native_profile = Record {
            issuer: "dev-team/launcher".into(),
            id: "codex".into(),
            revision: home.generator.revision.clone(),
        };
        if scope.program.id != definition.program
            || scope.role.id != definition.role
            || scope.lane != definition.lane
            || scope.profile != native_profile
        {
            return Err(Refusal::Scope);
        }
        let identity = Self::output(Path::new(&home.relay), &["whoami"])?;
        if identity.split_whitespace().next() != Some(scope.lane.as_str()) {
            return Err(Refusal::Authority);
        }
        let Assignment::Assigned {
            order,
            epoch,
            task_kind,
            case,
        } = &scope.assignment
        else {
            return Err(Refusal::Unknown);
        };
        let reference = |kind: &str, record: &Record| QualifiedRef {
            kind: kind.into(),
            issuer: record.issuer.clone(),
            issued_id: record.id.clone(),
        };
        let assignment = reference("assignment", order);
        let selected = SubjectRevision {
            subject: reference("case", case),
            revision: case.revision.clone(),
        };
        let binding =
            BoardCliCaseBindingReadbackV2::with_executable(&definition.program, &home.board)
                .case_binding_readback_v2(&assignment, &selected)?;
        let program = binding.program_revision.as_ref().ok_or(Refusal::Unknown)?;
        if binding.assignment != assignment
            || binding.assignment_revision != order.revision
            || binding.case != selected.subject
            || binding.case_revision != selected.revision
            || binding.role_definition != reference("RoleDefinition", &scope.role)
            || binding.role_definition_revision != scope.role.revision
            || binding.task_kind_definition != reference("TaskKindDefinition", task_kind)
            || binding.task_kind_definition_revision != task_kind.revision
            || binding.assignment_epoch.epoch.to_string() != *epoch
            || program.subject.issuer != scope.program.issuer
            || program.subject.issued_id != scope.program.id
            || program.revision != scope.program.revision
        {
            return Err(Refusal::Scope);
        }
        Ok(())
    }

    /// Read the named pane from Herdr: it must sit in the lane's workspace and
    /// tab, hold this thread and run this Codex process.
    #[implements("FR-1577-AC-7")]
    fn current_pane(&self, lane: &str, native: &Native) -> Result<(), Refusal> {
        let mut address = lane.split(':').skip(1);
        let (Some(workspace), Some(tab)) = (address.next(), address.next()) else {
            return Err(Refusal::Scope);
        };
        let snapshot = self.herdr_result(&["api", "snapshot"])?;
        let snapshot = &snapshot["snapshot"];
        let find = |list: &str, key: &str, value: &Value| {
            snapshot[list]
                .as_array()
                .and_then(|entries| entries.iter().find(|entry| entry[key] == *value))
        };
        let pane = find("panes", "pane_id", &json!(native.pane)).ok_or(Refusal::Scope)?;
        let in_workspace = find("workspaces", "workspace_id", &pane["workspace_id"])
            .is_some_and(|entry| entry["label"] == workspace);
        let in_tab = find("tabs", "tab_id", &pane["tab_id"]).is_some_and(|entry| {
            entry["label"] == tab && entry["workspace_id"] == pane["workspace_id"]
        });
        if !in_workspace || !in_tab {
            return Err(Refusal::Scope);
        }
        let agent = self.herdr_result(&["agent", "get", &native.pane])?;
        let agent = &agent["agent"];
        let session = &agent["agent_session"];
        if agent["pane_id"] != native.pane.as_str()
            || agent["agent"] != "codex"
            || session["source"] != "herdr:codex"
            || session["kind"] != "id"
            || session["value"] != native.thread.as_str()
        {
            return Err(Refusal::Scope);
        }
        let processes = self.herdr_result(&["pane", "process-info", "--pane", &native.pane])?;
        let codex: Vec<&Value> = processes["process_info"]["foreground_processes"]
            .as_array()
            .ok_or(Refusal::Unknown)?
            .iter()
            .filter(|process| process["name"] == "codex")
            .collect();
        match codex.as_slice() {
            [process]
                if process["pid"]
                    .as_u64()
                    .is_some_and(|pid| native.process == pid.to_string()) =>
            {
                Ok(())
            }
            _ => Err(Refusal::Scope),
        }
    }
}

impl M25DeclarationAuthorization for LauncherOwner {
    /// The returned home is the installed one, so a declaration that differs
    /// from the installation is recorded as the M25-T02 refusal.
    #[implements("FR-1577-AC-1")]
    fn qualify_declaration(&mut self, input: &Input<Declaration>) -> Result<Declaration, Refusal> {
        let (definition, home) = self.installed(&input.body.home.location)?;
        // A pin the declaration does not name is never run; the differing home
        // alone refuses the declaration.
        if home == input.body.home {
            self.assigned_scope(&input.body.scope, &definition, &home)?;
        }
        Ok(Declaration {
            home,
            ..input.body.clone()
        })
    }
}

impl M25PeerReadbacks for LauncherOwner {
    /// The launcher's own readbacks and the Board assignment. A native identity
    /// named by the event is compared with the live pane.
    fn board_readback(
        &mut self,
        input: &Input<Event>,
        state: &State,
        evidence: &mut Evidence,
    ) -> Result<(), Refusal> {
        let (definition, home) = self.installed(&state.home.location)?;
        // Only the admitted pins may answer for the assignment.
        if home != state.home {
            return Err(Refusal::Scope);
        }
        self.assigned_scope(&state.scope, &definition, &home)?;
        evidence.observed_home = Some(home);
        evidence.scope = Some(state.scope.clone());
        match &input.body {
            Event::SessionStart(native) => {
                if state.native.as_ref() != Some(native) {
                    return Err(Refusal::Scope);
                }
                self.current_pane(&state.scope.lane, native)?;
                evidence.startup = Some(native.clone());
            }
            Event::AttachAdmission(native)
            | Event::Attached(native)
            | Event::Bound(native)
            | Event::Registered { native, .. }
            | Event::Activated { native, .. }
            | Event::ExistingActivation { native, .. }
            | Event::Relinked { native, .. } => {
                self.current_pane(&state.scope.lane, native)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Runtime's managed owner reads need an authenticated
    /// `ix_runtime::managed_owner::ManagedOwnerTransport` to the enrolled
    /// owner. Runtime publishes none that this process can open.
    fn runtime_readback(
        &mut self,
        input: &Input<Event>,
        _: &State,
        _: &mut Evidence,
    ) -> Result<(), Refusal> {
        launcher_and_board_only(&input.body)
    }

    /// Relay publishes no M16 registration read for this process.
    fn relay_readback(
        &mut self,
        input: &Input<Event>,
        _: &State,
        _: &mut Evidence,
    ) -> Result<(), Refusal> {
        launcher_and_board_only(&input.body)
    }
}

/// Home preparation and the assigned admission request need no peer evidence
/// beyond the launcher and Board reads.
fn launcher_and_board_only(event: &Event) -> Result<(), Refusal> {
    match event {
        Event::HomePrepared(_) | Event::AssignedAdmission => Ok(()),
        _ => Err(Refusal::Unknown),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    /// `herdr` is a stand-in here: the test shows which replies the launcher
    /// accepts, not a live pane.
    #[test]
    #[trace("FR-1577-AC-7")]
    fn current_pane_accepts_only_the_lane_pane_thread_and_process() {
        let directory = tempfile::tempdir().unwrap();
        let herdr = directory.path().join("herdr");
        fs::write(
            &herdr,
            r#"#!/bin/sh
case "$1 $2" in
  'api snapshot') echo '{"result":{"snapshot":{"panes":[{"pane_id":"w1:p1","workspace_id":"w1","tab_id":"t1"}],"workspaces":[{"workspace_id":"w1","label":"dev"}],"tabs":[{"tab_id":"t1","workspace_id":"w1","label":"auditor"}]}}}' ;;
  'agent get') echo '{"result":{"agent":{"pane_id":"w1:p1","agent":"codex","agent_session":{"source":"herdr:codex","kind":"id","value":"thread"}}}}' ;;
  'pane process-info') echo '{"result":{"process_info":{"foreground_processes":[{"pid":7,"name":"codex"}]}}}' ;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(&herdr, fs::Permissions::from_mode(0o700)).unwrap();
        let owner = LauncherOwner { herdr };
        let native = Native {
            thread: "thread".into(),
            pane: "w1:p1".into(),
            process: "7".into(),
            generation: "g1".into(),
            provider_generation: "p1".into(),
        };
        let lane = "titan:dev:auditor";
        assert_eq!(owner.current_pane(lane, &native), Ok(()));
        for other in [
            Native {
                thread: "other".into(),
                ..native.clone()
            },
            Native {
                pane: "w1:p2".into(),
                ..native.clone()
            },
            Native {
                process: "8".into(),
                ..native.clone()
            },
        ] {
            assert_eq!(owner.current_pane(lane, &other), Err(Refusal::Scope));
        }
        assert_eq!(
            owner.current_pane("titan:dev:other", &native),
            Err(Refusal::Scope)
        );
    }
}
