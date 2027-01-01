---
id: FixtureUnbound
title: Fixture seat receiver
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/dev-team/E141
operating_contract:
  owner: ix://factory-fixture/consumer/receiver_request
  subject: ix://factory-fixture/consumer/receiver_request
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: aba3ce767b18eb268c1bbbb18876d9297d0da7a9
  initial_state: Pending
  terminal_states: [Received]
  actors:
    - id: receiver
      authority: ix://factory-fixture/consumer/receiver_request
  transitions:
    - id: M26-T01
      operation: receive
      event: ix://agent-ix/dev-team/E141
      actor: receiver
      guard_mode: unconditional
      permitted_effects: []
      emitted_events: []
  guards: []
  clocks: []
---
# [M26] Fixture seat receiver

## Operations

### hold

Wait for another event.
; /^| Pending | Received | receive | | |$/a| Pending | Pending | hold | | |
### receive

Accept the correlated fixture event.

## States

| State | Description |
|---|---|
| Pending | Awaits the event. |
| Received | Accepted the event. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Pending | Received | receive | | |
