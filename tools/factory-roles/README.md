# Factory role boundaries

This crate supplies the dev-team side of M25 launch, M35 worktree custody,
M67 assessment and FR-019 role guidance. The Rust entry points use typed
events and exact authenticated evidence from the owning controller. The
owner compares the original occurrence and case revision atomically and
records an output or pending intent. A replay returns the stored receipt.
Only an inserted intent can authorize one original provider attempt.

Runtime, Board, Relay, Build and Quoin retain their owner interfaces. M35
uses Board's sole protected worktree record. M67 reads Board scheduling and
assessment authority, with M68 settling its own duty. The crate exposes no
standalone provider dispatcher. A deployment without authenticated owner
ports refuses managed invocation. It does not launch the manual route.

Run `factory-roles --write <dev-team-root> <owner-repositories-root>`
to regenerate the five installed files. Use `make check-lifecycle-skills
FACTORY_OWNER_REPOS=<owner-repositories-root>` to compare them byte for byte.
The Git revisions for the owning row files are explicit in the renderer.
The binding manifest identifies executable role requests and observed
receipts separately. A row still requires a fresh protected owner command.

Run the focused `owner_routes` tests using ix-build. The ignored pinned-row
tests require non-root, network-disabled Docker with the dev-team worktree and
owning Git object stores mounted read-only at the test binary's original paths.
Set `FACTORY_OWNER_REPOS` to the parent of the owner repositories,
`FACTORY_QUIRE_NODE_MODULES` to the pinned Quire 0.62.1 and engine 0.75.0 tool
distribution and `FACTORY_QUIRE_BUSINESS_MODULE` to the business module
at `e8dc67c2fc852e5a40e6972e90e30474cb48d043`. The fixture makes temporary
spec-only Git snapshots, extracts the owning rows using Quire and compares
typed Rust outcomes and independent effect expectations. It also records
factory-machine's fail-closed diagnostic for admitted requirement references
without uniquely declared effects. SWM-1745 owns the shared tooling/specification
resolution. A requirement identifier in an extracted row supplies no provider
authority.

`factory-roles managed-setup` installs a role home with `codex-role-lane setup`,
admits its declaration and records the verified home. It and `managed` read the
installed home, then run `whoami` and `coordinator case-binding-v2` through the
Relay and Board executables pinned in it, and read Herdr. Runtime and Relay evidence has no connection this crate can
open, so a move that needs it is refused; a managed launch stops after the seat
request is recorded. Idle scope is refused because Board publishes no verified
absence read.

The active manual `codex-role-lane` setup, launch and resume routes retain
their native safeguards. Preserve them until each replacement qualifies
with the named providers, including original receipt replay and refusal.
