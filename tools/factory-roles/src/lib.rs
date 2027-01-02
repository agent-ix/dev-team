//! Dev-team's protected role launch, candidate and assessment transitions.

pub mod assessment;
pub mod guidance;
pub mod launch;
/// Durable M25 occurrence and effect-intent journal.
pub mod launch_store;
/// Production M25 launcher and Board readbacks.
pub mod launcher_owner;
/// Dev-team-owned M76 qualification run transitions.
pub mod qualification;
/// Durable M76 receipts and the production owner-reader composition.
pub mod qualification_store;
pub mod renderer;
pub mod worktree;
/// Production M35 owner composition and Board M12 readback boundary.
pub mod worktree_owner;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Stable rejection categories for role routes and owner ports.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Error, PartialEq, Serialize)]
pub enum Refusal {
    #[error("the governing owner evidence is unavailable")]
    Unknown,
    #[error("the input was issued by the wrong authority")]
    Authority,
    #[error("the input or evidence does not match the protected subject")]
    Scope,
    #[error("the source supplied an unapproved codec")]
    Version,
    #[error("the case revision was superseded")]
    Stale,
    #[error("the original occurrence has different immutable content")]
    Conflict,
    #[error("no transition applies to the current state")]
    NoMove,
}

/// Original issuer-qualified occurrence in one protected case.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Occurrence {
    pub issuer: String,
    pub id: String,
}

/// An attributable original owner record at one immutable revision.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Record {
    pub issuer: String,
    pub id: String,
    pub revision: String,
}

/// An event read from its owning source, including its closed decoded payload.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Input<E> {
    pub occurrence: Occurrence,
    pub subject: String,
    pub revision: String,
    pub version: u32,
    pub body: E,
}

/// A scoped protected state obtained from the owning controller.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Case<S> {
    pub subject: String,
    pub revision: String,
    pub state: S,
}

/// The pure result committed through an owner's revision compare.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Decision<S, F> {
    pub row: String,
    pub state: S,
    pub effects: Vec<F>,
    pub emits: Vec<String>,
    pub evidence: Vec<Record>,
    pub refusal: Option<Refusal>,
}

impl<S, F> Decision<S, F> {
    fn new(row: &'static str, state: S) -> Self {
        Self {
            row: row.to_owned(),
            state,
            effects: Vec::new(),
            emits: Vec::new(),
            evidence: Vec::new(),
            refusal: None,
        }
    }

    fn effect(mut self, effect: F) -> Self {
        self.effects.push(effect);
        self
    }

    fn emit(mut self, event: &'static str) -> Self {
        self.emits.push(event.to_owned());
        self
    }

    fn cite(mut self, record: &Record) -> Self {
        self.evidence.push(record.clone());
        self
    }

    fn refuse(mut self, reason: Refusal) -> Self {
        self.refusal = Some(reason);
        self
    }
}

/// A durable receipt also retains the original immutable input for redelivery.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Receipt<E, S, F> {
    pub original: Input<E>,
    pub result: Result<Decision<S, F>, Refusal>,
}

/// Result of the owning store's atomic occurrence and revision comparison.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Persisted<E, S, F> {
    Inserted(Receipt<E, S, F>),
    Existing(Receipt<E, S, F>),
}

/// Trusted owner-side storage port. An implementation authenticates its ingress
/// and reads the case and its evidence at the same immutable cut. Persist
/// compares the current revision and occurrence together and stores original
/// result or pending intent with the output. It must never dispatch a provider.
pub trait Owner<E, S, F, Q> {
    /// Return the original receipt in this protected subject's scope.
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<E, S, F>>, Refusal>;

    /// Read the protected case and qualified evidence, excluding caller claims.
    fn read(&mut self, input: &Input<E>) -> Result<(Case<S>, Q), Refusal>;

    /// Compare and persist the original receipt and any effect intents. A race
    /// returns the same original receipt or a typed stale/conflicting result.
    fn persist(&mut self, receipt: Receipt<E, S, F>) -> Result<Persisted<E, S, F>, Refusal>;
}

/// Protected creation port. The store compares nonexistence and any unique
/// subject keys in the same transaction that commits the initial receipt.
pub trait Admission<E, S, F, Q> {
    /// Read any original result for this creation occurrence.
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<E, S, F>>, Refusal>;

    /// Verify the authenticated request, owner cut and creation authority.
    fn qualify(&mut self, input: &Input<E>) -> Result<Q, Refusal>;

    /// Record the first result or return the already committed original.
    fn insert(&mut self, receipt: Receipt<E, S, F>) -> Result<Persisted<E, S, F>, Refusal>;
}

/// The first acceptance of an occurrence and an exact replay are distinguishable
/// so a redelivery cannot confer a fresh effect intent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Delivery<S, F> {
    Recorded(Decision<S, F>),
    Replayed(Decision<S, F>),
}

fn receive<E: Clone + Eq, S, F, Q>(
    owner: &mut impl Owner<E, S, F, Q>,
    input: &Input<E>,
    select: impl FnOnce(&Case<S>, &Input<E>, &Q) -> Result<Decision<S, F>, Refusal>,
) -> Result<Delivery<S, F>, Refusal> {
    if let Some(original) = owner.original(&input.subject, &input.occurrence)? {
        if original.original != *input {
            return Err(Refusal::Conflict);
        }
        return original.result.map(Delivery::Replayed);
    }
    let (case, proof) = owner.read(input)?;
    same(&input.subject, &case.subject)?;
    if case.revision != input.revision {
        return Err(Refusal::Stale);
    }
    let result = select(&case, input, &proof);
    let persisted = owner.persist(Receipt {
        original: input.clone(),
        result,
    })?;
    match persisted {
        Persisted::Inserted(receipt) if receipt.original == *input => {
            receipt.result.map(Delivery::Recorded)
        }
        Persisted::Existing(receipt) if receipt.original == *input => {
            receipt.result.map(Delivery::Replayed)
        }
        _ => Err(Refusal::Conflict),
    }
}

fn admit<E: Clone + Eq, S, F, Q>(
    owner: &mut impl Admission<E, S, F, Q>,
    input: &Input<E>,
    select: impl FnOnce(&Input<E>, &Q) -> Result<Decision<S, F>, Refusal>,
) -> Result<Delivery<S, F>, Refusal> {
    if let Some(original) = owner.original(&input.subject, &input.occurrence)? {
        if original.original != *input {
            return Err(Refusal::Conflict);
        }
        return original.result.map(Delivery::Replayed);
    }
    let proof = owner.qualify(input)?;
    let receipt = Receipt {
        original: input.clone(),
        result: select(input, &proof),
    };
    match owner.insert(receipt)? {
        Persisted::Inserted(receipt) if receipt.original == *input => {
            receipt.result.map(Delivery::Recorded)
        }
        Persisted::Existing(receipt) if receipt.original == *input => {
            receipt.result.map(Delivery::Replayed)
        }
        _ => Err(Refusal::Conflict),
    }
}

fn same<T: PartialEq>(expected: T, actual: T) -> Result<(), Refusal> {
    if expected == actual {
        Ok(())
    } else {
        Err(Refusal::Scope)
    }
}

fn need<T>(proof: Option<&T>) -> Result<&T, Refusal> {
    proof.ok_or(Refusal::Unknown)
}

fn issuer<E>(input: &Input<E>, expected: &str, version: u32) -> Result<(), Refusal> {
    if input.occurrence.issuer != expected {
        return Err(Refusal::Authority);
    }
    if input.version != version {
        return Err(Refusal::Version);
    }
    Ok(())
}
