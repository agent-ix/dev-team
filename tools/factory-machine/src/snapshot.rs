//! Private Quire inputs materialized from exact Git objects.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::quire::{CorpusIndex, Repository, frontmatter, input, output, qualify};
use crate::{Code, Finding};

#[derive(Debug)]
pub(crate) struct Snapshot {
    _directory: tempfile::TempDir,
    pub(crate) roots: BTreeMap<String, PathBuf>,
    pub(crate) index: CorpusIndex,
}

pub(crate) fn pinned_git(root: &Path) -> Command {
    let mut git = Command::new("git");
    git.arg("--no-replace-objects").arg("-C").arg(root);
    git
}

pub(crate) fn checked_artifact_path(path: &Path) -> bool {
    path.to_str().is_some_and(|text| {
        text.split('/').all(|part| {
            !matches!(part, "" | "." | "..")
                && !part.eq_ignore_ascii_case(".git")
                && !part
                    .chars()
                    .any(|character| character.is_control() || matches!(character, '\\' | ':'))
        })
    })
}

fn object_id(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl Snapshot {
    pub(crate) fn load(repositories: &[Repository]) -> Result<Self, Finding> {
        let directory = tempfile::Builder::new()
            .prefix("factory-spec-")
            .tempdir()
            .map_err(|error| input("corpus snapshot", error))?;
        let mut roots = BTreeMap::new();
        let mut index = CorpusIndex::new();
        for (number, repo) in repositories.iter().enumerate() {
            let root = directory.path().join(number.to_string());
            if root.to_str().is_none() || roots.contains_key(&repo.identity) {
                return Err(input(
                    &repo.identity,
                    "unrepresentable or duplicate snapshot member",
                ));
            }
            materialize(repo, &root, &mut index)?;
            roots.insert(repo.identity.clone(), root);
        }
        Ok(Self {
            _directory: directory,
            roots,
            index,
        })
    }

    pub(crate) fn diagnostic(&self, mut detail: String) -> String {
        for (identity, root) in &self.roots {
            detail = detail.replace(&format!("{}/", root.display()), &format!("{identity}:"));
        }
        detail
    }
}

fn materialize(
    repo: &Repository,
    destination: &Path,
    index: &mut CorpusIndex,
) -> Result<(), Finding> {
    if !object_id(&repo.revision) {
        return Err(input(&repo.identity, "expected a full Git commit ID"));
    }
    let tree = output(
        pinned_git(&repo.root).args(["ls-tree", "-r", "-z", &repo.revision, "--", "spec"]),
        &repo.identity,
    )?;
    let tree = String::from_utf8(tree).map_err(|error| input(&repo.identity, error))?;
    fs::create_dir_all(destination.join("spec")).map_err(|error| input(&repo.identity, error))?;
    let mut blobs = pinned_git(&repo.root)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| input(&repo.identity, error))?;
    let result = (|| {
        let mut requests = blobs
            .stdin
            .take()
            .ok_or_else(|| input(&repo.identity, "missing Git blob input pipe"))?;
        let mut responses = BufReader::new(
            blobs
                .stdout
                .take()
                .ok_or_else(|| input(&repo.identity, "missing Git blob output pipe"))?,
        );
        for entry in tree.split_terminator('\0') {
            let (metadata, relative) = entry
                .split_once('\t')
                .ok_or_else(|| input(&repo.identity, "invalid Git tree entry"))?;
            let path = Path::new(relative);
            let label = format!("{}:{relative}", repo.identity);
            if !checked_artifact_path(path) || !path.starts_with("spec") {
                return Err(input(label, "unsafe or unrepresentable specification path"));
            }
            let mut fields = metadata.split_whitespace();
            if !matches!(fields.next(), Some("100644" | "100755")) || fields.next() != Some("blob")
            {
                return Err(input(
                    label,
                    "specification path must be a regular Git blob",
                ));
            }
            let id = fields
                .next()
                .filter(|id| object_id(id))
                .ok_or_else(|| input(&label, "invalid Git blob ID"))?;
            let target = destination.join(path);
            let parent = target
                .parent()
                .ok_or_else(|| input(&label, "specification path has no parent"))?;
            fs::create_dir_all(parent).map_err(|error| input(&label, error))?;
            let mut file = File::options()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|error| input(&label, error))?;
            copy_blob(id, &mut requests, &mut responses, &mut file)
                .map_err(|error| input(&label, error))?;
            if path
                .extension()
                .is_some_and(|ext| matches!(ext.to_str(), Some("md" | "markdown")))
            {
                let source = fs::read_to_string(&target).map_err(|error| input(&label, error))?;
                if let Some(front) = frontmatter(&source) {
                    let parsed: BTreeMap<String, Value> =
                        yaml_serde::from_str(&front).map_err(|error| input(&label, error))?;
                    if let (Some(id), Some(kind)) = (
                        parsed.get("id").and_then(Value::as_str),
                        parsed.get("type").and_then(Value::as_str),
                    ) {
                        index
                            .entry(qualify(&repo.identity, id))
                            .or_default()
                            .push(kind.into());
                    }
                }
            }
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = blobs.kill();
    }
    let status = blobs.wait().map_err(|error| input(&repo.identity, error));
    result?;
    if !status?.success() {
        return Err(Finding::new(
            Code::Input,
            &repo.identity,
            0,
            "Git blob command failed",
        ));
    }
    Ok(())
}

fn copy_blob(
    id: &str,
    requests: &mut impl Write,
    responses: &mut impl BufRead,
    file: &mut File,
) -> io::Result<()> {
    writeln!(requests, "{id}")?;
    requests.flush()?;
    let mut header = String::new();
    responses.read_line(&mut header)?;
    let mut fields = header.split_whitespace();
    if fields.next() != Some(id) || fields.next() != Some("blob") {
        return Err(io::Error::other(
            "Git did not return the requested blob object",
        ));
    }
    let length = fields
        .next()
        .and_then(|field| field.parse::<u64>().ok())
        .ok_or_else(|| io::Error::other("Git did not return a blob size"))?;
    if io::copy(&mut (&mut *responses).take(length), file)? != length {
        return Err(io::Error::other("incomplete Git blob object"));
    }
    let mut separator = [0; 1];
    responses.read_exact(&mut separator)?;
    if separator != [b'\n'] {
        return Err(io::Error::other("invalid Git blob separator"));
    }
    Ok(())
}
