//! Discover governed Rust sites in an explicitly bounded source tree.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use proc_macro2::Span;
use quote::ToTokens;
use serde::{Deserialize, Serialize};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, Member, UseTree};

use crate::model::ModelPin;
use crate::quire::{Artifact, Corpus, relative_path};
use crate::{Code, Finding};

/// Site vocabulary checked by the Rust syntax adapter.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    /// A definition competing for the machine state type.
    StateType,
    /// Construction, assignment or mutable borrow of lifecycle state.
    StateWrite,
    /// Invocation of a protected effect port.
    EffectCall,
}

/// An auditable allowance within the independently declared source roots.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// Repository-relative Rust file.
    pub file: PathBuf,
    /// Enclosing function or type name, as written.
    pub item: String,
    /// Class of allowed operation.
    pub surface: Surface,
    /// Named state type, field or effect port.
    pub symbol: String,
}

/// Machine owner's boundary check vocabulary.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Boundary {
    /// Exact machine contract.
    pub model: ModelPin,
    /// Repository to inspect using its selected implementation revision.
    pub repository: String,
    /// Cargo target entry points within the declared roots.
    pub targets: Vec<PathBuf>,
    /// Repository-relative Rust roots to discover independently of allowances.
    pub roots: Vec<PathBuf>,
    /// State type names mapped to governing requirement or row IDs.
    pub state_types: BTreeMap<String, String>,
    /// State field names mapped to governing requirement or row IDs.
    pub state_fields: BTreeMap<String, String>,
    /// Effect port names mapped to governing requirement or row IDs.
    pub effect_ports: BTreeMap<String, String>,
    /// Authorized implementation sites.
    pub allowed: BTreeSet<Site>,
}

impl Boundary {
    /// Verify the pinned roots and look for governed syntax beyond the allowed sites.
    #[implements("FR-021-AC-5")]
    pub fn check(&self, corpus: &Corpus, model: &ModelPin) -> Vec<Finding> {
        let error = |detail| Finding::new(Code::Input, &self.repository, 0, detail);
        if &self.model != model
            || self.roots.is_empty()
            || self.targets.is_empty()
            || self.state_types.is_empty()
            || self.state_fields.is_empty()
            || self.effect_ports.is_empty()
        {
            return vec![error(
                "boundary input is empty or disagrees with the pinned model",
            )];
        }
        let Some(repo) = corpus
            .repositories
            .iter()
            .find(|repo| repo.identity == self.repository)
        else {
            return vec![error("source repository is outside the pinned corpus")];
        };
        let mut findings = Vec::new();
        let mut files = BTreeSet::new();
        for root in &self.roots {
            if !relative_path(root) {
                findings.push(error("source roots must be repository relative"));
                continue;
            }
            discover(&repo.root, root, &mut files, &mut findings);
            match corpus.pinned_rust_files(&self.repository, root) {
                Ok(pinned) => files.extend(pinned),
                Err(finding) => findings.push(finding),
            }
        }
        if !self.targets.iter().all(|target| files.contains(target)) {
            findings.push(error(
                "a selected Cargo target is outside the discovered source files",
            ));
        }
        let test_only_files: BTreeSet<_> = files
            .iter()
            .flat_map(|file| {
                let artifact = Artifact {
                    repository: self.repository.clone(),
                    path: file.clone(),
                    id: String::new(),
                    revision: None,
                };
                corpus
                    .read(&artifact)
                    .ok()
                    .map(|source| {
                        test_only_modules(file, &source, &files, |path| {
                            corpus.read(&Artifact {
                                repository: self.repository.clone(),
                                path: path.to_path_buf(),
                                id: String::new(),
                                revision: None,
                            })
                        })
                    })
                    .unwrap_or_default()
            })
            .collect();
        let mut used = BTreeSet::new();
        for file in &files {
            let artifact = Artifact {
                repository: self.repository.clone(),
                path: file.clone(),
                id: String::new(),
                revision: None,
            };
            let source = match corpus.read(&artifact) {
                Ok(source) => source,
                Err(finding) => {
                    findings.push(finding);
                    continue;
                }
            };
            let syntax = match syn::parse_file(&source) {
                Ok(syntax) => syntax,
                Err(failure) => {
                    findings.push(Finding::new(
                        Code::Uncovered,
                        file.display().to_string(),
                        failure.span().start().line,
                        failure.to_string(),
                    ));
                    continue;
                }
            };
            let mut scanner = Scanner {
                boundary: self,
                file,
                item: String::new(),
                files: &files,
                module_context: Vec::new(),
                test_only_file: test_only_files.contains(file),
                test_only_module: false,
                used: &mut used,
                findings: &mut findings,
            };
            scanner.visit_file(&syntax);
        }
        for site in self.allowed.difference(&used) {
            findings.push(Finding::new(
                Code::Uncovered,
                site.file.display().to_string(),
                0,
                format!(
                    "unresolved allowance {} for {} ({:?})",
                    site.item, site.symbol, site.surface
                ),
            ));
        }
        findings.sort();
        findings
    }
}

