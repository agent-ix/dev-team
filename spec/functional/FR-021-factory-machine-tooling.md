---
id: FR-021
title: Check pinned factory machine contracts and conformance
type: FR
relationships:
  - target: ix://agent-ix/dev-team/FR-020
    type: depends_on
  - target: ix://agent-ix/dev-team/FR-1546
    type: depends_on
  - target: ix://agent-ix/spec-objects-business/FR-023
    type: depends_on
---
# FR-021: Check pinned factory machine contracts and conformance

## Description

The factory machine tools SHALL use an offline shared model for validation,
event cross-reference, generated conformance cases, Rust boundary checks and
recorded trace comparison. The owning repositories retain the machine and event
declarations. Quire supplies their semantic extraction. The input identifies
the source, tool and module versions, common contract and catalogue independently.
A missing or unresolved governing input produces a diagnostic or an unknown
outcome. A diagnostic identifies the governing artifact and the relevant source
row or location when available.

## Behavior

The machine loader SHALL join every canonical transition to exactly one operating
binding and vice versa, using the declared operation. It SHALL retain stable
row IDs and source locations and check the closed vocabulary of states, actors,
guards, effects, clocks and event inventories. Each referenced effect SHALL
resolve to a unique declaration in the pinned owning corpus. Quire SHALL
resolve references from private specification snapshots materialized from the
selected Git blobs. The tool SHALL check graph reachability and declared
nonterminal continuation. Guard feasibility requires separate evidence.

The cross-reference checker SHALL admit kinds, versions and canonical owner
declarations from the pinned FR-1546 catalogue before considering endpoint
agreement. It SHALL verify the pinned owner's typed payload and shared envelope,
explicit issuer and codec evidence, producer and consumer bindings, and the
participating machine revisions. Each admitted version SHALL resolve to its own
owner-approved typed schema and codec binding at a declared revision. For a
multiversion kind, the typed schema artifact SHALL declare the exact canonical
kind and wire version. An external producer or consumer requires an explicit
declaration.

The generator and replay comparator SHALL use one pure FR-020 selector with
explicit guard truth, terminal eligibility, resume status and obligation
evidence. The machine owner SHALL declare the evidence authority, applicable
guards, resume and terminal rules, and any policy for obligations and effects.
Offline qualification SHALL bind the recorded assertion to the permitted owner,
fact or rule, concrete actor, event, case revision, native session generation,
and immutable evidence cut. A qualified wait SHALL match the owner-declared
wait, resume event and original registration. Missing, stale, unrelated or
contradictory evidence yields unknown. Provider authentication is supplied by
the owner through pinned recorded evidence.

Generated cases SHALL reference the pinned model and originating rows. The
conformance identity SHALL include the exact machine and common contract pins,
owner policy artifact and revision, and the case recipe. An independent
reducer SHALL return observations with that same identity.

The Rust check SHALL discover protected state definitions, writes and effect
calls within independently declared source roots and compare the discovered sites
against the allowances. It SHALL report unsupported or unresolved coverage.

The trace comparator SHALL retain each original occurrence by consumer scope and
issuer-qualified event identity. It SHALL refuse changed immutable content
before version decoding when that identity is already known. When a novel
occurrence arrives, the comparator SHALL validate envelope fields, applicable
context, the version-specific typed payload, and its producer and evidence bindings.
The pinned original cut SHALL identify the canonical event kind and wire version.
The comparator SHALL verify both identities in the novel envelope against that cut.
It SHALL refuse or leave an incomplete occurrence unknown before selection.

For a move with permitted effects, the comparator SHALL compare the observed
effects to an explicit owner-qualified expected effect set for the original cut.
A required effect must be permitted by the selected row. Exact redelivery
returns the original disposition. If an unresolved original intent exists, the
comparator SHALL track its attributable reconciliation progress separately.
Reconciliation SHALL retain the original intent, effect and provider and never
issue another move or effect. While the original intent is unresolved, the
comparator SHALL preserve the pre-move state and outstanding obligations.
The comparator SHALL locate the first difference
in disposition, state, effects, outstanding obligations or reconciliation.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-021-AC-1 | Validate actual Quire machine extraction. Report malformed vocabulary, missing or duplicate bindings in either direction, broken references, unreachable states and stranded nonterminal states with attributable locations. | Test |
| FR-021-AC-2 | Check an exchange across pinned repositories against the independent FR-1546 catalogue and typed owner event. Refuse bad references, payload, version, issuer, codec, model pins and agreement on an unallocated kind. | Test |
| FR-021-AC-3 | Generate deterministic row-linked cases and completeness checks. An independent fixture reducer passes them; an omitted or incorrect transition fails them. | Test |
| FR-021-AC-4 | Select all FR-020-AC-4 outcomes, including unknown alongside true, ambiguity, move, verified terminal, waiting, blocked and no applicable transition. Verify applicable authority and terminal and resume evidence. | Test |
| FR-021-AC-5 | Discover unauthorized lifecycle writes, competing state types and undeclared effects outside allowed sites in scoped Rust fixtures. Report source locations, governing contract and uncovered syntax. | Test |
| FR-021-AC-6 | Replay a matching recorded trace and report the first divergent comparison or identity conflict. Exact replay and changes to payload or version under the same identity cause zero new effects or transitions. | Test |

## Dependencies

[FR-020](./FR-020-factory-operating-contract.md) defines selection and original
event identity. [FR-1546](./FR-1546-factory-event-catalogue.md) defines catalogue
admission and canonical owner bindings. [FR-023](ix://agent-ix/spec-objects-business/FR-023)
defines the Quire operating bindings.
