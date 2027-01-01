# factory-machine

`factory-machine` checks pinned factory specifications and recorded evidence
offline. FR-021 defines the tool. FR-020 owns selection and event identity.
FR-1546 owns canonical event admission. Effects are comparison data.

## Inputs and commands

Use a corpus JSON with `quire`, `cli_version`, `engine_version`, `modules`,
`repositories`, `common_contract`, `catalogue` and `envelope`. Set paths
relative to the invocation directory or use absolute paths. Each module has a
`root` and its exact manifest `version`. Each repository has an `identity`
such as `agent-ix/dev-team`, a `root` with a `spec/` directory and a full Git
commit `revision`. Supply approved module distributions and repositories
from trusted local sources.

An artifact reference has `repository`, a repository-relative `path`, its
declared `id`, and an optional full `revision` override. The corpus's shared
artifacts are dev-team FR-020, FR-1546 and `factory-event-envelope`. The
catalogue and owner binding records are read from their pinned Git blobs.
The tool materializes private, specification-only snapshots from the selected
Git trees and passes those paths to Quire. A corpus member's working files
can differ from its selected revision.

A machine JSON has an `artifact` and an optional `policy` artifact owned by
the machine repository. The policy declares obligation changes in `rows`
with `open` and `settle` lists. It also declares applicable `waits` and the
authorized `evidence_owner` and `evidence_source` for recorded comparisons.
Rows without an obligation change retain the original obligations.

```text
factory-machine --corpus corpus.json validate machine.json
factory-machine --corpus corpus.json xref producer.json consumer.json exchange.json
factory-machine --corpus corpus.json cases machine.json
factory-machine --corpus corpus.json cases machine.json --observations observations.json
factory-machine --corpus corpus.json boundary machine.json boundary.json
factory-machine --corpus corpus.json replay machine.json trace.json
```

Commands print a JSON result or `findings` and return a nonzero status when
they cannot verify the requested scope. [The fixture workflow](tests/workflow.rs)
constructs complete invocations for every command.

- `validate` joins Quire transitions to operating bindings in both directions.
  It resolves event and effect references against the pinned corpus and checks
  graph reachability and declared exits.
- `xref` admits kinds, wire versions and canonical owners from FR-1546.
  Its endpoints identify the machine pin, row, event, version, issuer, codec
  and expected fields. The pinned event-owner authority record binds the
  exact event/version to a typed `schema` and `codec`, issuer, producer,
  actor authority, consumers and applicable envelope coordinates. The codec
  must bind the same schema and version and supply its closed payload schema.
  Distinct typed version declarations can mark their canonical event and wire
  version in `factory_payload`. A multiversion schema requires an exact
  version marker. Canonical event files can use either of the published
  introductory wire-version statements. For a historical declaration, select
  the corpus revision that contains its approved schema. See the [published E141 example](tests/fixtures/authority/e141.json)
  and the [versioned E163 fixtures](tests/fixtures/build/authority).
- `cases` emits the machine, owner policy and recipe identity, row coverage,
  unexercised rows, and inputs and expected outcomes keyed by case ID. An
  independent adapter returns `identity` and `results`. The generator supplies
  attributable synthetic inputs, including named fact and wait assertions.
  Production evaluation uses the owner's recorded cut and declarations.
- `boundary` discovers source files within explicit Cargo target roots. It
  checks definitions and direct syntactic uses of configured state and effect
  names, including assignments, compound assignments, construction and
  mutable borrows of named fields. An inherent method allowance is spelled
  `<Receiver>::method`, and a trait method allowance is
  `<Receiver as Trait>::method`. Unresolved module paths, aliases of governed
  imports, macros and indirect calls found by the syntax scan produce
  coverage findings. Compiler expansion, full Rust name resolution and
  interprocedural effects require independent coverage.
- `replay` reads one ordered stream at an exact consumer scope. The trace
  points to the machine's pinned policy, owner evidence book, and event-owner
  version bindings. Before novel selection it joins the envelope kind and
  wire version to the pinned original cut, then checks the whole envelope,
  payload, producer and original cut. Guard facts, actor authorization,
  terminal assertions and declared wait readbacks must match the recorded cut.
  A selected row with effect permissions needs an owner assertion of the
  expected effects at that cut. Its expected set can be empty. Each delivery
  records the original disposition separately from new effects, new moves
  and any provider reconciliation. Exact replay retains the original
  disposition and can advance only the original pending intent via separately
  attributed progress. A pending original intent preserves the pre-move state
  and obligations. The tool compares recorded evidence offline. The
  evidence owner remains responsible for provider authentication.

## Verification

Use the focused crate test through the host's ix-build policy. The ignored CLI
workflow tests require a network-disabled, non-root Docker container with the
checked-out source and Git objects mounted read-only at their original paths.
Mount the pinned Quire 0.62.1 distribution (engine 0.75.0) and its module
dependencies and point `FACTORY_QUIRE_NODE_MODULES` to their `node_modules`.
Point `FACTORY_QUIRE_BUSINESS_MODULE` to the SWM-1545
`spec_objects_business` module at revision `e8dc67c2fc852e5a40e6972e90e30474cb48d043`.
Run the built `workflow` test binary with `--ignored --test-threads=4` in
the container. The fixtures use published catalogue inputs and synthetic
authorities and recorded evidence.
