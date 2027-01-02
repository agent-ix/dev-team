//! Durable dev-team M25 receipt and effect-intent owner.

use std::path::Path;

use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::{
    Admission, Case, Input, Occurrence, Owner, Persisted, Receipt, Refusal,
    launch::{Declaration, Effect, Event, Evidence, State},
    launcher_owner::LauncherOwner,
};

/// The revision admission gives every new M25 case.
pub const INITIAL_REVISION: &str = "m25-local/0";

/// SQLite-backed M25 journal. Peer evidence remains supplied by owner ports.
pub struct M25Journal {
    connection: Connection,
}

impl M25Journal {
    /// Open the durable, serialized M25 journal.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Refusal> {
        let connection = Connection::open(path).map_err(|_| Refusal::Unknown)?;
        connection
            .execute_batch(
                "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=FULL;
             PRAGMA foreign_keys=ON;
             CREATE TABLE IF NOT EXISTS m25_cases (
               subject TEXT PRIMARY KEY NOT NULL,
               revision TEXT NOT NULL,
               sequence INTEGER NOT NULL,
               state_json TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS m25_receipts (
               issuer TEXT NOT NULL,
               occurrence_id TEXT NOT NULL,
               kind TEXT NOT NULL,
               subject TEXT NOT NULL,
               receipt_json TEXT NOT NULL,
               PRIMARY KEY (issuer, occurrence_id)
             );
             CREATE TABLE IF NOT EXISTS m25_effect_intents (
               issuer TEXT NOT NULL,
               occurrence_id TEXT NOT NULL,
               effect_index INTEGER NOT NULL,
               effect_json TEXT NOT NULL,
               status TEXT NOT NULL CHECK(status IN ('pending','attempted','settled')),
               dispatch_receipt TEXT,
               PRIMARY KEY (issuer, occurrence_id, effect_index),
               FOREIGN KEY (issuer, occurrence_id)
                 REFERENCES m25_receipts(issuer, occurrence_id)
             );",
            )
            .map_err(|_| Refusal::Unknown)?;
        Ok(Self { connection })
    }

