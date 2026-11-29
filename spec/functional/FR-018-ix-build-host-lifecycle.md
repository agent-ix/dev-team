---
id: FR-018
title: Control ix-build admission and host-tool updates
type: FR
relationships:
  - target: ix://agent-ix/dev-team/US-003
    type: satisfies
  - target: ix://agent-ix/dev-team/FR-005
    type: depends_on
---
# FR-018: Control ix-build admission and host-tool updates

## Description

ix-build SHALL persist operator admission holds, update its installed tools as
an atomic recoverable transaction, validate policy writes, and reject state
stores whose declared minimum reader is newer than the running reader.

## Process

| Process | Responsibility |
|---|---|
| Scheduler | Grants leases only while admission is open and normal resource rules pass. |
| Queue controller | Persists an operator hold or resumes admission under the admission lock. |
| Installer | Preflights, acquires bounded publication locks, swaps compatible tools, verifies them, and commits or recovers the transaction. |
| Policy writer | Validates a typed key and the complete policy before atomically replacing it. |
| State reader | Checks the store header before decoding request records. |

## Admission states

| State | Event | Next state | Effect |
|---|---|---|---|
| `open` | `queue pause` | `held` | New leases wait; queued order and age remain; running commands continue. |
| `held` | `queue resume` after transaction recovery | `open` | Normal admission resumes with the same queued requests. |
| any | Pause while held, or resume while open | same | Refuse the invalid transition with `IB_INVALID_TRANSITION`; do not change the hold. |

An install drain is a bounded publication-lock wait, separate from an operator
queue hold. It does not terminate running commands or cancel queued requests.

## Install transaction

| Stage | Action | Failure or interruption |
|---|---|---|
| Check | Verify ownership, compatibility, and inputs before publication locks. | Refuse before swapping tools. |
| Publication locks | Acquire the required locks within the shorter of 30 seconds, `--drain-timeout-ms`, and `install_drain_timeout_ms`. | Leave existing tools active. |
| Swap and verify | Back up each replaced file, publish the compatible tools, then verify them. | Restore backups before reporting failure or opening admission after recovery. |
| Commit | Record the verified replacement and remove the transaction journal. | A committed journal keeps the verified replacement. |
| Recovery | Read the retained journal and finish rollback or preserve a committed replacement. | If a required backup is unreadable, keep admission held for recovery. |

## Events and data

| Change | Durable data | Observable result |
|---|---|---|
| Queue pause or resume | `queue-hold.json`; a hold carries `id`, `since_ms`, `alert_after_ms`, `reason`, and `deadline_ms`. | `status.queue_hold`, `ix_build_queue_paused`, `ix_build_queue_hold_age_seconds`, and `ix_build_queue_hold_alert_after_seconds` show the current state; request transition history is unchanged. |
| Install stage or recovery | `install-transaction.json` and backups for files being replaced. | Command result and `status` report held admission during recovery; the journal distinguishes committed from uncommitted work. |
| Policy update | Previous policy backup and `policy-ledger.json` hash record. | `policy set` prints the field's before and after values. |
| Store write | `state.json` header contains `schema_version` and `min_reader_version`. | An incompatible reader returns `IB_STORE_VERSION` with upgrade guidance before decoding request payloads. |

Queue controls do not synthesize request transition events. A queue hold is
durable current state; request events continue to describe request transitions.

## Rules

- A store reader checks `min_reader_version` before decoding request payloads.
  Legacy schema 1 remains readable and is upgraded on write; current state uses
  schema 2 and the writer's minimum-reader version.
- `policy set KEY VALUE` accepts only a typed valid value and a policy that
  passes cross-field checks. Invalid input leaves the policy and audit record
  unchanged. `max_bytes` requires `target_root`.
- `install-tools --drain` defaults to no queue hold. A compatible install
  preserves running leases and the scheduler; later launches use the verified
  replacement. A failed or interrupted uncommitted swap restores its backup
  before admission opens. `queue resume` performs recovery before releasing a
  hold.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-018-AC-1 | Pausing a queue survives process restart, blocks new grants without changing queued order, age, or running work, and publishes the held state. Resume restores admission; repeated pause/resume in the wrong state returns `IB_INVALID_TRANSITION` without changing state. | Test |
| FR-018-AC-2 | A compatible install with active work preserves its leases and uses the verified replacement for later launches; drain lock acquisition respects all three configured bounds. Failure at each pre-commit stage restores the backups, while interruption retains a journal that recovery resolves before admission opens. An unreadable required backup keeps admission held. | Test |
| FR-018-AC-3 | `policy set` rejects invalid types and cross-field combinations without changing policy bytes or the audit ledger; a valid update records the prior backup and policy hash and prints before/after values. | Test |
| FR-018-AC-4 | A reader refuses `min_reader_version` above its supported version with `IB_STORE_VERSION` before decoding payloads; a supported legacy schema 1 store remains readable and is upgraded on write to schema 2 with the current minimum reader version. | Test |

## Dependencies

- [FR-005](FR-005-fair-build-scheduler.md), persistent request and event store.
- [FR-010](FR-010-scheduler-owned-throttling.md), admission controls.