fn test_only_modules(
    source_file: &Path,
    source: &str,
    files: &BTreeSet<PathBuf>,
    read: impl Fn(&Path) -> Result<String, Finding>,
) -> BTreeSet<PathBuf> {
    fn visit_modules(
        source_file: &Path,
        items: &[syn::Item],
        files: &BTreeSet<PathBuf>,
        read: &impl Fn(&Path) -> Result<String, Finding>,
        inherited_test: bool,
        module_context: &[String],
        seen: &mut BTreeSet<PathBuf>,
    ) {
        for item in items {
            let syn::Item::Mod(module) = item else {
                continue;
            };
            let test_only = inherited_test
                || module.attrs.iter().any(|attribute| {
                    attribute.path().is_ident("cfg")
                        && attribute
                            .parse_args::<syn::Meta>()
                            .is_ok_and(|meta| meta.path().is_ident("test"))
                });
            if let Some((_, contents)) = &module.content {
                let mut nested_context = module_context.to_vec();
                nested_context.push(module.ident.to_string());
                visit_modules(
                    source_file,
                    contents,
                    files,
                    read,
                    test_only,
                    &nested_context,
                    seen,
                );
                continue;
            }
            if !test_only {
                continue;
            }
            if let Some(path) = external_module_path(source_file, module, module_context, files)
                && seen.insert(path.clone())
                && let Ok(source) = read(&path)
            {
                if let Ok(syntax) = syn::parse_file(&source) {
                    visit_modules(&path, &syntax.items, files, read, true, &[], seen);
                }
            }
        }
    }
    let mut result = BTreeSet::new();
    if let Ok(syntax) = syn::parse_file(source) {
        visit_modules(
            source_file,
            &syntax.items,
            files,
            &read,
            false,
            &[],
            &mut result,
        );
    }
    result
}

fn external_module_path(
    source_file: &Path,
    module: &syn::ItemMod,
    module_context: &[String],
    files: &BTreeSet<PathBuf>,
) -> Option<PathBuf> {
    let parent = source_file.parent().unwrap_or_else(|| Path::new(""));
    let explicit = module.attrs.iter().find_map(|attribute| {
        let syn::Meta::NameValue(value) = &attribute.meta else {
            return None;
        };
        if !value.path.is_ident("path") {
            return None;
        }
        let syn::Expr::Lit(expression) = &value.value else {
            return None;
        };
        let syn::Lit::Str(path) = &expression.lit else {
            return None;
        };
        let mut base = parent.to_path_buf();
        for part in module_context {
            base.push(part);
        }
        Some(base.join(path.value()))
    });
    let name = module.ident.to_string();
    let base = if source_file
        .file_name()
        .and_then(|file| file.to_str())
        .is_some_and(|file| matches!(file, "lib.rs" | "main.rs" | "mod.rs"))
    {
        parent.to_path_buf()
    } else {
        parent.join(source_file.file_stem()?)
    };
    let mut base = base;
    for part in module_context {
        base.push(part);
    }
    explicit.or_else(|| {
        let flat = base.join(format!("{name}.rs"));
        let nested = base.join(&name).join("mod.rs");
        if files.contains(&flat) {
            Some(flat)
        } else if files.contains(&nested) {
            Some(nested)
        } else {
            None
        }
    })
}

