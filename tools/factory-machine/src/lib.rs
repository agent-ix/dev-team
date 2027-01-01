//! Offline checks for pinned factory machine declarations.

/// Rust boundary discovery.
pub mod boundary;
/// Case generation and comparison.
pub mod cases;
/// Event catalogue and exchange validation.
pub mod catalogue;
/// Original-cut evidence qualification.
pub mod evidence;
/// Common machine model and selector.
pub mod model;
/// Pinned artifact inputs and Quire extraction.
pub mod quire;
/// Offline comparison of recorded occurrences.
pub mod replay;
mod snapshot;

use serde::{Deserialize, Serialize};

/// Stable failure categories for callers.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// A file, revision or tool could not be read or verified.
    Input,
    /// A declared source has invalid structure or vocabulary.
    Declaration,
    /// A semantic reference does not resolve in the selected scope.
    Reference,
    /// A declared state cannot be reached.
    Unreachable,
    /// A nonterminal state has no declared continuation.
    Stranded,
    /// The event is outside the pinned catalogue.
    Catalogue,
    /// The payload or envelope disagrees with the owning declaration.
    Payload,
    /// The authority or codec binding is absent or contradictory.
    Authority,
    /// The outcome differs from a generated case.
    Conformance,
    /// An implementation site has no declared permission.
    Boundary,
    /// A source or binding is outside the supported verification coverage.
    Uncovered,
    /// An occurrence has the original identity but different immutable content.
    IdentityConflict,
    /// A recorded comparison differs from the pinned model.
    Divergence,
}

/// A stable diagnostic with a source location when one is available.
#[derive(
    Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize, thiserror::Error,
)]
#[error("{code:?} {artifact}:{line}: {detail}")]
#[serde(deny_unknown_fields)]
pub struct Finding {
    /// The failure category.
    pub code: Code,
    /// The attributed artifact.
    pub artifact: String,
    /// A one-based source line, or zero for an artifact-level finding.
    pub line: usize,
    /// The applicable transition row when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<String>,
    /// The source-grounded reason.
    pub detail: String,
}

impl Finding {
    pub(crate) fn new(
        code: Code,
        artifact: impl Into<String>,
        line: usize,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code,
            artifact: artifact.into(),
            line,
            row: None,
            detail: detail.into(),
        }
    }

    pub(crate) fn at_row(mut self, row: &str) -> Self {
        self.row = Some(row.into());
        self
    }
}
