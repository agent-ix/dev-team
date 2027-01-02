//! Durable dev-team M25 receipt and effect-intent owner.

use std::path::Path;

use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::{
    Admission, Case, Input, Occurrence, Owner, Persisted, Receipt, Refusal,
    launch::{Declaration, Effect, Event, Evidence, State},
};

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
               subject TEXT NOT NULL,
               receipt_json TEXT NOT NULL,
               PRIMARY KEY (issuer, occurrence_id)
             );
             CREATE TABLE IF NOT EXISTS m25_effect_intents (
               issuer TEXT NOT NULL,
               occurrence_id TEXT NOT NULL,
               effects_json TEXT NOT NULL,
               status TEXT NOT NULL CHECK(status IN ('pending','attempted','settled')),
               dispatch_receipt TEXT,
               PRIMARY KEY (issuer, occurrence_id),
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
    ) -> Result<Option<Receipt<E, S, F>>, Refusal>
    where
        E: serde::de::DeserializeOwned,
        S: serde::de::DeserializeOwned,
        F: serde::de::DeserializeOwned,
    {
        let json = self
            .connection
            .query_row(
                "SELECT receipt_json FROM m25_receipts WHERE issuer=?1 AND occurrence_id=?2",
                params![occurrence.issuer, occurrence.id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        json.map(|value| serde_json::from_str(&value).map_err(|_| Refusal::Unknown))
            .transpose()
    }

    #[implements("FR-1577-AC-2")]
    fn commit<E, S, F>(
        &mut self,
        receipt: Receipt<E, S, F>,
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
                "SELECT receipt_json FROM m25_receipts WHERE issuer=?1 AND occurrence_id=?2",
                params![occurrence.issuer, occurrence.id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        if let Some(json) = existing {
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
                params![subject, receipt.original.revision, state_json],
            ).map_err(|_| Refusal::Conflict)?;
        }

        let receipt_json = serde_json::to_string(&receipt).map_err(|_| Refusal::Unknown)?;
        tx.execute(
            "INSERT INTO m25_receipts(issuer, occurrence_id, subject, receipt_json) VALUES (?1, ?2, ?3, ?4)",
            params![occurrence.issuer, occurrence.id, subject, receipt_json],
        ).map_err(|_| Refusal::Unknown)?;
        let effects = receipt
            .result
            .as_ref()
            .map(|decision| decision.effects.clone())
            .unwrap_or_default();
        if !effects.is_empty() {
            let effects_json = serde_json::to_string(&effects).map_err(|_| Refusal::Unknown)?;
            tx.execute(
                "INSERT INTO m25_effect_intents(issuer, occurrence_id, effects_json, status)
                 VALUES (?1, ?2, ?3, 'pending')",
                params![occurrence.issuer, occurrence.id, effects_json],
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
        self.receipt(subject, occurrence)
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
        self.commit(receipt, Some(&expected), None)
    }
}

impl Admission<Declaration, Option<State>, Effect, Declaration> for M25Journal {
    fn original(
        &mut self,
        subject: &str,
        occurrence: &Occurrence,
    ) -> Result<Option<Receipt<Declaration, Option<State>, Effect>>, Refusal> {
        self.receipt(subject, occurrence)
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
        self.commit(receipt, None, state.map(Some))
    }
}

/// Production effect dispatch boundary. Implementations qualify the exact
/// effect and claim before a provider call.
pub trait M25Dispatcher {
    fn qualify(&mut self, effects: &[Effect]) -> Result<(), Refusal>;
    fn dispatch(&mut self, effects: &[Effect]) -> Result<String, Refusal>;
    fn receipt(&mut self, effects: &[Effect]) -> Result<Option<String>, Refusal>;
}

/// Peer adapter used while authenticated owner APIs are absent.
pub struct UnavailableDispatcher;
impl M25Dispatcher for UnavailableDispatcher {
    fn qualify(&mut self, _effects: &[Effect]) -> Result<(), Refusal> {
        Err(Refusal::Unknown)
    }
    fn dispatch(&mut self, _effects: &[Effect]) -> Result<String, Refusal> {
        Err(Refusal::Unknown)
    }
    fn receipt(&mut self, _effects: &[Effect]) -> Result<Option<String>, Refusal> {
        Err(Refusal::Unknown)
    }
}

impl M25Journal {
    /// Resolve one durable intent; an uncertain attempt is read back, never retried.
    #[implements("FR-1577-AC-2")]
    pub fn dispatch_next(&mut self, dispatcher: &mut impl M25Dispatcher) -> Result<bool, Refusal> {
        let row = self
            .connection
            .query_row(
                "SELECT issuer, occurrence_id, effects_json, status FROM m25_effect_intents
             WHERE status != 'settled' ORDER BY rowid LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                    ))
                },
            )
            .optional()
            .map_err(|_| Refusal::Unknown)?;
        let Some((issuer, id, json, status)) = row else {
            return Ok(false);
        };
        let effects: Vec<Effect> = serde_json::from_str(&json).map_err(|_| Refusal::Unknown)?;
        if status == "attempted" {
            if let Some(receipt) = dispatcher.receipt(&effects)? {
                self.connection.execute(
                    "UPDATE m25_effect_intents SET status='settled', dispatch_receipt=?1 WHERE issuer=?2 AND occurrence_id=?3 AND status='attempted'",
                    params![receipt, issuer, id],
                ).map_err(|_| Refusal::Unknown)?;
                return Ok(true);
            }
            return Err(Refusal::Unknown);
        }
        dispatcher.qualify(&effects)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Refusal::Unknown)?;
        let changed = tx.execute(
            "UPDATE m25_effect_intents SET status='attempted' WHERE issuer=?1 AND occurrence_id=?2 AND status='pending'",
            params![issuer, id],
        ).map_err(|_| Refusal::Unknown)?;
        if changed != 1 {
            return Err(Refusal::Conflict);
        }
        tx.commit().map_err(|_| Refusal::Unknown)?;
        let receipt = dispatcher.dispatch(&effects)?;
        self.connection.execute(
            "UPDATE m25_effect_intents SET status='settled', dispatch_receipt=?1 WHERE issuer=?2 AND occurrence_id=?3 AND status='attempted'",
            params![receipt, issuer, id],
        ).map_err(|_| Refusal::Unknown)?;
        Ok(true)
    }
}

