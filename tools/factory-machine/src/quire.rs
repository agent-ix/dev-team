//! Pinned artifact loading through Quire's semantic interface.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{Code, Finding};

/// An immutable Git repository input and the root to expose to Quire.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    /// Organization and repository used to resolve local references.
    pub identity: String,
    /// Repository or corpus member directory.
    pub root: PathBuf,
    /// Full Git object ID of the selected commit.
    pub revision: String,
}

/// Path and expected immutable identity of an artifact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    /// Member of the pinned repository set.
    pub repository: String,
    /// Path relative to the corpus member.
    pub path: PathBuf,
    /// Semantic ID declared in the artifact.
    pub id: String,
    /// Optional exact artifact revision when it differs from the corpus member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}

/// The module directory and observed package version.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
    /// Explicit module directory.
    pub root: PathBuf,
    /// Exact module version declared in the manifest.
    pub version: String,
}

/// Inputs common to all artifact-backed commands.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Corpus {
    /// Quire executable path.
    pub quire: PathBuf,
    /// Expected Quire CLI release version.
    pub cli_version: String,
    /// Expected Quire engine release version.
    pub engine_version: String,
    /// Explicit module roots.
    pub modules: Vec<Module>,
    /// Pinned repositories.
    pub repositories: Vec<Repository>,
    /// Expected approved shared contract artifact.
    pub common_contract: Artifact,
    /// Selected FR-1546 catalogue.
    pub catalogue: Artifact,
    /// Expected shared event envelope artifact.
    pub envelope: Artifact,
}

#[derive(Deserialize)]
struct Version {
    version: String,
}

#[derive(Deserialize)]
struct Provenance {
    cli: Version,
    engine: Version,
}

#[derive(Deserialize)]
pub(crate) struct Document {
    pub(crate) edges: Vec<Edge>,
    pub(crate) semantic: Semantic,
    #[serde(skip)]
    pub(crate) payload_binding: Option<PayloadBinding>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct PayloadBinding {
    pub(crate) event: String,
    pub(crate) version: String,
}

pub(crate) type CorpusIndex = BTreeMap<String, Vec<String>>;

#[derive(Deserialize)]
pub(crate) struct Edge {
    pub(crate) target: String,
    #[serde(rename = "type")]
    pub(crate) kind: String,
}

#[derive(Deserialize)]
pub(crate) struct Semantic {
    pub(crate) model: Option<MachineModel>,
    pub(crate) record: Option<Value>,
    #[serde(default)]
    pub(crate) fields: Vec<Field>,
    #[serde(default)]
    pub(crate) clauses: Vec<Clause>,
    #[serde(default)]
    diagnostics: Vec<Value>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
/// Normalized field type and multiplicity extracted by Quire.
pub struct Field {
    /// Field name.
    pub name: String,
    /// Semantic type and cardinality.
    #[serde(rename = "type")]
    pub shape: FieldShape,
    /// Whether this field carries object identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<bool>,
    /// Whether null is a permitted value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable: Option<bool>,
    /// Human description, excluded from wire compatibility.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Semantic constraints normalized by the pinned Quire engine.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<FieldConstraint>,
}

/// A constraint in the pinned Quire interface.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FieldConstraint {
    /// Semantic kernel constraint kind.
    pub kind: String,
    /// Quire's normalized kind-specific value.
    pub value: Value,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
/// Quire semantic field shape.
pub struct FieldShape {
    /// Exact semantic type.
    pub target: FieldType,
    /// Requiredness and collection semantics.
    pub multiplicity: Multiplicity,
    /// Unit of a quantity when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Precision and scale of an exact decimal when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimal: Option<DecimalPolicy>,
}

/// Quire's exact decimal precision and scale.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DecimalPolicy {
    /// Maximum number of digits.
    pub precision: u64,
    /// Number of fractional digits.
    pub scale: u64,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
/// A Quire kernel scalar or resolved semantic type.
pub struct FieldType {
    /// Type family.
    pub kind: String,
    /// Type name or canonical target.
    pub value: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
/// Quire field cardinality.
pub struct Multiplicity {
    /// Lower bound.
    pub lower: u64,
    /// Inclusive upper bound, if bounded.
    pub upper: Option<u64>,
    /// Collection order matters.
    pub ordered: bool,
    /// Members must be unique.
    pub unique: bool,
}

#[derive(Deserialize)]
pub(crate) struct Clause {
    #[serde(rename = "clauseId")]
    pub(crate) id: String,
}

#[derive(Deserialize)]
pub(crate) struct MachineModel {
    pub(crate) identity: LocatedValue,
    pub(crate) states: Vec<LocatedValue>,
    pub(crate) transitions: Vec<TableRow>,
}

#[derive(Deserialize)]
pub(crate) struct LocatedValue {
    pub(crate) value: String,
    #[serde(rename = "sourceSpan")]
    pub(crate) span: Span,
}

#[derive(Deserialize)]
pub(crate) struct Span {
    #[serde(rename = "startLine")]
    pub(crate) line: usize,
}

#[derive(Deserialize)]
pub(crate) struct TableRow {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) trigger: String,
    pub(crate) guard: Option<String>,
    pub(crate) emits: Option<Value>,
    #[serde(rename = "sourceSpan")]
    pub(crate) span: Span,
}

impl Artifact {
    pub(crate) fn label(&self) -> String {
        format!("{}:{}", self.repository, self.path.display())
    }

