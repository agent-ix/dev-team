---
id: SR-068
title: Common operating contract design review
type: SpecReview
analysis: base
scope: "agent-ix/dev-team; spec/functional/FR-020-factory-operating-contract.md (SWM-1544)"
review_set: subset
---

## Summary

The initial draft covers the common vocabulary and needs the design fixes recorded below.

### Review selection

- Scope: large (measured: one new requirement, seven acceptance criteria, two typed frontmatter links, a shared cross-repository contract and an authority allocation change).
- Methods: base, integrity, dependency, failure-domain, scope-boundary, ears-conformance, direct object review.
- Reason: The change establishes shared record, effect and guard behavior across M01–M76. Exact subject and authority handling require cross-route and failure-path checks. New requirement wording warrants the grammar lens.
- Skipped: evidence as a separate lens because the FSL records are reviewed as evidence for the relevant criteria; risk-complexity because no new tool or deployment is being evaluated; external security compliance mapping because the examined scope has no selected `.ix/source-profile.yaml`. Trust and authority boundaries are examined directly.

Examined the FR-020 draft with Git blob identity `bde4d42fe4446d6735b7b6d9d96d80f686d983fb` before corrections, FR-019, US-002, T3 §§4.1–4.6 and named authority corrections, and the draft format and sample transition tables. No active `AssuranceProfile` declaration was found in the repository/initiative scope. Quire strict standalone artifact validation passed with three existing `semantic.unused-import` messages from the installed security module. The release and review rules still require publication and an independent assessment. This draft requires corrections before design acceptance.

| Criterion | Examination |
| --- | --- |
| FR-020-AC-1 | The 34 numbered entries and issuing roles agree with T3 §4.1. Issuer scope, revision and ownership fence coordinates remain distinct. |
| FR-020-AC-2 | The 16 common fields and all six conditionally bound coordinates are present. Original event versus delivery evidence and replay behavior are defined in prose. See direct object review for the typed envelope. |
| FR-020-AC-3 | Five record kinds and the authority-to-commit trace are explicit. The witness and provider issuing roles need a sharper boundary. |
| FR-020-AC-4 | Unknown dominates a candidate with an established true guard. Ambiguity rejects tie-breaking. Terminal/wait and no-match discrimination need the terminal-eligibility fix. |
| FR-020-AC-5 | The protected path orders selection, reservation, verification, execution, readback, commit, release and publication. Final absence and the crash-before-receipt boundary remain open as findings. |
| FR-020-AC-6 | A clock has a named owner, source, unit, trigger and expiry. An expiry supplies no unrelated lifecycle fact. Formal evidence is under separate construction. |
| FR-020-AC-7 | The `depends_on` form gives machine owners one common reference. The M06 example uses a different event from the M06 draft transition table. |

Domain revisions and receipts implement factory identity and authority, as required by the owner. The draft introduces no duplicate source-file inventory, manifest, digest ledger or version pin outside the existing versioned specifications.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | high | A completed path and a current declared wait can disagree when the raw terminal condition is true with an outstanding obligation. Define terminal eligibility as the three-valued combination of the declared terminal condition and settlement evidence, and evaluate live resume absence on a fresh authoritative case revision. | FR-020-AC-4 |
| FND-002 | high | The common reference example uses E164 to advance M06 directly. Draft M06-T11 records E164 as evidence and leaves `Assigned` in place. M06-T07 consumes Board E040 and advances to `Building`. Replace the example to preserve the producer boundary and second event. | FR-020-AC-7 |