/// Production owner combining durable state and the refusing peer boundary.
pub struct ProductionOwner {
    pub journal: M25Journal,
}

impl ProductionOwner {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Refusal> {
        Ok(Self {
            journal: M25Journal::open(path)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Decision;
    use ix_trace_rs::trace;

    fn input(id: &str, body: &str, revision: &str) -> Input<String> {
        Input {
            occurrence: Occurrence {
                issuer: "dev-team/test-owner".into(),
                id: id.into(),
            },
            subject: "m25/test-case".into(),
            revision: revision.into(),
            version: 1,
            body: body.into(),
        }
    }

    fn accepted(
        input: Input<String>,
        state: &str,
        effects: Vec<String>,
    ) -> Receipt<String, String, String> {
        Receipt {
            original: input,
            result: Ok(Decision {
                row: "m25-test-transition".into(),
                state: state.into(),
                effects,
                emits: Vec::new(),
                evidence: Vec::new(),
                refusal: None,
            }),
        }
    }

    #[test]
    #[trace("FR-1577-AC-2")]
    fn receipt_state_and_single_effect_intent_commit_atomically_with_exact_replay() {
        let directory = tempfile::tempdir().unwrap();
        let mut journal = M25Journal::open(directory.path().join("m25.sqlite")).unwrap();
        let created = accepted(
            input("e380", "declaration", "owner-rev-1"),
            "declared",
            Vec::new(),
        );
        assert!(matches!(
            journal
                .commit(created, None, Some("declared".to_owned()))
                .unwrap(),
            Persisted::Inserted(_)
        ));

        let event = input("e141", "seat-request", "owner-rev-1");
        let receipt = accepted(event.clone(), "validating", vec!["request-seat".into()]);
        assert!(matches!(
            journal
                .commit(receipt.clone(), Some("owner-rev-1"), None)
                .unwrap(),
            Persisted::Inserted(_)
        ));
        let stored: (String, String) = journal
            .connection
            .query_row(
                "SELECT revision, state_json FROM m25_cases WHERE subject=?1",
                ["m25/test-case"],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(stored.0, "m25-local/1");
        assert_eq!(stored.1, "\"validating\"");

        let replay = journal
            .receipt::<String, String, String>("m25/test-case", &event.occurrence)
            .unwrap()
            .unwrap();
        assert_eq!(replay, receipt);
        let changed = input("e141", "different-seat-request", "owner-rev-1");
        assert_ne!(replay.original, changed);
        let effect_status: String = journal
            .connection
            .query_row(
                "SELECT status FROM m25_effect_intents WHERE issuer=?1 AND occurrence_id=?2",
                params![event.occurrence.issuer, event.occurrence.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(effect_status, "pending");

        let stale = accepted(
            input("e145", "activation", "old-revision"),
            "active",
            Vec::new(),
        );
        assert_eq!(
            journal.commit(stale, Some("old-revision"), None),
            Err(Refusal::Stale)
        );
    }

    #[test]
    #[trace("FR-1577-AC-2")]
    fn managed_owner_refuses_missing_peer_reads_before_dispatch() {
        struct NeverCalled;
        impl M25Dispatcher for NeverCalled {
            fn qualify(&mut self, _: &[Effect]) -> Result<(), Refusal> {
                panic!("peer is unavailable")
            }
            fn dispatch(&mut self, _: &[Effect]) -> Result<String, Refusal> {
                panic!("provider must not run")
            }
            fn receipt(&mut self, _: &[Effect]) -> Result<Option<String>, Refusal> {
                panic!("no attempted intent")
            }
        }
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
            body: Event::Cancel(crate::Record {
                issuer: "dev-team/launcher".into(),
                id: "cancel".into(),
                revision: "1".into(),
            }),
        };
        assert_eq!(
            crate::launch::handle(&mut journal, &input),
            Err(Refusal::Unknown)
        );
        let mut dispatcher = NeverCalled;
        assert_eq!(journal.dispatch_next(&mut dispatcher), Ok(false));
    }
}