    /// Read the current dev-team case revision for constructing a scoped input.
    pub fn case(&self, subject: &str) -> Result<Option<Case<State>>, Refusal> {
        let row = self
            .connection
            .query_row(
                "SELECT revision, state_json FROM m25_cases WHERE subject=?1",
                [subject],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        row.map(|(revision, json)| {
            Ok(Case {
                subject: subject.to_owned(),
                revision,
                state: serde_json::from_str(&json).map_err(|_| Refusal::Unknown)?,
            })
        })
        .transpose()
    }

    fn receipt<E, S, F>(
        &self,
        _subject: &str,
        occurrence: &Occurrence,
        expected_kind: &str,
    ) -> Result<Option<Receipt<E, S, F>>, Refusal>
    where
        E: serde::de::DeserializeOwned,
        S: serde::de::DeserializeOwned,
        F: serde::de::DeserializeOwned,
    {
        let json = self
            .connection
            .query_row(
                "SELECT kind, receipt_json FROM m25_receipts WHERE issuer=?1 AND occurrence_id=?2",
                params![occurrence.issuer, occurrence.id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        let Some((kind, json)) = json else {
            return Ok(None);
        };
        if kind != expected_kind {
            return Err(Refusal::Conflict);
        }
        serde_json::from_str(&json)
            .map(Some)
            .map_err(|_| Refusal::Unknown)
    }

    #[implements("FR-1577-AC-2")]
    fn commit<E, S, F>(
        &mut self,
        receipt: Receipt<E, S, F>,
        kind: &str,
        expected_revision: Option<&str>,
        admission_state: Option<S>,
    ) -> Result<Persisted<E, S, F>, Refusal>
    where
        E: Clone + Eq + serde::Serialize + serde::de::DeserializeOwned,
        S: Clone + serde::Serialize + serde::de::DeserializeOwned,
        F: Clone + serde::Serialize + serde::de::DeserializeOwned,
    {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Refusal::Unknown)?;
        let occurrence = &receipt.original.occurrence;
        let existing = tx
            .query_row(
                "SELECT kind, receipt_json FROM m25_receipts WHERE issuer=?1 AND occurrence_id=?2",
                params![occurrence.issuer, occurrence.id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        if let Some((stored_kind, json)) = existing {
            if stored_kind != kind {
                tx.rollback().map_err(|_| Refusal::Unknown)?;
                return Err(Refusal::Conflict);
            }
            let prior = serde_json::from_str(&json).map_err(|_| Refusal::Unknown)?;
            tx.rollback().map_err(|_| Refusal::Unknown)?;
            return Ok(Persisted::Existing(prior));
        }

        let subject = &receipt.original.subject;
        if let Some(expected) = expected_revision {
            let current = tx
                .query_row(
                    "SELECT revision, sequence FROM m25_cases WHERE subject=?1",
                    [subject],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
                )
                .optional()
                .map_err(|_| Refusal::Unknown)?;
            let Some((revision, sequence)) = current else {
                return Err(Refusal::Unknown);
            };
            if revision != expected {
                return Err(Refusal::Stale);
            }
            if let Ok(decision) = &receipt.result {
                let next_revision = format!("m25-local/{}", sequence + 1);
                let state_json =
                    serde_json::to_string(&decision.state).map_err(|_| Refusal::Unknown)?;
                let changed = tx
                    .execute(
                        "UPDATE m25_cases SET revision=?1, sequence=sequence+1, state_json=?2
                     WHERE subject=?3 AND revision=?4",
                        params![next_revision, state_json, subject, expected],
                    )
                    .map_err(|_| Refusal::Unknown)?;
                if changed != 1 {
                    return Err(Refusal::Stale);
                }
            }
        } else if let Some(state) = admission_state {
            let state_json = serde_json::to_string(&state).map_err(|_| Refusal::Unknown)?;
            tx.execute(
                "INSERT INTO m25_cases(subject, revision, sequence, state_json) VALUES (?1, ?2, 0, ?3)",
                params![subject, INITIAL_REVISION, state_json],
            ).map_err(|_| Refusal::Conflict)?;
        }

        let receipt_json = serde_json::to_string(&receipt).map_err(|_| Refusal::Unknown)?;
        tx.execute(
            "INSERT INTO m25_receipts(issuer, occurrence_id, kind, subject, receipt_json)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                occurrence.issuer,
                occurrence.id,
                kind,
                subject,
                receipt_json
            ],
        )
        .map_err(|_| Refusal::Unknown)?;
        let effects = receipt
            .result
            .as_ref()
            .map(|decision| decision.effects.clone())
            .unwrap_or_default();
        for (effect_index, effect) in effects.iter().enumerate() {
            let effect_index = i64::try_from(effect_index).map_err(|_| Refusal::Unknown)?;
            let effect_json = serde_json::to_string(effect).map_err(|_| Refusal::Unknown)?;
            tx.execute(
                "INSERT INTO m25_effect_intents(issuer, occurrence_id, effect_index, effect_json, status)
                 VALUES (?1, ?2, ?3, ?4, 'pending')",
                params![occurrence.issuer, occurrence.id, effect_index, effect_json],
            )
            .map_err(|_| Refusal::Unknown)?;
        }
        tx.commit().map_err(|_| Refusal::Unknown)?;
        Ok(Persisted::Inserted(receipt))
    }
}

impl Owner<Event, State, Effect, Evidence> for M25Journal {
    #[implements("FR-1577-AC-2")]
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<Event, State, Effect>>, Refusal> {
        self.receipt(subject, occurrence, "event")
    }

    fn read(&mut self, _input: &Input<Event>) -> Result<(Case<State>, Evidence), Refusal> {
        // Board, Runtime and Relay authenticated readbacks are not wired at this revision.
        Err(Refusal::Unknown)
    }

    #[implements("FR-1577-AC-2")]
    fn persist(
        &mut self,
        receipt: Receipt<Event, State, Effect>,
    ) -> Result<Persisted<Event, State, Effect>, Refusal> {
        let expected = receipt.original.revision.clone();
        self.commit(receipt, "event", Some(&expected), None)
    }
}

impl Admission<Declaration, Option<State>, Effect, Declaration> for M25Journal {
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<Declaration, Option<State>, Effect>>, Refusal> {
        self.receipt(subject, occurrence, "declaration")
    }

    fn qualify(&mut self, _input: &Input<Declaration>) -> Result<Declaration, Refusal> {
        // E380 owner authorization and Board assignment reads have no production adapter.
        Err(Refusal::Unknown)
    }

    fn insert(
        &mut self,
        receipt: Receipt<Declaration, Option<State>, Effect>,
    ) -> Result<Persisted<Declaration, Option<State>, Effect>, Refusal> {
        let state = receipt
            .result
            .as_ref()
            .ok()
            .and_then(|decision| decision.state.clone());
        self.commit(receipt, "declaration", None, state.map(Some))
    }
}

/// Production effect dispatch boundary. Implementations qualify the exact
/// effect and claim before a provider call.
pub trait M25Dispatcher {
    /// Qualify one effect against its original occurrence and stable row index.
    fn qualify(
        &mut self,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<(), Refusal>;
    /// Invoke exactly the qualified effect.
    fn dispatch(
        &mut self,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<String, Refusal>;
    /// Read the exact effect receipt after an uncertain invocation.
    fn receipt(
        &mut self,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<Option<String>, Refusal>;
}

/// The production owner responsible for one M25 effect. This is deliberately
/// derived from the typed effect rather than from caller-supplied routing data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectOwner {
    Board,
    RuntimeAdmission,
    RuntimeStart,
    RuntimeCleanup,
    Relay,
}

#[implements("FR-1577-AC-2")]
fn effect_owner(effect: &Effect) -> Result<EffectOwner, Refusal> {
    match effect {
        Effect::RequestAssignedSeat(_) => Ok(EffectOwner::RuntimeAdmission),
        Effect::SubmitBoardResidue { .. } => Ok(EffectOwner::Board),
        Effect::Start(_) => Ok(EffectOwner::RuntimeStart),
        Effect::RequestRuntimeCleanup { .. } => Ok(EffectOwner::RuntimeCleanup),
        Effect::RequestOwnerDisposition(residue) if residue.owner == "ix-runtime/M26" => {
            Ok(EffectOwner::RuntimeCleanup)
        }
        Effect::RequestOwnerDisposition(residue) if residue.owner == "ix-runtime/M27" => {
            Ok(EffectOwner::RuntimeCleanup)
        }
        Effect::RequestOwnerDisposition(residue) if residue.owner == "ix-relay/M16" => {
            Ok(EffectOwner::Relay)
        }
        Effect::RequestOwnerDisposition(_) => Err(Refusal::Authority),
    }
}

/// Explicit owner callbacks behind the production dispatcher. The route is
/// selected from the M25 effect; each callback remains refusing until that
/// owner publishes its authenticated API.
pub trait M25EffectPorts {
    fn qualify(
        &mut self,
        owner: EffectOwner,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<(), Refusal>;
    fn dispatch(
        &mut self,
        owner: EffectOwner,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<String, Refusal>;
    fn receipt(
        &mut self,
        owner: EffectOwner,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<Option<String>, Refusal>;
}

/// Production dispatcher for the persisted M25 outbox. It routes only to the
/// owner named by the typed effect and preserves occurrence and index identity.
pub struct ProductionDispatcher<P = UnavailableM25EffectPorts> {
    pub ports: P,
}

impl Default for ProductionDispatcher<UnavailableM25EffectPorts> {
    fn default() -> Self {
        Self {
            ports: UnavailableM25EffectPorts,
        }
    }
}

impl<P: M25EffectPorts> M25Dispatcher for ProductionDispatcher<P> {
    #[implements("FR-1577-AC-2")]
    fn qualify(
        &mut self,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<(), Refusal> {
        self.ports
            .qualify(effect_owner(effect)?, occurrence, effect_index, effect)
    }

    #[implements("FR-1577-AC-2")]
    fn dispatch(
        &mut self,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<String, Refusal> {
        self.ports
            .dispatch(effect_owner(effect)?, occurrence, effect_index, effect)
    }

    #[implements("FR-1577-AC-2")]
    fn receipt(
        &mut self,
        occurrence: &Occurrence,
        effect_index: u32,
        effect: &Effect,
    ) -> Result<Option<String>, Refusal> {
        self.ports
            .receipt(effect_owner(effect)?, occurrence, effect_index, effect)
    }
}

/// Fail-closed callbacks for the current Board, Runtime and Relay owner APIs.
#[derive(Default)]
pub struct UnavailableM25EffectPorts;

impl M25EffectPorts for UnavailableM25EffectPorts {
    fn qualify(
        &mut self,
        _owner: EffectOwner,
        _occurrence: &Occurrence,
        _effect_index: u32,
        _effect: &Effect,
    ) -> Result<(), Refusal> {
        Err(Refusal::Unknown)
    }

    fn dispatch(
        &mut self,
        _owner: EffectOwner,
        _occurrence: &Occurrence,
        _effect_index: u32,
        _effect: &Effect,
    ) -> Result<String, Refusal> {
        Err(Refusal::Unknown)
    }

    fn receipt(
        &mut self,
        _owner: EffectOwner,
        _occurrence: &Occurrence,
        _effect_index: u32,
        _effect: &Effect,
    ) -> Result<Option<String>, Refusal> {
        Err(Refusal::Unknown)
    }
}

/// Peer adapter used while authenticated owner APIs are absent.
pub struct UnavailableDispatcher;
impl M25Dispatcher for UnavailableDispatcher {
    fn qualify(&mut self, _: &Occurrence, _: u32, _: &Effect) -> Result<(), Refusal> {
        Err(Refusal::Unknown)
    }
    fn dispatch(&mut self, _: &Occurrence, _: u32, _: &Effect) -> Result<String, Refusal> {
        Err(Refusal::Unknown)
    }
    fn receipt(&mut self, _: &Occurrence, _: u32, _: &Effect) -> Result<Option<String>, Refusal> {
        Err(Refusal::Unknown)
    }
}

impl M25Journal {
    /// Resolve one durable intent; an uncertain attempt is read back, never retried.
    #[implements("FR-1577-AC-2")]
    pub fn dispatch_occurrence(
        &mut self,
        occurrence: &Occurrence,
        dispatcher: &mut impl M25Dispatcher,
    ) -> Result<bool, Refusal> {
        let kind = self
            .connection
            .query_row(
                "SELECT kind FROM m25_receipts WHERE issuer=?1 AND occurrence_id=?2",
                params![occurrence.issuer, occurrence.id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        let Some(kind) = kind else {
            return Ok(false);
        };
        if kind != "event" {
            return Err(Refusal::Conflict);
        }
        let row = self
            .connection
            .query_row(
                "SELECT effect_index, effect_json, status FROM m25_effect_intents
             WHERE issuer=?1 AND occurrence_id=?2 AND status != 'settled'
             ORDER BY effect_index LIMIT 1",
                params![occurrence.issuer, occurrence.id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        let Some((effect_index, json, status)) = row else {
            return Ok(false);
        };
        let effect: Effect = serde_json::from_str(&json).map_err(|_| Refusal::Unknown)?;
        let effect_index = u32::try_from(effect_index).map_err(|_| Refusal::Unknown)?;
        if status == "attempted" {
            if let Some(receipt) = dispatcher.receipt(occurrence, effect_index, &effect)? {
                let changed = self.connection.execute(
                    "UPDATE m25_effect_intents SET status='settled', dispatch_receipt=?1
                     WHERE issuer=?2 AND occurrence_id=?3 AND effect_index=?4 AND status='attempted'",
                    params![receipt, occurrence.issuer, occurrence.id, effect_index],
                ).map_err(|_| Refusal::Unknown)?;
                if changed != 1 {
                    return Err(Refusal::Conflict);
                }
                return Ok(true);
            }
            return Err(Refusal::Unknown);
        }
        dispatcher.qualify(occurrence, effect_index, &effect)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Refusal::Unknown)?;
        let changed = tx
            .execute(
                "UPDATE m25_effect_intents SET status='attempted'
             WHERE issuer=?1 AND occurrence_id=?2 AND effect_index=?3 AND status='pending'",
                params![occurrence.issuer, occurrence.id, effect_index],
            )
            .map_err(|_| Refusal::Unknown)?;
        if changed != 1 {
            return Err(Refusal::Conflict);
        }
        tx.commit().map_err(|_| Refusal::Unknown)?;
        let receipt = dispatcher.dispatch(occurrence, effect_index, &effect)?;
        let changed = self
            .connection
            .execute(
                "UPDATE m25_effect_intents SET status='settled', dispatch_receipt=?1
             WHERE issuer=?2 AND occurrence_id=?3 AND effect_index=?4 AND status='attempted'",
                params![receipt, occurrence.issuer, occurrence.id, effect_index],
            )
            .map_err(|_| Refusal::Unknown)?;
        if changed != 1 {
            return Err(Refusal::Conflict);
        }
        Ok(true)
    }
}

/// Production M25 peer reads. Each callback owns only its named peer boundary
/// and may populate the evidence returned by that peer's authenticated API.
/// The callbacks are separate so a peer API can replace its refusing method
/// without changing the M25 reducer or another peer's boundary.
pub trait M25PeerReadbacks {
    /// Read current Board assignment, placement and cleanup authority for the
    /// protected case state.
    fn board_readback(
        &mut self,
        input: &Input<Event>,
        state: &State,
        evidence: &mut Evidence,
    ) -> Result<(), Refusal>;

    /// Read current Runtime preparation, claim, native and deadline evidence.
    fn runtime_readback(
        &mut self,
        input: &Input<Event>,
        state: &State,
        evidence: &mut Evidence,
    ) -> Result<(), Refusal>;

    /// Read current Relay registration and native session evidence.
    fn relay_readback(
        &mut self,
        input: &Input<Event>,
        state: &State,
        evidence: &mut Evidence,
    ) -> Result<(), Refusal>;
}

/// Authenticated E380 and Board assignment qualification for M25 admission.
/// The production callback stays refusing until those owner reads are exposed.
pub trait M25DeclarationAuthorization {
    fn qualify_declaration(&mut self, input: &Input<Declaration>) -> Result<Declaration, Refusal>;
}

/// Explicit refusing E380 and Board authorization callback.
#[derive(Default)]
pub struct UnavailableDeclarationAuthorization;

impl M25DeclarationAuthorization for UnavailableDeclarationAuthorization {
    fn qualify_declaration(&mut self, _: &Input<Declaration>) -> Result<Declaration, Refusal> {
        Err(Refusal::Unknown)
    }
}

/// Explicit refusing peer callbacks until the three owner APIs are available.
#[derive(Default)]
pub struct UnavailablePeerReadbacks;

impl M25PeerReadbacks for UnavailablePeerReadbacks {
    fn board_readback(
        &mut self,
        _: &Input<Event>,
        _: &State,
        _: &mut Evidence,
    ) -> Result<(), Refusal> {
        Err(Refusal::Unknown)
    }

    fn runtime_readback(
        &mut self,
        _: &Input<Event>,
        _: &State,
        _: &mut Evidence,
    ) -> Result<(), Refusal> {
        Err(Refusal::Unknown)
    }

    fn relay_readback(
        &mut self,
        _: &Input<Event>,
        _: &State,
        _: &mut Evidence,
    ) -> Result<(), Refusal> {
        Err(Refusal::Unknown)
    }
}

/// Production owner combining the durable M25 journal and named peer reads.
pub struct ProductionOwner<R = UnavailablePeerReadbacks, A = UnavailableDeclarationAuthorization> {
    pub journal: M25Journal,
    pub peer_readbacks: R,
    pub declaration_authorization: A,
}

impl ProductionOwner<UnavailablePeerReadbacks, UnavailableDeclarationAuthorization> {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Refusal> {
        Ok(Self {
            journal: M25Journal::open(path)?,
            peer_readbacks: UnavailablePeerReadbacks,
            declaration_authorization: UnavailableDeclarationAuthorization,
        })
    }
}

impl ProductionOwner<LauncherOwner, LauncherOwner> {
    /// Compose the journal with the launcher and Board readbacks.
    pub fn managed(path: impl AsRef<Path>, launcher: LauncherOwner) -> Result<Self, Refusal> {
        Ok(Self {
            journal: M25Journal::open(path)?,
            peer_readbacks: launcher.clone(),
            declaration_authorization: launcher,
        })
    }
}

impl<R> ProductionOwner<R, UnavailableDeclarationAuthorization> {
    /// Construct the production adapter with the current peer callbacks.
    pub fn with_peer_readbacks(journal: M25Journal, peer_readbacks: R) -> Self {
        Self {
            journal,
            peer_readbacks,
            declaration_authorization: UnavailableDeclarationAuthorization,
        }
    }
}

impl<R, A> ProductionOwner<R, A> {
    /// Construct the production declaration adapter with its current owner callback.
    pub fn with_declaration_authorization<B>(
        self,
        declaration_authorization: B,
    ) -> ProductionOwner<R, B> {
        ProductionOwner {
            journal: self.journal,
            peer_readbacks: self.peer_readbacks,
            declaration_authorization,
        }
    }

    /// Enter M25 through its production owner and dispatch only durably
    /// qualified effects for this exact input occurrence.
    pub fn invoke(
        &mut self,
        input: &Input<Event>,
        dispatcher: &mut impl M25Dispatcher,
    ) -> Result<(), Refusal>
    where
        R: M25PeerReadbacks,
    {
        crate::launch::handle(self, input)?;
        while self
            .journal
            .dispatch_occurrence(&input.occurrence, dispatcher)?
        {}
        Ok(())
    }

    /// Admit one E380 declaration through the production admission port.
    pub fn declare(
        &mut self,
        input: &Input<Declaration>,
    ) -> Result<crate::Delivery<Option<State>, Effect>, Refusal>
    where
        A: M25DeclarationAuthorization,
    {
        crate::launch::declare(self, input)
    }
}

impl<R: M25PeerReadbacks, A> Owner<Event, State, Effect, Evidence> for ProductionOwner<R, A> {
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<Event, State, Effect>>, Refusal> {
        Owner::original(&mut self.journal, subject, occurrence)
    }

    fn read(&mut self, input: &Input<Event>) -> Result<(Case<State>, Evidence), Refusal> {
        let case = self.journal.case(&input.subject)?.ok_or(Refusal::Unknown)?;
        let mut evidence = Evidence::default();
        self.peer_readbacks
            .board_readback(input, &case.state, &mut evidence)?;
        self.peer_readbacks
            .runtime_readback(input, &case.state, &mut evidence)?;
        self.peer_readbacks
            .relay_readback(input, &case.state, &mut evidence)?;
        Ok((case, evidence))
    }

    fn persist(
        &mut self,
        receipt: Receipt<Event, State, Effect>,
    ) -> Result<Persisted<Event, State, Effect>, Refusal> {
        Owner::persist(&mut self.journal, receipt)
    }
}

impl<R, A: M25DeclarationAuthorization> Admission<Declaration, Option<State>, Effect, Declaration>
    for ProductionOwner<R, A>
{
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<Declaration, Option<State>, Effect>>, Refusal> {
        Admission::original(&mut self.journal, subject, occurrence)
    }

    fn qualify(&mut self, input: &Input<Declaration>) -> Result<Declaration, Refusal> {
        self.declaration_authorization.qualify_declaration(input)
    }

    fn insert(
        &mut self,
        receipt: Receipt<Declaration, Option<State>, Effect>,
    ) -> Result<Persisted<Declaration, Option<State>, Effect>, Refusal> {
        Admission::insert(&mut self.journal, receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Decision, Delivery,
        launch::{Assignment, Claim, Declaration, Home, Native, Phase, Placement, Route, Scope},
    };
    use ix_trace_rs::trace;
    use std::collections::{BTreeMap, BTreeSet};

    // These tests seed typed receipts to isolate journal replay and intent
    // bookkeeping. They do not qualify M33 claims or establish peer evidence.

    fn record(issuer: &str, id: &str) -> crate::Record {
        crate::Record {
            issuer: issuer.into(),
            id: id.into(),
            revision: "r1".into(),
        }
    }

    fn initial_state(phase: Phase) -> State {
        State {
            phase,
            route: Route::Start,
            scope: Scope {
                program: record("ix-board/M03", "factory"),
                role: record("ix-board/registry", "coder"),
                profile: record("ix-runtime/profiles", "codex"),
                lane: "lab:factory:coder".into(),
                assignment: Assignment::Assigned {
                    order: record("ix-board/M12", "order"),
                    epoch: "epoch".into(),
                    task_kind: record("ix-board/registry", "task-kind"),
                    case: record("ix-board/M06", "case"),
                },
            },
            home: Home {
                location: "/test/home".into(),
                sessions: "/test/home/sessions".into(),
                board: "/test/bin/ix-board".into(),
                relay: "/test/bin/agent-msg".into(),
                hooks: BTreeSet::new(),
                generator: record("dev-team/launcher", "home"),
            },
            native: None,
            claim: None,
            verification: None,
            residue: BTreeSet::new(),
        }
    }

    fn claim() -> Claim {
        Claim {
            record: record("ix-runtime/M33", "claim"),
            launch: "m25/test-case".into(),
            preparation: record("ix-runtime/M26", "prepared"),
            reservation: Some(record("ix-runtime/M27", "seat")),
            grant: record("ix-runtime/M27", "grant"),
            operation: record("ix-runtime/M33", "operation"),
            fence: record("ix-runtime/M26", "fence"),
            native: Native {
                thread: "thread".into(),
                pane: "pane".into(),
                process: "process".into(),
                generation: "native-generation".into(),
                provider_generation: "provider-generation".into(),
            },
            placement: Placement::Local,
            expires: 30,
        }
    }

    fn event(id: &str, subject: &str, revision: &str, claim: &Claim) -> Input<Event> {
        Input {
            occurrence: Occurrence {
                issuer: "ix-runtime/M26".into(),
                id: id.into(),
            },
            subject: subject.into(),
            revision: revision.into(),
            version: 1,
            body: Event::Dispatch(Box::new(claim.clone())),
        }
    }

    fn start_receipt(input: Input<Event>, claim: &Claim) -> Receipt<Event, State, Effect> {
        Receipt {
            original: input,
            result: Ok(Decision {
                row: "m25_t06_validating_1_1".into(),
                state: State {
                    phase: Phase::Starting,
                    native: Some(claim.native.clone()),
                    claim: Some(claim.record.clone()),
                    ..initial_state(Phase::Validating)
                },
                effects: vec![Effect::Start(claim.clone())],
                emits: Vec::new(),
                evidence: vec![
                    claim.record.clone(),
                    claim.grant.clone(),
                    claim.preparation.clone(),
                ],
                refusal: None,
            }),
        }
    }

    #[derive(Default)]
    struct ProductionEffectPorts {
        calls: Vec<(EffectOwner, &'static str, Occurrence, u32, Effect)>,
        dispatches: usize,
        receipt: Option<String>,
    }

    impl M25EffectPorts for ProductionEffectPorts {
        fn qualify(
            &mut self,
            owner: EffectOwner,
            occurrence: &Occurrence,
            effect_index: u32,
            effect: &Effect,
        ) -> Result<(), Refusal> {
            self.calls.push((
                owner,
                "qualify",
                occurrence.clone(),
                effect_index,
                effect.clone(),
            ));
            Ok(())
        }

        fn dispatch(
            &mut self,
            owner: EffectOwner,
            occurrence: &Occurrence,
            effect_index: u32,
            effect: &Effect,
        ) -> Result<String, Refusal> {
            self.calls.push((
                owner,
                "dispatch",
                occurrence.clone(),
                effect_index,
                effect.clone(),
            ));
            self.dispatches += 1;
            self.receipt = Some("runtime-start-receipt".into());
            Err(Refusal::Unknown)
        }

        fn receipt(
            &mut self,
            owner: EffectOwner,
            occurrence: &Occurrence,
            effect_index: u32,
            effect: &Effect,
        ) -> Result<Option<String>, Refusal> {
            self.calls.push((
                owner,
                "receipt",
                occurrence.clone(),
                effect_index,
                effect.clone(),
            ));
            Ok(self.receipt.clone())
        }
    }

    #[derive(Default)]
    struct RouteRecordingPorts {
        calls: Vec<(EffectOwner, &'static str, Occurrence, u32, Effect)>,
    }

    impl M25EffectPorts for RouteRecordingPorts {
        fn qualify(
            &mut self,
            owner: EffectOwner,
            occurrence: &Occurrence,
            effect_index: u32,
            effect: &Effect,
        ) -> Result<(), Refusal> {
            self.calls.push((
                owner,
                "qualify",
                occurrence.clone(),
                effect_index,
                effect.clone(),
            ));
            Ok(())
        }

        fn dispatch(
            &mut self,
            owner: EffectOwner,
            occurrence: &Occurrence,
            effect_index: u32,
            effect: &Effect,
        ) -> Result<String, Refusal> {
            self.calls.push((
                owner,
                "dispatch",
                occurrence.clone(),
                effect_index,
                effect.clone(),
            ));
            Ok("owner-receipt".into())
        }

        fn receipt(
            &mut self,
            owner: EffectOwner,
            occurrence: &Occurrence,
            effect_index: u32,
            effect: &Effect,
        ) -> Result<Option<String>, Refusal> {
            self.calls.push((
                owner,
                "receipt",
                occurrence.clone(),
                effect_index,
                effect.clone(),
            ));
            Ok(Some("owner-receipt".into()))
        }
    }

    fn seed_case(journal: &M25Journal, subject: &str) {
        journal
            .connection
            .execute(
                "INSERT INTO m25_cases(subject, revision, sequence, state_json)
             VALUES (?1, 'm25-local/0', 0, ?2)",
                params![
                    subject,
                    serde_json::to_string(&initial_state(Phase::Validating)).unwrap()
                ],
            )
            .unwrap();
    }

    #[test]
    #[trace("FR-1577-AC-2")]
    fn production_dispatcher_routes_effects_to_their_declared_owners() {
        let state = initial_state(Phase::Prepared);
        let native = claim().native;
        let disposition = |owner: &str| {
            Effect::RequestOwnerDisposition(crate::launch::Residue {
                resource: record(owner, "resource"),
                owner: owner.into(),
            })
        };
        let effects = [
            (
                Effect::RequestAssignedSeat(state.scope.clone()),
                EffectOwner::RuntimeAdmission,
            ),
            (
                Effect::SubmitBoardResidue {
                    original: record("dev-team/launcher", "launch"),
                    residue: BTreeSet::new(),
                },
                EffectOwner::Board,
            ),
            (Effect::Start(claim()), EffectOwner::RuntimeStart),
            (
                Effect::RequestRuntimeCleanup {
                    native,
                    authority: record("ix-runtime/M27", "grant"),
                },
                EffectOwner::RuntimeCleanup,
            ),
            (disposition("ix-runtime/M26"), EffectOwner::RuntimeCleanup),
            (disposition("ix-runtime/M27"), EffectOwner::RuntimeCleanup),
            (disposition("ix-relay/M16"), EffectOwner::Relay),
        ];
        let occurrence = Occurrence {
            issuer: "ix-runtime/M26".into(),
            id: "routing".into(),
        };
        let mut dispatcher = ProductionDispatcher {
            ports: RouteRecordingPorts::default(),
        };
        for (effect, _) in &effects {
            dispatcher.qualify(&occurrence, 7, effect).unwrap();
            assert_eq!(
                dispatcher.dispatch(&occurrence, 7, effect),
                Ok("owner-receipt".into())
            );
            assert_eq!(
                dispatcher.receipt(&occurrence, 7, effect),
                Ok(Some("owner-receipt".into()))
            );
        }
        for (index, (_, expected_owner)) in effects.iter().enumerate() {
            for phase_offset in 0..3 {
                assert_eq!(
                    dispatcher.ports.calls[index * 3 + phase_offset].0,
                    *expected_owner
                );
            }
        }
        assert!(
            dispatcher
                .ports
                .calls
                .iter()
                .all(|call| call.2 == occurrence && call.3 == 7)
        );
        assert_eq!(
            effect_owner(&disposition("unregistered-owner")),
            Err(Refusal::Authority)
        );
    }

    #[test]
    #[trace("FR-1577-AC-2", "FR-020-AC-5")]
    fn production_dispatcher_reads_back_uncertain_start_without_a_second_dispatch() {
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("m25.sqlite");
        let occurrence = Occurrence {
            issuer: "ix-runtime/M26".into(),
            id: "start-uncertain".into(),
        };
        let input = event(&occurrence.id, "m25/test-case", "m25-local/0", &claim());
        let mut journal = M25Journal::open(&database).unwrap();
        seed_case(&journal, &input.subject);
        journal
            .commit(
                start_receipt(input, &claim()),
                "event",
                Some("m25-local/0"),
                None,
            )
            .unwrap();

        let mut dispatcher = ProductionDispatcher {
            ports: ProductionEffectPorts::default(),
        };
        assert_eq!(
            journal.dispatch_occurrence(&occurrence, &mut dispatcher),
            Err(Refusal::Unknown)
        );
        assert!(
            journal
                .dispatch_occurrence(&occurrence, &mut dispatcher)
                .unwrap()
        );
        assert!(
            !journal
                .dispatch_occurrence(&occurrence, &mut dispatcher)
                .unwrap()
        );
        assert_eq!(dispatcher.ports.dispatches, 1);
        assert_eq!(
            dispatcher.ports.calls,
            vec![
                (
                    EffectOwner::RuntimeStart,
                    "qualify",
                    occurrence.clone(),
                    0,
                    Effect::Start(claim())
                ),
                (
                    EffectOwner::RuntimeStart,
                    "dispatch",
                    occurrence.clone(),
                    0,
                    Effect::Start(claim())
                ),
                (
                    EffectOwner::RuntimeStart,
                    "receipt",
                    occurrence.clone(),
                    0,
                    Effect::Start(claim())
                ),
            ]
        );

        let mut refusing = ProductionDispatcher::default();
        assert_eq!(
            refusing.qualify(&occurrence, 1, &Effect::Start(claim())),
            Err(Refusal::Unknown)
        );
    }

    #[derive(Default)]
    struct RecordingDispatcher {
        calls: Vec<(Occurrence, u32, Effect)>,
        readbacks: BTreeMap<String, String>,
        uncertain_after_call: bool,
    }

    impl RecordingDispatcher {
        fn key(occurrence: &Occurrence, effect_index: u32, effect: &Effect) -> String {
            format!(
                "{}:{}:{}:{}",
                occurrence.issuer,
                occurrence.id,
                effect_index,
                serde_json::to_string(effect).unwrap()
            )
        }
    }

    impl M25Dispatcher for RecordingDispatcher {
        fn qualify(
            &mut self,
            _occurrence: &Occurrence,
            _effect_index: u32,
            _effect: &Effect,
        ) -> Result<(), Refusal> {
            Ok(())
        }

        fn dispatch(
            &mut self,
            occurrence: &Occurrence,
            effect_index: u32,
            effect: &Effect,
        ) -> Result<String, Refusal> {
            self.calls
                .push((occurrence.clone(), effect_index, effect.clone()));
            if self.uncertain_after_call {
                return Err(Refusal::Unknown);
            }
            let receipt = format!("owner-receipt-{}", self.calls.len());
            self.readbacks
                .insert(Self::key(occurrence, effect_index, effect), receipt.clone());
            Ok(receipt)
        }

        fn receipt(
            &mut self,
            occurrence: &Occurrence,
            effect_index: u32,
            effect: &Effect,
        ) -> Result<Option<String>, Refusal> {
            Ok(self
                .readbacks
                .get(&Self::key(occurrence, effect_index, effect))
                .cloned())
        }
    }

    #[derive(Clone, Copy, Eq, PartialEq)]
    enum RefusingPeer {
        Board,
        Runtime,
        Relay,
    }

    #[derive(Default)]
    struct RecordingPeerReadbacks {
        refusing: Option<RefusingPeer>,
        calls: Vec<&'static str>,
    }

    impl M25PeerReadbacks for RecordingPeerReadbacks {
        fn board_readback(
            &mut self,
            _: &Input<Event>,
            _: &State,
            _: &mut Evidence,
        ) -> Result<(), Refusal> {
            self.calls.push("board");
            if self.refusing == Some(RefusingPeer::Board) {
                Err(Refusal::Unknown)
            } else {
                Ok(())
            }
        }

        fn runtime_readback(
            &mut self,
            _: &Input<Event>,
            _: &State,
            _: &mut Evidence,
        ) -> Result<(), Refusal> {
            self.calls.push("runtime");
            if self.refusing == Some(RefusingPeer::Runtime) {
                Err(Refusal::Unknown)
            } else {
                Ok(())
            }
        }

        fn relay_readback(
            &mut self,
            _: &Input<Event>,
            _: &State,
            _: &mut Evidence,
        ) -> Result<(), Refusal> {
            self.calls.push("relay");
            if self.refusing == Some(RefusingPeer::Relay) {
                Err(Refusal::Unknown)
            } else {
                Ok(())
            }
        }
    }

    /// Declaration authorization and peer reads are test-supplied here. The
    /// test shows the production entry, journal and reducer hold no fixed role
    /// set; it does not show a working peer connection.
    struct SuppliedPeerReadbacks(Evidence);

    impl M25PeerReadbacks for SuppliedPeerReadbacks {
        fn board_readback(
            &mut self,
            _: &Input<Event>,
            _: &State,
            into: &mut Evidence,
        ) -> Result<(), Refusal> {
            *into = self.0.clone();
            Ok(())
        }

        fn runtime_readback(
            &mut self,
            _: &Input<Event>,
            _: &State,
            _: &mut Evidence,
        ) -> Result<(), Refusal> {
            Ok(())
        }

        fn relay_readback(
            &mut self,
            _: &Input<Event>,
            _: &State,
            _: &mut Evidence,
        ) -> Result<(), Refusal> {
            Ok(())
        }
    }

    #[test]
    #[trace("FR-1577-AC-1", "FR-1577-AC-2", "FR-1577-AC-6")]
    fn new_role_and_task_kind_launch_and_missing_placement_refuses() {
        let prepared = initial_state(Phase::Prepared);
        let mut scope = prepared.scope.clone();
        scope.role = record("ix-board/registry", "performance-auditor");
        let Assignment::Assigned { task_kind, .. } = &mut scope.assignment else {
            panic!("the base scope is assigned")
        };
        *task_kind = record("ix-board/registry", "load-audit");
        let declaration = Declaration {
            scope: scope.clone(),
            home: prepared.home.clone(),
            route: Route::Start,
            preparation_bound: 1,
        };

        let directory = tempfile::tempdir().unwrap();
        let journal = M25Journal::open(directory.path().join("m25.sqlite")).unwrap();
        let mut claim = claim();
        claim.launch = "m25/managed-declaration".into();
        let evidence = Evidence {
            scope: Some(scope.clone()),
            observed_home: Some(prepared.home.clone()),
            preparation: Some(claim.preparation.clone()),
            seat: claim.reservation.clone(),
            now: Some(29),
            ..Default::default()
        };
        let mut owner =
            ProductionOwner::with_peer_readbacks(journal, SuppliedPeerReadbacks(evidence))
                .with_declaration_authorization(FixedDeclarationAuthorization(declaration.clone()));
        let Delivery::Recorded(declared) = owner.declare(&declaration_input(declaration)).unwrap()
        else {
            panic!("the first declaration must be recorded")
        };
        assert_eq!(declared.row, "M25-T01");

        let mut dispatcher = RecordingDispatcher::default();
        let mut step = |owner: &mut ProductionOwner<_, _>, issuer: &str, id: &str, body: Event| {
            let revision = owner
                .journal
                .case("m25/managed-declaration")
                .unwrap()
                .unwrap()
                .revision;
            let input = Input {
                occurrence: Occurrence {
                    issuer: issuer.into(),
                    id: id.into(),
                },
                subject: "m25/managed-declaration".into(),
                revision,
                version: 1,
                body,
            };
            owner.invoke(&input, &mut dispatcher)
        };
        step(
            &mut owner,
            "dev-team/launcher",
            "home",
            Event::HomePrepared(prepared.home.clone()),
        )
        .unwrap();
        step(
            &mut owner,
            "dev-team/launcher",
            "admission",
            Event::AssignedAdmission,
        )
        .unwrap();

        // No approved placement claim has been read: the launch is refused.
        assert_eq!(
            step(
                &mut owner,
                "ix-runtime/M26",
                "unplaced",
                Event::Dispatch(Box::new(claim.clone())),
            ),
            Err(Refusal::Unknown)
        );
        let refused = owner
            .journal
            .case("m25/managed-declaration")
            .unwrap()
            .unwrap();
        assert_eq!(refused.state.phase, Phase::Validating);

        owner.peer_readbacks.0.claim = Some(claim.clone());
        step(
            &mut owner,
            "ix-runtime/M26",
            "placed",
            Event::Dispatch(Box::new(claim.clone())),
        )
        .unwrap();
        let started = owner
            .journal
            .case("m25/managed-declaration")
            .unwrap()
            .unwrap();
        assert_eq!(started.state.phase, Phase::Starting);
        assert_eq!(started.state.scope, scope);
        let effects: Vec<_> = dispatcher.calls.iter().map(|call| &call.2).collect();
        assert_eq!(
            effects,
            vec![
                &Effect::RequestAssignedSeat(scope.clone()),
                &Effect::Start(claim)
            ]
        );
    }

    struct FixedDeclarationAuthorization(Declaration);

    impl M25DeclarationAuthorization for FixedDeclarationAuthorization {
        fn qualify_declaration(&mut self, _: &Input<Declaration>) -> Result<Declaration, Refusal> {
            Ok(self.0.clone())
        }
    }

    fn invalid_home_declaration() -> Declaration {
        let state = initial_state(Phase::Declared);
        Declaration {
            scope: state.scope,
            home: Home {
                sessions: "/test/home/wrong-sessions".into(),
                ..state.home
            },
            route: Route::Start,
            preparation_bound: 1,
        }
    }

    fn declaration_input(declaration: Declaration) -> Input<Declaration> {
        Input {
            occurrence: Occurrence {
                issuer: "dev-team/launcher".into(),
                id: "managed-declaration".into(),
            },
            subject: "m25/managed-declaration".into(),
            revision: "m25-local/0".into(),
            version: 1,
            body: declaration,
        }
    }

    #[test]
    #[trace("FR-1577-AC-1")]
    fn production_entry_uses_admission_port_and_checks_home_with_authorized_declaration() {
        let directory = tempfile::tempdir().unwrap();
        let declaration = invalid_home_declaration();
        let input = declaration_input(declaration.clone());
        let journal = M25Journal::open(directory.path().join("m25.sqlite")).unwrap();
        let mut owner = ProductionOwner::with_peer_readbacks(journal, UnavailablePeerReadbacks)
            .with_declaration_authorization(FixedDeclarationAuthorization(declaration));

        let delivery = owner.declare(&input).unwrap();
        let Delivery::Recorded(decision) = delivery else {
            panic!("the first declaration must be recorded")
        };
        assert_eq!(decision.row, "M25-T02");
        assert_eq!(decision.refusal, Some(Refusal::Scope));
        assert_eq!(decision.state, None);

        let directory = tempfile::tempdir().unwrap();
        let journal = M25Journal::open(directory.path().join("m25.sqlite")).unwrap();
        let mut owner = ProductionOwner::with_peer_readbacks(journal, UnavailablePeerReadbacks);
        assert_eq!(owner.declare(&input), Err(Refusal::Unknown));
        let receipt_count: i64 = owner
            .journal
            .connection
            .query_row("SELECT COUNT(*) FROM m25_receipts", [], |row| row.get(0))
            .unwrap();
        assert_eq!(receipt_count, 0);
    }

    #[test]
    #[trace("FR-1577-AC-2")]
    fn production_entry_refuses_at_each_unavailable_peer_read_before_dispatch() {
        for (refusing, expected_calls) in [
            (RefusingPeer::Board, vec!["board"]),
            (RefusingPeer::Runtime, vec!["board", "runtime"]),
            (RefusingPeer::Relay, vec!["board", "runtime", "relay"]),
        ] {
            let directory = tempfile::tempdir().unwrap();
            let input = event(
                "managed-launch",
                "m25/managed-case",
                "m25-local/0",
                &claim(),
            );
            let journal = M25Journal::open(directory.path().join("m25.sqlite")).unwrap();
            seed_case(&journal, &input.subject);
            let peer_readbacks = RecordingPeerReadbacks {
                refusing: Some(refusing),
                calls: Vec::new(),
            };
            let mut owner = ProductionOwner::with_peer_readbacks(journal, peer_readbacks);
            let mut dispatcher = RecordingDispatcher::default();

            assert_eq!(owner.invoke(&input, &mut dispatcher), Err(Refusal::Unknown));
            assert_eq!(owner.peer_readbacks.calls, expected_calls);
            assert!(dispatcher.calls.is_empty());
            let receipt_count: i64 = owner
                .journal
                .connection
                .query_row("SELECT COUNT(*) FROM m25_receipts", [], |row| row.get(0))
                .unwrap();
            assert_eq!(receipt_count, 0);
        }
    }

    #[test]
    #[trace("FR-1577-AC-2", "FR-020-AC-5")]
    fn typed_start_replay_conflict_reopen_and_invocation_are_occurrence_scoped() {
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("m25.sqlite");
        let mut journal = M25Journal::open(&database).unwrap();
        let claim = claim();
        let event_a = event("dispatch-a", "m25/case-a", "m25-local/0", &claim);
        let event_b = event("dispatch-b", "m25/case-b", "m25-local/0", &claim);
        seed_case(&journal, &event_a.subject);
        seed_case(&journal, &event_b.subject);
        let receipt_a = start_receipt(event_a.clone(), &claim);
        let receipt_b = start_receipt(event_b.clone(), &claim);
        assert!(matches!(
            journal
                .commit(receipt_a, "event", Some("m25-local/0"), None)
                .unwrap(),
            Persisted::Inserted(_)
        ));
        journal
            .commit(receipt_b.clone(), "event", Some("m25-local/0"), None)
            .unwrap();
        drop(journal);

        let mut journal = M25Journal::open(&database).unwrap();
        assert_eq!(
            crate::launch::handle(&mut journal, &event_b),
            Ok(Delivery::Replayed(receipt_b.result.clone().unwrap()))
        );
        let mut changed = event_b.clone();
        let mut changed_claim = claim.clone();
        changed_claim.expires += 1;
        changed.body = Event::Dispatch(Box::new(changed_claim));
        assert_eq!(
            crate::launch::handle(&mut journal, &changed),
            Err(Refusal::Conflict)
        );

        let mut dispatcher = RecordingDispatcher::default();
        assert!(
            journal
                .dispatch_occurrence(&event_b.occurrence, &mut dispatcher)
                .unwrap()
        );
        assert!(
            !journal
                .dispatch_occurrence(&event_b.occurrence, &mut dispatcher)
                .unwrap()
        );
        assert_eq!(
            dispatcher.calls,
            vec![(event_b.occurrence.clone(), 0, Effect::Start(claim))]
        );
        let status_a: String = journal.connection.query_row(
            "SELECT status FROM m25_effect_intents WHERE issuer=?1 AND occurrence_id=?2 AND effect_index=0",
            params![event_a.occurrence.issuer, event_a.occurrence.id],
            |row| row.get(0),
        ).unwrap();
        let status_b: String = journal.connection.query_row(
            "SELECT status FROM m25_effect_intents WHERE issuer=?1 AND occurrence_id=?2 AND effect_index=0",
            params![event_b.occurrence.issuer, event_b.occurrence.id],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(status_a, "pending");
        assert_eq!(status_b, "settled");
    }

    #[test]
    #[trace("FR-1577-AC-2", "FR-020-AC-5")]
    fn uncertain_start_readback_after_reopen_never_invokes_twice() {
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("m25.sqlite");
        let claim = claim();
        let input = event("dispatch-uncertain", "m25/test-case", "m25-local/0", &claim);
        let mut journal = M25Journal::open(&database).unwrap();
        seed_case(&journal, &input.subject);
        journal
            .commit(
                start_receipt(input.clone(), &claim),
                "event",
                Some("m25-local/0"),
                None,
            )
            .unwrap();

        let mut first = RecordingDispatcher {
            uncertain_after_call: true,
            ..Default::default()
        };
        assert_eq!(
            journal.dispatch_occurrence(&input.occurrence, &mut first),
            Err(Refusal::Unknown)
        );
        assert_eq!(
            first.calls,
            vec![(input.occurrence.clone(), 0, Effect::Start(claim.clone()))]
        );
        drop(journal);

        let mut journal = M25Journal::open(&database).unwrap();
        let mut readback = RecordingDispatcher::default();
        readback.readbacks.insert(
            RecordingDispatcher::key(&input.occurrence, 0, &Effect::Start(claim)),
            "m33-owner-receipt".into(),
        );
        assert!(
            journal
                .dispatch_occurrence(&input.occurrence, &mut readback)
                .unwrap()
        );
        assert!(readback.calls.is_empty());
        assert!(
            !journal
                .dispatch_occurrence(&input.occurrence, &mut readback)
                .unwrap()
        );
        let status: String = journal.connection.query_row(
            "SELECT status FROM m25_effect_intents WHERE issuer=?1 AND occurrence_id=?2 AND effect_index=0",
            params![input.occurrence.issuer, input.occurrence.id],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(status, "settled");
    }

    #[test]
    #[trace("FR-020-AC-5")]
    fn cleanup_effects_settle_independently_by_occurrence_and_effect_index() {
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("m25.sqlite");
        let input = event("cleanup", "m25/test-case", "m25-local/0", &claim());
        let first = crate::launch::Residue {
            resource: record("ix-runtime/M27", "seat-a"),
            owner: "ix-runtime/M27".into(),
        };
        let second = crate::launch::Residue {
            resource: record("ix-relay/M16", "pane-b"),
            owner: "ix-relay/M16".into(),
        };
        let receipt = Receipt {
            original: input.clone(),
            result: Ok(Decision {
                row: "m25_t19_failed_1_1".into(),
                state: initial_state(Phase::Cleaning),
                effects: vec![
                    Effect::RequestOwnerDisposition(first.clone()),
                    Effect::RequestOwnerDisposition(second.clone()),
                ],
                emits: Vec::new(),
                evidence: Vec::new(),
                refusal: None,
            }),
        };
        let mut journal = M25Journal::open(&database).unwrap();
        seed_case(&journal, &input.subject);
        journal
            .commit(receipt, "event", Some("m25-local/0"), None)
            .unwrap();
        let mut dispatcher = RecordingDispatcher::default();
        assert!(
            journal
                .dispatch_occurrence(&input.occurrence, &mut dispatcher)
                .unwrap()
        );
        let mut statuses: Vec<String> = journal.connection.prepare(
            "SELECT status FROM m25_effect_intents WHERE issuer=?1 AND occurrence_id=?2 ORDER BY effect_index",
        ).unwrap().query_map(params![input.occurrence.issuer, input.occurrence.id], |row| row.get(0))
            .unwrap().map(Result::unwrap).collect();
        assert_eq!(statuses, vec!["settled", "pending"]);
        assert!(
            journal
                .dispatch_occurrence(&input.occurrence, &mut dispatcher)
                .unwrap()
        );
        statuses = journal.connection.prepare(
            "SELECT status FROM m25_effect_intents WHERE issuer=?1 AND occurrence_id=?2 ORDER BY effect_index",
        ).unwrap().query_map(params![input.occurrence.issuer, input.occurrence.id], |row| row.get(0))
            .unwrap().map(Result::unwrap).collect();
        assert_eq!(statuses, vec!["settled", "settled"]);
        assert_eq!(
            dispatcher.calls,
            vec![
                (
                    input.occurrence.clone(),
                    0,
                    Effect::RequestOwnerDisposition(first)
                ),
                (
                    input.occurrence.clone(),
                    1,
                    Effect::RequestOwnerDisposition(second)
                ),
            ]
        );
    }

    #[test]
    #[trace("FR-1577-AC-2", "FR-020-AC-5")]
    fn first_transition_revision_is_monotone_and_wrong_kind_conflicts_before_decode() {
        let directory = tempfile::tempdir().unwrap();
        let mut journal = M25Journal::open(directory.path().join("m25.sqlite")).unwrap();
        let claim = claim();
        let input = event("first", "m25/test-case", "m25-local/0", &claim);
        seed_case(&journal, &input.subject);
        journal
            .commit(
                start_receipt(input.clone(), &claim),
                "event",
                Some("m25-local/0"),
                None,
            )
            .unwrap();
        assert_eq!(
            journal.case(&input.subject).unwrap().unwrap().revision,
            "m25-local/1"
        );
        let stale = start_receipt(
            event("stale", &input.subject, "m25-local/0", &claim),
            &claim,
        );
        assert_eq!(
            journal.commit(stale, "event", Some("m25-local/0"), None),
            Err(Refusal::Stale)
        );

        journal
            .connection
            .execute(
                "INSERT INTO m25_receipts(issuer, occurrence_id, kind, subject, receipt_json)
             VALUES (?1, ?2, 'declaration', ?3, 'not-json')",
                params!["ix-runtime/M26", "cross-kind", input.subject],
            )
            .unwrap();
        let reused = event("cross-kind", &input.subject, "m25-local/1", &claim);
        assert_eq!(
            <M25Journal as Owner<Event, State, Effect, Evidence>>::original(
                &mut journal,
                &reused.subject,
                &reused.occurrence
            ),
            Err(Refusal::Conflict)
        );
        assert_eq!(
            journal.commit(start_receipt(reused, &claim), "event", None, None),
            Err(Refusal::Conflict)
        );
    }

    #[test]
    #[trace("FR-1577-AC-2")]
    fn managed_owner_refuses_missing_peer_reads_before_dispatch() {
        let directory = tempfile::tempdir().unwrap();
        let mut journal = M25Journal::open(directory.path().join("m25.sqlite")).unwrap();
        let input = Input {
            occurrence: Occurrence {
                issuer: "dev-team/launcher".into(),
                id: "e380-unqualified".into(),
            },
            subject: "m25/test-case".into(),
            revision: "owner-revision".into(),
            version: 1,
            body: Event::Cancel(record("dev-team/launcher", "cancel")),
        };
        assert_eq!(
            crate::launch::handle(&mut journal, &input),
            Err(Refusal::Unknown)
        );
        let mut dispatcher = RecordingDispatcher::default();
        assert!(
            !journal
                .dispatch_occurrence(&input.occurrence, &mut dispatcher)
                .unwrap()
        );
        assert!(dispatcher.calls.is_empty());
    }
}
