---
id: VersionFallbackProducer
title: Fixture launcher
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/dev-team/E010
  - type: consumes
    target: ix://agent-ix/dev-team/E008
  - type: raises
    target: ix://agent-ix/dev-team/E318
operating_contract:
  owner: ix://factory-fixture/launcher/launcher_request
  subject: ix://factory-fixture/launcher/launcher_request
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: aba3ce767b18eb268c1bbbb18876d9297d0da7a9
  initial_state: Ready
  terminal_states: [Requested, Reviewed]
  actors:
    - id: launcher
      authority: ix://factory-fixture/launcher/launcher_request
  transitions:
    - id: M36-T01
      operation: request
      event: ix://agent-ix/dev-team/E010
      actor: launcher
      guard_mode: clause
      permitted_effects: [ix://factory-fixture/launcher/launcher_request]
      emitted_events: [ix://agent-ix/dev-team/E318]
    - id: M36-T02
      operation: review
      event: ix://agent-ix/dev-team/E010
      actor: launcher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: SeatGranted
      evidence:
        - fact: ix://agent-ix/dev-team/E010
          authority: ix://factory-fixture/launcher/launcher_request
      on_unknown: refuse
    - clause: NeedsReview
      evidence:
        - fact: ix://agent-ix/dev-team/E010
          authority: ix://factory-fixture/launcher/launcher_request
      on_unknown: refuse
  clocks: []
---
# [M25] Fixture launcher

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| seat_granted | Boolean | 1..1 | |
| needs_review | Boolean | 1..1 | |

## Invariants

### SeatGranted

```filament
self.seat_granted = true
```

### NeedsReview

```filament
self.needs_review = true
```

## Operations

### request

Request a seat with the fixture grant.

Pre: SeatGranted

### review

Send the request for fixture review.

Pre: NeedsReview

## States

| State | Description |
|---|---|
| Ready | Evaluates the fixture request. |
| Requested | Publishes the seat request. |
| Reviewed | Settles after review. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Ready | Requested | request | SeatGranted | |
| Ready | Reviewed | review | NeedsReview | |