fn discover(
    root: &Path,
    relative: &Path,
    files: &mut BTreeSet<PathBuf>,
    findings: &mut Vec<Finding>,
) {
    let path = root.join(relative);
    let result = std::fs::symlink_metadata(&path).and_then(|metadata| {
        if metadata.is_symlink() {
            return Err(std::io::Error::other(
                "source symlink requires an explicit non-symlink root",
            ));
        }
        if metadata.is_dir() {
            for entry in std::fs::read_dir(&path)? {
                let entry = entry?;
                discover(root, &relative.join(entry.file_name()), files, findings);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") && metadata.is_file() {
            files.insert(relative.into());
        }
        Ok(())
    });
    if let Err(error) = result {
        findings.push(Finding::new(
            Code::Uncovered,
            relative.display().to_string(),
            0,
            error.to_string(),
        ));
    }
}

struct Scanner<'a> {
    boundary: &'a Boundary,
    file: &'a Path,
    item: String,
    files: &'a BTreeSet<PathBuf>,
    module_context: Vec<String>,
    test_only_file: bool,
    test_only_module: bool,
    used: &'a mut BTreeSet<Site>,
    findings: &'a mut Vec<Finding>,
}

fn member_name(member: &Member) -> Option<String> {
    match member {
        Member::Named(name) => Some(name.to_string()),
        Member::Unnamed(_) => None,
    }
}

impl Scanner<'_> {
    fn site(&mut self, surface: Surface, symbol: &str, span: Span) {
        let vocabulary = match surface {
            Surface::StateType => &self.boundary.state_types,
            Surface::StateWrite => &self.boundary.state_fields,
            Surface::EffectCall => &self.boundary.effect_ports,
        };
        let Some(contract) = vocabulary.get(symbol) else {
            return;
        };
        let site = Site {
            file: self.file.into(),
            item: self.item.clone(),
            surface,
            symbol: symbol.into(),
        };
        if self.boundary.allowed.contains(&site) && (self.test_only_file || self.test_only_module) {
            self.findings.push(Finding::new(
                Code::Uncovered,
                self.file.display().to_string(),
                span.start().line,
                format!(
                    "test-only module cannot satisfy the production allowance for {surface:?} {symbol} in {}; governs {}",
                    self.item, contract
                ),
            ));
        } else if self.boundary.allowed.contains(&site) {
            self.used.insert(site);
        } else {
            self.findings.push(Finding::new(
                Code::Boundary,
                self.file.display().to_string(),
                span.start().line,
                format!(
                    "{surface:?} {symbol} in {} is outside its authorized sites; governs {}",
                    self.item, contract
                ),
            ));
        }
    }

    fn uncovered(&mut self, span: Span, detail: &str) {
        self.findings.push(Finding::new(
            Code::Uncovered,
            self.file.display().to_string(),
            span.start().line,
            format!("{}: {detail}", self.boundary.model.machine),
        ));
    }

    fn item(&mut self, name: &syn::Ident, visit: impl FnOnce(&mut Self)) {
        self.within(&name.to_string(), visit);
    }

    fn within(&mut self, name: &str, visit: impl FnOnce(&mut Self)) {
        let qualified = if self.item.is_empty() {
            name.into()
        } else {
            format!("{}::{name}", self.item)
        };
        let outer = std::mem::replace(&mut self.item, qualified);
        visit(self);
        self.item = outer;
    }

    fn field(&mut self, expression: &Expr) {
        match expression {
            Expr::Field(field) => {
                if let Some(member) = member_name(&field.member) {
                    self.site(Surface::StateWrite, &member, field.member.span());
                }
                self.field(&field.base);
            }
            Expr::Paren(paren) => self.field(&paren.expr),
            Expr::Group(group) => self.field(&group.expr),
            Expr::Index(index) => self.field(&index.expr),
            _ => {}
        }
    }

    fn protected(&self, symbol: &str) -> bool {
        self.boundary.effect_ports.contains_key(symbol)
            || self.boundary.state_types.contains_key(symbol)
    }
}

