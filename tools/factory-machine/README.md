# factory-machine

`factory-machine` checks pinned factory specifications and recorded evidence
offline. FR-021 defines the tool. FR-020 owns selection and event identity.
FR-1546 owns canonical event admission. The tool never invokes a planned effect.

## Inputs and commands

Use a corpus JSON with `quire`, `cli_version`, `engine_version`, `modules`,
`repositories`, `common_contract`, `catalogue` and `envelope`. Set paths
relative to the invocation directory or use absolute paths. Each module has a
`root` and its exact manifest `version`. Each repository has an `identity`
such as `agent-ix/dev-team`, a `root` with a `spec/` directory and a full Git
commit `revision`. Supply the approved module distribution and repositories
from trusted local sources.

An artifact reference has `repository`, a repository-relative `path`, its
declared `id`, and an optional full `revision` override. An override permits
the shared contract and catalogue to use independent pins in the same corpus
member. The selected file must match the pinned Git blob. The corpus's common,
catalogue and envelope artifacts are dev-team FR-020, FR-1546 and
`factory-event-envelope` respectively.

A machine input JSON has an `artifact` reference and an optional `obligations`
artifact. The machine must opt into the SWM-1545 operating contract. An
obligations file contains `rows`, a map from stable transition ID to `open`
and `settle` lists. Supply it when the owning declaration models obligation
changes. Rows without a change retain their original outstanding obligations.

```text
factory-machine --corpus corpus.json validate machine.json
factory-machine --corpus corpus.json xref producer.json consumer.json exchange.json
factory-machine --corpus corpus.json cases machine.json
factory-machine --corpus corpus.json cases machine.json --observations observations.json
factory-machine --corpus corpus.json boundary machine.json boundary.json
factory-machine --corpus corpus.json replay machine.json trace.json
```

Commands print a JSON result or `findings` and return a nonzero status when
they cannot verify the requested scope. The fixture workflow in
[workflow.rs](tests/workflow.rs) gives complete examples that build input JSON
for each command from the checked-out revision.

- `validate` joins canonical Quire transition rows to their operating bindings
  in both directions and checks graph reachability and declared exits.
- `xref` admits the requested exchange against the pinned FR-1546 catalogue
  before comparing endpoint payloads or reading supplemental authority. Its
  endpoints identify the exact machine pin, row, canonical event, version,
  issuer, codec and expected Quire field shapes. The pinned event-owner
  authority file declares the exact event/version, catalogue scope, concrete
  issuer, producer machine and actor authority, consumers and owner codec.
  See [the E141 binding](tests/fixtures/authority/e141.json). A passed exchange
  covers those endpoints and the typed owner fields. Owner-specific nested
  wire codecs and deployment authority require their own evidence.
- `cases` writes a JSON manifest with the exact model, row coverage,
  unexercised rows, and inputs and expected outcomes keyed by case ID. An
  independent adapter returns `model` and `results` keyed by those IDs. Missing
  cases, extra cases, wrong outcomes and unexercised rows fail comparison.
- `boundary` reads explicit Cargo target paths and source roots independently
  from authorized items. It identifies state type definitions, writes through
  named state fields, and direct calls to named effect ports. It covers
  assignments, compound assignments, construction and mutable borrows of named
  fields. It scans conditional branches conservatively. The checker reports
  macros, unresolved modules and relevant aliases or indirect calls as
  uncovered. It is a syntax check with an owner-declared vocabulary. Compiler
  expansion, full Rust name resolution and interprocedural effects need
  independent coverage.
- `replay` reads one ordered stream at a declared consumer scope. Each record
  carries the original immutable JSON envelope, attributed issuer, evidence
  cut, guard and resume evidence, recorded outcome, and separately observed
  new move and effects. The comparator preserves the original JSON encoding,
  including the schema version and payload. Delivery attempt metadata stays
  outside that envelope. Exact replay returns its original disposition with
  zero new moves or effects. The trace input represents recorded evidence.
  It supplies no provider authentication or permission to execute effects.

## Verification

Use the focused crate test through the host's ix-build policy. The ignored CLI
workflow tests require a network-disabled, non-root Docker container with the
checked-out source and Git objects mounted read-only at their original paths.
Mount the pinned Quire 0.62.1 distribution (engine 0.75.0) and its module
dependencies and point `FACTORY_QUIRE_NODE_MODULES` to their `node_modules`.
Point `FACTORY_QUIRE_BUSINESS_MODULE` to the SWM-1545
`spec_objects_business` module at revision `e8dc67c2fc852e5a40e6972e90e30474cb48d043`.
Run the built `workflow` test binary with `--ignored --test-threads=4` in the
container. These fixtures exercise tooling behavior with synthetic authorities.