    pub(crate) fn semantic_id(&self) -> String {
        qualify(&self.repository, &self.id)
    }
}

pub(crate) fn qualify(repository: &str, target: &str) -> String {
    if target.starts_with("ix://") {
        target.into()
    } else {
        format!("ix://{repository}/{target}")
    }
}

pub(crate) fn relative_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

pub(crate) fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, Finding> {
    let file =
        std::fs::File::open(path).map_err(|error| input(path.display().to_string(), error))?;
    serde_json::from_reader(file).map_err(|error| {
        Finding::new(
            Code::Input,
            path.display().to_string(),
            error.line(),
            error.to_string(),
        )
    })
}

fn input(source: impl Into<String>, reason: impl std::fmt::Display) -> Finding {
    Finding::new(Code::Input, source, 0, reason.to_string())
}

fn output(command: &mut Command, label: &str) -> Result<Vec<u8>, Finding> {
    let result = command.output().map_err(|error| input(label, error))?;
    if !result.status.success() {
        return Err(input(
            label,
            format!(
                "{}: {}",
                result.status,
                String::from_utf8_lossy(&result.stderr).trim()
            ),
        ));
    }
    Ok(result.stdout)
}

impl Corpus {
    /// Verify explicit tool, module and corpus metadata before extraction.
    pub fn check(&self) -> Result<(), Finding> {
        let tool: Provenance = serde_json::from_slice(&output(
            Command::new(&self.quire).arg("provenance"),
            "quire provenance",
        )?)
        .map_err(|error| input("quire provenance", error))?;
        if tool.cli.version != self.cli_version || tool.engine.version != self.engine_version {
            return Err(input(
                "quire provenance",
                format!(
                    "expected CLI {} and engine {}, read {} and {}",
                    self.cli_version, self.engine_version, tool.cli.version, tool.engine.version
                ),
            ));
        }
        if self.modules.is_empty() || self.repositories.is_empty() {
            return Err(input(
                "corpus",
                "explicit modules and repository pins are required",
            ));
        }
        let mut names = BTreeSet::new();
        for module in &self.modules {
            let path = module.root.join("manifest.yaml");
            let bytes =
                std::fs::read(&path).map_err(|error| input(path.display().to_string(), error))?;
            let info: Version = yaml_serde::from_slice(&bytes)
                .map_err(|error| input(path.display().to_string(), error))?;
            if info.version != module.version {
                return Err(input(
                    path.display().to_string(),
                    format!(
                        "expected module version {}, read {}",
                        module.version, info.version
                    ),
                ));
            }
        }
        for repository in &self.repositories {
            let valid_name = repository.identity.split('/').collect::<Vec<_>>();
            if valid_name.len() != 2
                || !valid_name.iter().all(|label| {
                    !label.is_empty()
                        && label.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
                        })
                })
                || !names.insert(&repository.identity)
                || repository.revision.len() != 40
                || !repository
                    .revision
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit())
            {
                return Err(input(
                    &repository.identity,
                    "expected a unique organization/repository and full Git commit ID",
                ));
            }
            output(
                Command::new("git").arg("-C").arg(&repository.root).args([
                    "cat-file",
                    "-e",
                    &format!("{}^{{commit}}", repository.revision),
                ]),
                &repository.identity,
            )?;
        }
        for (artifact, expected) in [
            (&self.common_contract, "ix://agent-ix/dev-team/FR-020"),
            (&self.catalogue, "ix://agent-ix/dev-team/FR-1546"),
            (
                &self.envelope,
                "ix://agent-ix/dev-team/factory-event-envelope",
            ),
        ] {
            if artifact.semantic_id() != expected {
                return Err(input(artifact.label(), format!("expected {expected}")));
            }
            self.read_pinned(artifact)?;
        }
        Ok(())
    }

    /// Get the immutable revision for an artifact's repository.
    pub fn revision<'a>(&'a self, artifact: &'a Artifact) -> Result<&'a str, Finding> {
        let repo = self.repository(&artifact.repository)?;
        let revision = artifact.revision.as_deref().unwrap_or(&repo.revision);
        if revision.len() != 40 || !revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(input(artifact.label(), "expected a full Git commit ID"));
        }
        Ok(revision)
    }

    fn repository(&self, identity: &str) -> Result<&Repository, Finding> {
        self.repositories
            .iter()
            .find(|repo| repo.identity == identity)
            .ok_or_else(|| input(identity, "repository is missing from the pinned corpus"))
    }

    pub(crate) fn pinned_rust_files(
        &self,
        repository: &str,
        root: &Path,
    ) -> Result<Vec<PathBuf>, Finding> {
        let repo = self.repository(repository)?;
        let names = output(
            Command::new("git")
                .arg("-C")
                .arg(&repo.root)
                .args(["ls-tree", "-r", "--name-only", "-z", &repo.revision, "--"])
                .arg(root),
            repository,
        )?;
        let names = String::from_utf8(names).map_err(|error| input(repository, error))?;
        Ok(names
            .split_terminator('\0')
            .map(PathBuf::from)
            .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
            .collect())
    }

    /// Check every specification file exposed to Quire against Git's selected
    /// tree. Read identities from the same verified tree.
    pub(crate) fn spec_index(&self) -> Result<CorpusIndex, Finding> {
        let mut index: CorpusIndex = BTreeMap::new();
        for repo in &self.repositories {
            let tree = output(
                Command::new("git").arg("-C").arg(&repo.root).args([
                    "ls-tree",
                    "-r",
                    "-z",
                    &repo.revision,
                    "--",
                    "spec",
                ]),
                &repo.identity,
            )?;
            let tree = String::from_utf8(tree).map_err(|error| input(&repo.identity, error))?;
            let mut expected = BTreeMap::new();
            for row in tree.split_terminator('\0') {
                let (metadata, path) = row
                    .split_once('\t')
                    .ok_or_else(|| input(&repo.identity, "invalid Git tree entry"))?;
                let mut fields = metadata.split_whitespace();
                if !matches!(fields.next(), Some("100644" | "100755"))
                    || fields.next() != Some("blob")
                {
                    return Err(input(
                        &repo.identity,
                        format!("spec/{path} must be a regular pinned file"),
                    ));
                }
                let hash = fields
                    .next()
                    .ok_or_else(|| input(&repo.identity, "Git tree entry has no blob ID"))?;
                expected.insert(PathBuf::from(path), hash);
            }
            let mut working = BTreeSet::new();
            spec_paths(&repo.root, Path::new("spec"), &mut working)
                .map_err(|error| input(&repo.identity, error))?;
            if let Some(path) = working.iter().find(|path| !expected.contains_key(*path)) {
                return Err(Finding::new(
                    Code::Reference,
                    format!("{}:{}", repo.identity, path.display()),
                    0,
                    "specification file is absent from the selected revision",
                ));
            }
            if let Some(path) = expected.keys().find(|path| !working.contains(*path)) {
                return Err(Finding::new(
                    Code::Reference,
                    format!("{}:{}", repo.identity, path.display()),
                    0,
                    "pinned specification file is absent from the working source",
                ));
            }
            let files: Vec<_> = expected.iter().collect();
            for batch in files.chunks(128) {
                let hashes = output(
                    Command::new("git")
                        .arg("-C")
                        .arg(&repo.root)
                        .args(["hash-object", "--no-filters", "--"])
                        .args(batch.iter().map(|(path, _)| path)),
                    &repo.identity,
                )?;
                let hashes =
                    String::from_utf8(hashes).map_err(|error| input(&repo.identity, error))?;
                if hashes.lines().count() != batch.len() {
                    return Err(input(
                        &repo.identity,
                        "Git returned an incomplete blob inventory",
                    ));
                }
                for ((path, pinned), actual) in batch.iter().zip(hashes.lines()) {
                    let label = format!("{}:{}", repo.identity, path.display());
                    if **pinned != actual {
                        return Err(Finding::new(
                            Code::Reference,
                            label,
                            0,
                            "specification bytes differ from the selected revision",
                        ));
                    }
                    if !path
                        .extension()
                        .is_some_and(|ext| matches!(ext.to_str(), Some("md" | "markdown")))
                    {
                        continue;
                    }
                    let source = std::fs::read_to_string(repo.root.join(path))
                        .map_err(|error| input(&label, error))?;
                    let Some(front) = frontmatter(&source) else {
                        continue;
                    };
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
        Ok(index)
    }

    /// Return source text only when it matches the pinned Git blob.
    pub fn read(&self, artifact: &Artifact) -> Result<String, Finding> {
        let repo = self.repository(&artifact.repository)?;
        let pinned = self.read_pinned(artifact)?;
        if !relative_path(&artifact.path) {
            return Err(input(
                artifact.label(),
                "artifact path must be relative without traversal",
            ));
        }
        let path = repo.root.join(&artifact.path);
        let root = repo
            .root
            .canonicalize()
            .map_err(|error| input(&repo.identity, error))?;
        let actual = path
            .canonicalize()
            .map_err(|error| input(artifact.label(), error))?;
        if !actual.starts_with(root) {
            return Err(input(
                artifact.label(),
                "artifact escapes its repository root",
            ));
        }
        let contents =
            std::fs::read_to_string(&actual).map_err(|error| input(artifact.label(), error))?;
        if contents != pinned {
            return Err(input(
                artifact.label(),
                "working artifact differs from the pinned Git blob",
            ));
        }
        Ok(pinned)
    }

    pub(crate) fn read_pinned(&self, artifact: &Artifact) -> Result<String, Finding> {
        let repo = self.repository(&artifact.repository)?;
        if !relative_path(&artifact.path) {
            return Err(input(
                artifact.label(),
                "artifact path must be relative without traversal",
            ));
        }
        let prefix = output(
            Command::new("git")
                .arg("-C")
                .arg(&repo.root)
                .args(["rev-parse", "--show-prefix"]),
            &repo.identity,
        )?;
        let prefix = String::from_utf8_lossy(&prefix);
        let object = format!(
            "{}:{}{}",
            self.revision(artifact)?,
            prefix.trim_end_matches(['\n', '\r']),
            artifact.path.display()
        );
        let pinned = output(
            Command::new("git")
                .arg("-C")
                .arg(&repo.root)
                .args(["show", &object]),
            &artifact.label(),
        )?;
        String::from_utf8(pinned).map_err(|error| input(artifact.label(), error))
    }

    pub(crate) fn extract(
        &self,
        artifact: &Artifact,
        expected_type: &str,
    ) -> Result<Document, Finding> {
        let source = self.read(artifact)?;
        let front = frontmatter(&source).ok_or_else(|| {
            input(
                artifact.label(),
                "missing or unterminated artifact frontmatter",
            )
        })?;
        let fields: BTreeMap<String, Value> =
            yaml_serde::from_str(&front).map_err(|error| input(artifact.label(), error))?;
        if fields.get("id").and_then(Value::as_str) != Some(&artifact.id)
            || fields.get("type").and_then(Value::as_str) != Some(expected_type)
        {
            return Err(input(
                artifact.label(),
                format!("expected {expected_type} artifact {}", artifact.id),
            ));
        }
        let mut command = Command::new(&self.quire);
        command.args(["--diagnostics-format", "json", "extract", "--semantic"]);
        for module in &self.modules {
            command.arg("--module").arg(&module.root);
        }
        for repo in &self.repositories {
            command.args([
                "--repo",
                &format!("{}={}", repo.identity, repo.root.display()),
            ]);
        }
        command.arg(
            self.repository(&artifact.repository)?
                .root
                .join(&artifact.path),
        );
        self.spec_index()?;
        let mut document: Document =
            serde_json::from_slice(&output(&mut command, &artifact.label())?)
                .map_err(|error| input(artifact.label(), error))?;
        if let Some(finding) = document.semantic.diagnostics.iter().find(|entry| {
            entry
                .get("severity")
                .and_then(Value::as_str)
                .is_none_or(|severity| severity.eq_ignore_ascii_case("error"))
        }) {
            return Err(Finding::new(
                Code::Declaration,
                artifact.label(),
                0,
                finding.to_string(),
            ));
        }
        // Quire can shorten an explicitly qualified edge to its final
        // component. Keep the authored reference for resolution.
        let authored = fields
            .get("relationships")
            .map_or_else(
                || Ok(Vec::<Edge>::new()),
                |value| serde_json::from_value(value.clone()),
            )
            .map_err(|error| input(artifact.label(), error))?;
        for edge in authored
            .iter()
            .filter(|edge| matches!(edge.kind.as_str(), "consumes" | "raises" | "uses_envelope"))
        {
            let short = edge.target.rsplit('/').next().unwrap_or(&edge.target);
            if !document.edges.iter().any(|extracted| {
                extracted.kind == edge.kind
                    && (extracted.target == edge.target || extracted.target == short)
            }) {
                return Err(Finding::new(
                    Code::Reference,
                    artifact.label(),
                    0,
                    format!("Quire omitted {} {}", edge.kind, edge.target),
                ));
            }
        }
        self.spec_index()?;
        document.edges = authored;
        document.payload_binding = fields
            .get("factory_payload")
            .map(|value| serde_json::from_value(value.clone()))
            .transpose()
            .map_err(|error| input(artifact.label(), error))?;
        Ok(document)
    }

    /// Load a JSON input through the common typed boundary.
    pub fn json<T: DeserializeOwned>(path: &Path) -> Result<T, Finding> {
        read_json(path)
    }
}

fn frontmatter(source: &str) -> Option<String> {
    let mut lines = source.lines();
    if lines.next()? != "---" {
        return None;
    }
    let mut front = String::new();
    for line in lines {
        if line == "---" {
            return Some(front);
        }
        front.push_str(line);
        front.push('\n');
    }
    None
}

fn spec_paths(root: &Path, relative: &Path, files: &mut BTreeSet<PathBuf>) -> std::io::Result<()> {
    let metadata = std::fs::symlink_metadata(root.join(relative))?;
    if metadata.is_dir() {
        for entry in std::fs::read_dir(root.join(relative))? {
            spec_paths(root, &relative.join(entry?.file_name()), files)?;
        }
    } else if metadata.is_file() {
        files.insert(relative.into());
    } else {
        return Err(std::io::Error::other(format!(
            "unsupported specification path {}",
            relative.display()
        )));
    }
    Ok(())
}