impl<'ast> Visit<'ast> for Scanner<'_> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.item(&node.sig.ident, |scanner| {
            visit::visit_item_fn(scanner, node)
        });
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.item(&node.sig.ident, |scanner| {
            visit::visit_impl_item_fn(scanner, node)
        });
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        let receiver = node.self_ty.to_token_stream();
        let identity = node.trait_.as_ref().map_or_else(
            || format!("<{receiver}>"),
            |(_, path, _)| format!("<{receiver} as {}>", path.to_token_stream()),
        );
        self.within(&identity, |scanner| visit::visit_item_impl(scanner, node));
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.item(&node.ident, |scanner| {
            scanner.site(
                Surface::StateType,
                &node.ident.to_string(),
                node.ident.span(),
            );
            visit::visit_item_enum(scanner, node);
        });
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.item(&node.ident, |scanner| {
            scanner.site(
                Surface::StateType,
                &node.ident.to_string(),
                node.ident.span(),
            );
            visit::visit_item_struct(scanner, node);
        });
    }

    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        self.item(&node.ident, |scanner| {
            scanner.site(
                Surface::StateType,
                &node.ident.to_string(),
                node.ident.span(),
            );
            if let syn::Type::Path(path) = &*node.ty
                && path
                    .path
                    .segments
                    .last()
                    .is_some_and(|segment| scanner.protected(&segment.ident.to_string()))
            {
                scanner.uncovered(node.span(), "alias of a governed type requires resolution");
            }
            visit::visit_item_type(scanner, node);
        });
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if node.content.is_none() {
            if node.attrs.iter().any(|attr| attr.path().is_ident("path"))
                || external_module_path(self.file, node, &self.module_context, self.files).is_none()
            {
                self.uncovered(
                    node.span(),
                    "out-of-line module path is unresolved in the declared roots",
                );
            }
        }
        let was_test_only = self.test_only_module;
        self.test_only_module |= node.attrs.iter().any(|attribute| {
            attribute.path().is_ident("cfg")
                && attribute
                    .parse_args::<syn::Meta>()
                    .is_ok_and(|meta| meta.path().is_ident("test"))
        });
        let inline = node.content.is_some();
        if inline {
            self.module_context.push(node.ident.to_string());
        }
        self.item(&node.ident, |scanner| visit::visit_item_mod(scanner, node));
        if inline {
            self.module_context.pop();
        }
        self.test_only_module = was_test_only;
    }

    fn visit_expr_assign(&mut self, node: &'ast syn::ExprAssign) {
        self.field(&node.left);
        visit::visit_expr_assign(self, node);
    }

    fn visit_expr_binary(&mut self, node: &'ast syn::ExprBinary) {
        if matches!(
            node.op,
            BinOp::AddAssign(_)
                | BinOp::SubAssign(_)
                | BinOp::MulAssign(_)
                | BinOp::DivAssign(_)
                | BinOp::RemAssign(_)
                | BinOp::BitXorAssign(_)
                | BinOp::BitAndAssign(_)
                | BinOp::BitOrAssign(_)
                | BinOp::ShlAssign(_)
                | BinOp::ShrAssign(_)
        ) {
            self.field(&node.left);
        }
        visit::visit_expr_binary(self, node);
    }

    fn visit_expr_reference(&mut self, node: &'ast syn::ExprReference) {
        if node.mutability.is_some() {
            self.field(&node.expr);
        }
        visit::visit_expr_reference(self, node);
    }

    fn visit_expr_struct(&mut self, node: &'ast syn::ExprStruct) {
        for field in &node.fields {
            if let Some(member) = member_name(&field.member) {
                self.site(Surface::StateWrite, &member, field.member.span());
            }
        }
        visit::visit_expr_struct(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        self.site(
            Surface::EffectCall,
            &node.method.to_string(),
            node.method.span(),
        );
        if matches!(&*node.receiver, Expr::Field(_)) {
            self.field(&node.receiver);
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let Expr::Path(path) = &*node.func {
            if let Some(symbol) = path.path.segments.last() {
                self.site(
                    Surface::EffectCall,
                    &symbol.ident.to_string(),
                    symbol.ident.span(),
                );
            }
            for input in &node.args {
                self.visit_expr(input);
            }
        } else {
            self.uncovered(
                node.func.span(),
                "indirect call has no statically resolved function path",
            );
            visit::visit_expr_call(self, node);
        }
    }

    fn visit_expr_path(&mut self, node: &'ast syn::ExprPath) {
        if node.path.segments.last().is_some_and(|part| {
            self.boundary
                .effect_ports
                .contains_key(&part.ident.to_string())
        }) {
            self.uncovered(node.span(), "effect port escapes direct call syntax");
        }
        visit::visit_expr_path(self, node);
    }

    fn visit_use_tree(&mut self, node: &'ast UseTree) {
        match node {
            UseTree::Glob(_) => {
                self.uncovered(node.span(), "glob import can obscure a governed symbol")
            }
            UseTree::Rename(alias)
                if self.protected(&alias.ident.to_string())
                    || self.protected(&alias.rename.to_string()) =>
            {
                self.uncovered(
                    node.span(),
                    &format!(
                        "renamed import {} as {} can obscure a governed symbol",
                        alias.ident, alias.rename
                    ),
                );
            }
            _ => {}
        }
        visit::visit_use_tree(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        self.uncovered(
            node.span(),
            "macro or include expansion is outside syntax coverage",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Boundary, Scanner, Site, Surface, test_only_modules};
    use ix_trace_rs::trace;
    use proc_macro2::Span;
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    #[test]
    #[trace("FR-021-AC-5")]
    fn cfg_test_external_module_does_not_enter_the_production_boundary() {
        let files = BTreeSet::from([
            "src/main.rs".into(),
            "src/lib.rs".into(),
            "src/machines/mod.rs".into(),
            "src/machines/m36.rs".into(),
            "src/machines/submission.rs".into(),
            "src/machines/m37_initial.rs".into(),
            "src/production.rs".into(),
        ]);
        let source = "#[cfg(test)]\nmod machines;\nmod production;\n";
        let sources = BTreeMap::from([
            (
                Path::new("src/machines/mod.rs").to_path_buf(),
                "mod m36;".to_owned(),
            ),
            (
                Path::new("src/machines/m36.rs").to_path_buf(),
                "".to_owned(),
            ),
        ]);
        let test_only = test_only_modules(Path::new("src/main.rs"), source, &files, |path| {
            sources
                .get(path)
                .cloned()
                .ok_or_else(|| crate::Finding::new(crate::Code::Input, "fixture", 0, "missing"))
        });
        assert!(test_only.contains(Path::new("src/machines/mod.rs")));
        assert!(test_only.contains(Path::new("src/machines/m36.rs")));
        assert!(!test_only.contains(Path::new("src/production.rs")));

        let mixed = "#[cfg(test)]\nmod submission;\nmod m37_initial;\n";
        let mixed_test_only =
            test_only_modules(Path::new("src/machines.rs"), mixed, &files, |path| {
                sources
                    .get(path)
                    .cloned()
                    .ok_or_else(|| crate::Finding::new(crate::Code::Input, "fixture", 0, "missing"))
            });
        assert!(mixed_test_only.contains(Path::new("src/machines/submission.rs")));
        assert!(!mixed_test_only.contains(Path::new("src/machines/m37_initial.rs")));

        let allowed = Site {
            file: "src/machines/m36.rs".into(),
            item: "Writer::decide".into(),
            surface: Surface::EffectCall,
            symbol: "allocate".into(),
        };
        let boundary = Boundary {
            model: crate::model::ModelPin {
                machine: "ix://fixture/M41".into(),
                revision: "revision".into(),
                common_revision: "common".into(),
            },
            repository: "fixture".into(),
            targets: vec!["src/main.rs".into()],
            roots: vec!["src".into()],
            state_types: BTreeMap::new(),
            state_fields: BTreeMap::new(),
            effect_ports: BTreeMap::from([("allocate".into(), "M41-T01".into())]),
            allowed: BTreeSet::from([allowed]),
        };
        let mut used = BTreeSet::new();
        let mut findings = Vec::new();
        let mut scanner = Scanner {
            boundary: &boundary,
            file: Path::new("src/machines/m36.rs"),
            item: "Writer::decide".into(),
            files: &files,
            module_context: Vec::new(),
            test_only_file: true,
            test_only_module: false,
            used: &mut used,
            findings: &mut findings,
        };
        scanner.site(Surface::EffectCall, "allocate", Span::call_site());
        assert!(used.is_empty());
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, crate::Code::Uncovered);
        assert!(findings[0].detail.contains("test-only module"));
    }

    #[test]
    #[trace("FR-021-AC-5")]
    fn inline_cfg_test_module_cannot_satisfy_a_production_allowance() {
        use syn::visit::Visit;

        let boundary = Boundary {
            model: crate::model::ModelPin {
                machine: "ix://fixture/M41".into(),
                revision: "revision".into(),
                common_revision: "common".into(),
            },
            repository: "fixture".into(),
            targets: vec!["src/lib.rs".into()],
            roots: vec!["src".into()],
            state_types: BTreeMap::new(),
            state_fields: BTreeMap::new(),
            effect_ports: BTreeMap::from([("allocate".into(), "M41-T01".into())]),
            allowed: BTreeSet::from([Site {
                file: "src/lib.rs".into(),
                item: "tests::<Writer>::decide".into(),
                surface: Surface::EffectCall,
                symbol: "allocate".into(),
            }]),
        };
        let files = BTreeSet::from([Path::new("src/lib.rs").to_path_buf()]);
        let syntax = syn::parse_file(
            "#[cfg(test)] mod tests { impl Writer { fn decide(&self) { self.allocate(); } } }",
        )
        .unwrap();
        let mut used = BTreeSet::new();
        let mut findings = Vec::new();
        let mut scanner = Scanner {
            boundary: &boundary,
            file: Path::new("src/lib.rs"),
            item: String::new(),
            files: &files,
            module_context: Vec::new(),
            test_only_file: false,
            test_only_module: false,
            used: &mut used,
            findings: &mut findings,
        };
        scanner.visit_file(&syntax);
        assert!(used.is_empty());
        assert_eq!(findings.len(), 1);
        assert!(findings[0].detail.contains("test-only module"));
    }

    #[test]
    #[trace("FR-021-AC-5")]
    fn inline_test_child_resolves_in_its_module_context() {
        use syn::visit::Visit;

        let files = BTreeSet::from([
            Path::new("src/lib.rs").to_path_buf(),
            Path::new("src/writer.rs").to_path_buf(),
            Path::new("src/tests/writer.rs").to_path_buf(),
        ]);
        let root = "mod writer;\n#[cfg(test)] mod tests { mod writer; }";
        let test_writer = "impl Writer { fn decide(&self) { self.allocate(); } }";
        let sources = BTreeMap::from([(
            Path::new("src/tests/writer.rs").to_path_buf(),
            test_writer.to_owned(),
        )]);
        let test_only = test_only_modules(Path::new("src/lib.rs"), root, &files, |path| {
            sources
                .get(path)
                .cloned()
                .ok_or_else(|| crate::Finding::new(crate::Code::Input, "fixture", 0, "missing"))
        });
        assert!(test_only.contains(Path::new("src/tests/writer.rs")));
        assert!(!test_only.contains(Path::new("src/writer.rs")));

        let boundary = Boundary {
            model: crate::model::ModelPin {
                machine: "ix://fixture/M41".into(),
                revision: "revision".into(),
                common_revision: "common".into(),
            },
            repository: "fixture".into(),
            targets: vec!["src/lib.rs".into()],
            roots: vec!["src".into()],
            state_types: BTreeMap::new(),
            state_fields: BTreeMap::new(),
            effect_ports: BTreeMap::from([("allocate".into(), "M41-T01".into())]),
            allowed: BTreeSet::from([Site {
                file: "src/writer.rs".into(),
                item: "<Writer>::decide".into(),
                surface: Surface::EffectCall,
                symbol: "allocate".into(),
            }]),
        };
        let syntax = syn::parse_file(test_writer).unwrap();
        let mut used = BTreeSet::new();
        let mut findings = Vec::new();
        let mut scanner = Scanner {
            boundary: &boundary,
            file: Path::new("src/tests/writer.rs"),
            item: String::new(),
            files: &files,
            module_context: Vec::new(),
            test_only_file: true,
            test_only_module: false,
            used: &mut used,
            findings: &mut findings,
        };
        scanner.visit_file(&syntax);
        assert!(used.is_empty());
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, crate::Code::Boundary);
    }
}
