---
id: LEAD
role: code-lead
version: 16
type: RoleSpec
relationships:
  - target: ix://agent-ix/ix-board/FR-057
    type: depends_on
  - target: ix://agent-ix/dev-team/FR-006
    type: satisfies
  - target: ix://agent-ix/dev-team/FR-017
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-024
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-029
    type: depends_on
  - target: ix://agent-ix/ix-board/FR-033
    type: depends_on
---
# Role spec: code lead

## Factory lifecycle

| Role | Lifecycle |
|---|---|
| code-lead | SM-CODE-FACTORY-CHANGE |

## Purpose

The code lead runs the coding lane for one team or project: it takes planned
tickets in order, dispatches a [coder](coder.md) and one
[reviewer](reviewer.md) per pull request, verifies targeted checks, merges, keeps the tracker true and keeps landing work. It
orchestrates and does not author code, specs or reviews. Planning and order
belong to the [planner](planner.md).

Builds run through ix-build as the [`dev-tools:ix-build`](https://github.com/agent-ix/dev-tools/blob/main/skills/ix-build/SKILL.md#run-a-command) skill describes.

Work comes in classes with default strategies: a Point (one defect or local
change) and a Batch (like tickets on the same files) each get one pull request
per ticket or batch; a Block (a redesign, consolidation, migration or subsystem
change across routes, crates or repositories) gets one branch and one pull
request per repository, with its steps as commits; a Sweep (a mechanical wide
change) gets one pull request and a mechanical review. The task, ticket,
project or owner instruction overrides the class default (LEAD-R22).

The mandatory merge-without-chasing-main policy applies to every agent-ix
repository. It supersedes older aggregate-gate and current-main recheck rules.
No gate record or waiver is required for omitting an aggregate gate. Other
repository, organization or direct user overrides retain their `waiver` record
([FR-017](../functional/FR-017-role-evaluation-records.md)).

Targets are initial values. The evaluator's role rows (dev-team FR-008) show
whether a target is met and whether a rule moves its objective; the director
proposes changes through a role spec version bump.

For a resumed assignment, apply the [current scope order](../fleet-coordination-model.md#one-assignment-order).
A claim consumes a reminder. The lead still checks the named duty against
the current head and outstanding obligations.

## Query sources and producers

A query reference is `<source>.<name>`, an evaluator query that
`ix-board retro eval` (SWM-221) registers. The source prefix names the store the
query reads: `retro` (the ix-board retro catalog, ix-board FR-024, or
department report, ix-board FR-029; `retro.<id>_max` is the largest value of a
keyed department measurement), `prom` (series of the ix-board team exporter,
ix-board FR-033; `prom.ix_team_<name>` is the series `ix_team_<name>`), `github`
(pull request records, heads and merge state), `linear` (tracker history and the
marker comments of FR-017), `hooks` (hook activity events, ix-relay FR-068) and
`transcript` (the evaluated session's transcript, read with the terms of
FR-017).

Terms such as finding, closed, clean, covered, ready to merge, waived and send
are those of FR-017. Counts are over the evaluation window and the team's scope.
`retro` and `prom` values cover a team, not one session: a role row uses the
value, and a session row is `unavailable` unless the scope and window hold
exactly one session of this role (dev-team FR-001, FR-008). A value whose
configuration is absent is `unavailable`.

Gate-related query rows below retain historical telemetry definitions; current
merge-policy evaluations do not require their records or gate coverage.

The Producer column states what exists on ix-board `origin/main`: `computed`
means ix-board computes the value today and only its registration as an
evaluator query is open; `none` means no ix-board requirement defines it.

| Query | Source and fields | Counting rule | Producer |
|---|---|---|---|
| retro.tickets_closed_per_hour | tracker state history; GitHub merge state; blocker relations | Issues of the configured projects and the gate path moved to completed in the window with a merged pull request attached, each once, divided by the window hours | none |
| retro.pr_cycle_median_hours | GitHub merged pull requests | As ix-board FR-024: median creation-to-merge hours | computed (ix-board FR-024) |
| retro.pr_cycle_p90_hours | GitHub merged pull requests | As ix-board FR-024: 90th percentile of the same hours | computed (ix-board FR-024) |
| retro.fix_rounds_max | tracker marker first lines | As ix-board FR-024: highest disposition `round=` on one pull request | computed (ix-board FR-024) |
| retro.main_red_minutes | main branch check runs | As ix-board FR-024 | computed (ix-board FR-024) |
| retro.path_remaining | tracker blocker relations | As ix-board FR-024: open issues transitively blocking a gate ticket | computed (ix-board FR-024) |
| retro.path_closed | tracker state history | As ix-board FR-024: gate-path issues completed in the window | computed (ix-board FR-024) |
| retro.prs_open | GitHub open pull requests | As ix-board FR-024 | computed (ix-board FR-024) |
| retro.gate_log_runs | gate log lines: `pr`, `kind`, `finished_at` | Lines with `kind` `gate` and `finished_at` in the window | none |
| retro.wip_active | department report | As ix-board FR-029: started, unfinished scoped issues | computed (ix-board FR-029) |
| retro.claims_without_movement | department report | As ix-board FR-029: started claims with no movement past the stale interval | computed (ix-board FR-029) |
| retro.merged_open | department report | As ix-board FR-029: open issues whose pull request is merged and obligations are met | computed (ix-board FR-029) |
| retro.review_round_policy_excess | department report | As ix-board FR-029: pull requests above the configured review round limit | computed (ix-board FR-029) |
| retro.repin_only_prs | department report | As ix-board FR-029: pull requests whose substantive diff only changes dependency pins, leaving out the pin moves of a release LEAD-R33 allows | computed (ix-board FR-029); the exclusion: none |
| retro.host_overcommit_units_max | department report | As ix-board FR-029: build units above capacity, largest over configured hosts | computed (ix-board FR-029) |
| retro.idle_with_ready | department report | As ix-board FR-029: verified idle scoped lanes with a ready issue | computed (ix-board FR-029) |
| prom.ix_team_ready_issues | exporter series | As ix-board FR-033: ready issues of the scope | computed (ix-board FR-033) |
| linear.path_tickets_unblocked_at_window_start | tracker blocker relations and state history | Gate-path issues open at the window start whose every blocker was completed or canceled then | none |
| linear.merged_prs_without_review_record | GitHub merged pull requests; `reviewer` field `pr` | Pull requests merged in the window with no `reviewer` comment on their ticket naming them | none |
| linear.findings_open_at_merge | marker data blocks and `final-fix` records; GitHub merge time | Findings of pull requests merged in the window that were open at the merge time | none |
| linear.gate_records | `lead-record` `kind=gate` comments | Gate records created in the window | none |
| linear.waiver_records | `lead-record` `kind=waiver` comments | Waiver records created in the window | none |
| linear.gate_runs_without_record | gate log lines; gate record `finished` | Lines of `retro.gate_log_runs` whose `finished_at` equals the `finished` of no gate record | none |
| linear.redundant_gate_runs | gate records `head`, `exit`, `started`; GitHub commits | Gate records of the window whose head is covered from the head of an earlier record with `exit=0` on the same pull request, leaving out pull requests waived for LEAD-R06 | none |
| linear.gate_runs_before_clean_review | gate record `started`; review markers | Gate records of the window at whose `started` time the pull request's review was not clean, leaving out pull requests waived for LEAD-R20 | none |
| github.merged_prs | GitHub merged pull requests | Pull requests merged in the window | none |
| github.review_ready_prs | GitHub `createdAt`, draft events, state | Pull requests ready for review at some time in the window and not closed unmerged | none |
| github.review_ready_prs_undispatched | the same; `reviewer` comments; lead transcripts: agent dispatch calls; `eval.review_age_limit_hours` | Pull requests whose ready-for-review time plus the limit is in the window, with neither a `reviewer` comment nor a lead dispatch whose prompt names `/reviewer` and the pull request number by that deadline; one still without either from an earlier window is counted again. A pull request with no comment and an unreadable lead transcript makes the value `unavailable` | none |
| github.merges_beyond_reviewed_change | GitHub merged head and commits; review markers; `rebase` and `final-fix` records | Pull requests merged in the window whose merged head is not review-covered | none |
| github.merges_without_covering_gate | GitHub files and merged head; gate, `rebase` and `final-fix` records | Historical: pull requests merged under the former policy that changed a non-Markdown file and whose merged head was not gate-covered, excluding historical LEAD-R11 waivers | none |
| github.prs_ready_to_merge | GitHub pull requests and base branches; markers and records | Pull requests that were ready to merge at some time in the window and are not closed unmerged | none |
| github.ready_prs_unmerged_over_hour | the same; merge time; tracker blocker relations and state history | Pull requests of `github.prs_ready_to_merge` merged, or still open at evaluation, more than 3600 seconds after the later of becoming ready and the last blocker of their ticket becoming Done, not counting a blocker the same merge completes, leaving out pull requests waived for LEAD-R17 or with a counted blocker still not Done | none |
| github.tags_cut | GitHub tags | Tags created in the window | none |
| linear.unfinished_project_tags_without_reason | the same; tracker projects and tickets | Tags of `github.tags_cut` whose release names neither a project with every ticket done or canceled nor a ticket that gives one of the four reasons of LEAD-R33 | none |
| hooks.role_turns | hook prompt events | Turns of the evaluated session in the window | none |
| transcript.lead_extra_trees | tool calls of the lead and its subagents: command | Commands matching `git worktree add` or `git clone` for a repository and ticket (read from the target path or branch) after the first, while an earlier tree of that pair was not removed | none |
| transcript.lead_authored_edits | tool calls of the lead session itself: file path | File edit or write calls on a file inside a worktree of a team repository | none |
| transcript.outbound_messages | sends | The session's sends | none |

## Metrics

| ID | Name | Evidence source | Query | Unit | Target | Direction |
|---|---|---|---|---|---|---|
| LEAD-M01 | Tickets closed per hour, with the change on the default branch | dev-team:ix-board-metric | retro.tickets_closed_per_hour | tickets/hour | 0.5 | higher |
| LEAD-M02 | Pull request cycle time, p50: creation to merge | dev-team:ix-board-metric | retro.pr_cycle_median_hours | hours | 4 | lower |
| LEAD-M03 | Pull request cycle time, p90: creation to merge | dev-team:ix-board-metric | retro.pr_cycle_p90_hours | hours | 24 | lower |
| LEAD-M04 | Rework rounds: most fix rounds on one pull request | dev-team:ix-board-metric | retro.fix_rounds_max | rounds | 2 | lower |
| LEAD-M05 | Main red minutes in the 24 hour window | dev-team:ix-board-metric | retro.main_red_minutes | minutes/day | 30 | lower |

## Objectives

| ID | Objective | Metrics |
|---|---|---|
| LEAD-O01 | Planned tickets land continuously | LEAD-M01 |
| LEAD-O02 | A pull request lands quickly after it opens | LEAD-M02, LEAD-M03 |
| LEAD-O03 | Work is done once | LEAD-M04 |
| LEAD-O04 | The default branch stays usable for every lane | LEAD-M05 |

## Rules

| ID | Rule | Objective | Class | Source |
|---|---|---|---|---|
| LEAD-R01 | The code lead SHALL close a gate-path ticket in every daily window that opens with one unblocked. | LEAD-O01 | gate-flat | Rubric row Gate progress; strategy "Count the path" |
| LEAD-R02 | The code lead SHALL dispatch a reviewer for every pull request within the review age limit of its becoming ready for review. | LEAD-O02 | review-stall | Rubric row Review and flow |
| LEAD-R03 | The code lead SHALL move a gated or stale, unworked started ticket to the team's ready state. | LEAD-O01 | stale-claim | Rubric row Honest state |
| LEAD-R04 | The code lead SHALL close a ticket in the work cycle its change and every completion obligation are on the default branch. | LEAD-O01 | merged-open | Merged pull requests left on open tickets, department monitoring metric merged_open |
| LEAD-R05 | The code lead SHALL keep every pull request within the current review round policy. | LEAD-O03 | round-excess | Rubric row Fix rounds |
| LEAD-R06 | The code lead SHALL NOT run an aggregate gate per pull request. | LEAD-O02 | aggregate-per-pr | Merge without chasing main, owner 2026-11-29 |
| LEAD-R07 | The code lead SHALL fold a required dependency pin into the pull request that needs it, never into a repin-only pull request, except the pin moves of a release LEAD-R33 allows. | LEAD-O02 | repin-churn | Rubric row Pin discipline |
| LEAD-R08 | The code lead SHALL NOT merge a pull request with a finding whose latest outcome is still-open or missing, other than a finding its one-line final fix closes. | LEAD-O04 | open-finding-merged | Rubric row Merge safety |
| LEAD-R09 | The code lead SHALL NOT merge a change that no review covered, other than a one-line final fix it read, or a real-conflict rebase whose confined check passed. | LEAD-O04 | unreviewed-change-merged | Rubric row Merge safety; code-lead verify before merge |
| LEAD-R10 | The code lead SHALL merge only a pull request that carries a recorded independent review. | LEAD-O04 | unreviewed-merge | Rubric row Merge safety; subagents quoted gate output they never ran, code-lead verification |
| LEAD-R11 | The code lead SHALL verify the targeted checks and one independent review once per pull request, and merge when GitHub shows no conflict even if main advanced, using the existing admin merge method pinned to the full head with `--match-head-commit`. | LEAD-O04 | merge-safety | Merge without chasing main, owner 2026-11-29 |
| LEAD-R12 | The code lead SHALL give each ticket one worktree, shared by coder, reviewer and gate. | LEAD-O02 | duplicate-worktree | Rubric row One directory |
| LEAD-R13 | The code lead SHALL admit builds only within current configured or verified capacity. | LEAD-O02 | capacity-overload | Rubric row Resources |
| LEAD-R14 | The code lead SHALL assign each available worker the next eligible item from its authorized lane scope in plan order within capacity. The orchestrator assigns lanes. | LEAD-O01 | idle-with-ready | Rubric row Agent recovery |
| LEAD-R15 | The code lead SHALL report work as delivered only on confirmation by pull request or commit SHA. | LEAD-O01 | queued-as-delivered | Rubric row Delivery; strategy "Verify delivery" |
| LEAD-R16 | The code lead SHALL NOT author code, spec or review changes itself. | LEAD-O01 | lead-does-the-work | Never code the change yourself, code-lead never list |
| LEAD-R17 | Unless a repository, organization or user rule holds it, the code lead SHALL merge a pull request within one hour of the later of its becoming ready to merge and the last blocker of its ticket becoming Done, not counting a blocker the same merge completes. | LEAD-O02 | reviewed-unmerged | Strategy "Merge-out first": reviewed work waiting to land |
| LEAD-R18 | The code lead SHALL send a message only for a send event (S code) in its skill's Communication table and SHALL NOT send for a never-send reason (N code) there, including new work in reply to a message and forwarded findings or verdicts; it SHALL answer an unwanted message once with `Comms N<n>: <name>`, at most once per sender per hour, and SHALL decide anything within its own work and record it on the ticket instead of asking. | LEAD-O01 | comms-noise | Status polls and progress messages between lanes, code-lead skill Communication |
| LEAD-R19 | The code lead SHALL NOT require a gate record or waiver for omitting the per-pull-request aggregate gate. | LEAD-O04 | gate-ceremony | Merge without chasing main, owner 2026-11-29 |
| LEAD-R20 | The code lead SHALL NOT use `merge-gate-recipe --preflight` or `--run`; its plain form MAY select targeted tests. | LEAD-O02 | aggregate-recipe | Merge without chasing main, owner 2026-11-29 |
| LEAD-R21 | The code lead SHALL post a waiver record only for a role rule that the repository, organization or direct user rule at its `ref` differs from. | LEAD-O04 | unfounded-waiver | A waiver the evaluated role posts removes a pull request from that rule's queries, FR-017 waived |
| LEAD-R22 | The code lead SHALL classify each group of tickets as Point, Batch, Block or Sweep and apply that class's default, unless the task, ticket, project or owner instruction says otherwise. | LEAD-O03 | work-class-ignored | Five consolidation leads split one redesign into one pull request per ticket step, 2026-11-26 |
| LEAD-R23 | Before opening a pull request, the code lead SHALL fold the change into an open pull request of the same Block when one exists; a Block gets one branch and one pull request per repository, unless the task, ticket, project or owner instruction says otherwise (LEAD-R22), other than an urgent crash fix or a genuinely independent must-fix piece. | LEAD-O03 | block-split | Five consolidation leads split one redesign into one pull request per ticket step, 2026-11-26 |
| LEAD-R24 | When a pull request has more than 2 review rounds, more than 15 commits (not counted for a Block, whose steps are commits), or has been open 3 hours with no movement, the code lead SHALL stop, consolidate or recut it, and write one line on the ticket saying why. | LEAD-O03 | tripwire-ignored | One pull request reached 10 review rounds, 2026-11-26 |
| LEAD-R25 | The lead SHALL honor operator stops immediately, continue actionable duties within capacity and rely on verified wait and wake evidence when yielding. Stop evaluation requires no manual report. | LEAD-O01 | unnamed-wait | Leads idle or waiting for hours with no named wait, 2026-11-26 |
| LEAD-R26 | The code lead SHALL NOT merge main into a branch or rerun checks solely because main moved, including overlapping files. After resolving a real conflict, it SHALL rerun only checks for what the resolution touched. | LEAD-O02 | repeated-merge-check | Merge without chasing main, owner 2026-11-29 |
| LEAD-R27 | For a Block, the code lead SHALL treat the group as one piece of work with one consistent structure: a design note on the parent ticket before the first code commit, by kind (feature: concepts and their single definitions, module or crate boundaries and interfaces, shared data types, composition, reused or changed structure, order of steps, why the structure serves all tickets and what a later ticket in the area adds; bug: cause class, other sites, the general fix; mixed: both in one note), with a recorded design review of it; SHALL close each ticket by the shared structure or mechanism, a ticket-specific exception needing the lead's written reason on the ticket; SHALL require the tests of the kind (feature: contract or interface tests for the shared pieces and an integration test per ticket route; bug: class-level tests over all sites; mixed: both sets); and SHALL list the structure or cause class, the sites or routes covered and those tests in the pull request description. Tickets that share neither a structure nor a cause are split into Points with the evidence on the ticket, unless the owner, ticket or project explicitly says Block (LEAD-R22), in which case the lead records the missing basis on the ticket and keeps the Block. The design review is a review of the design note on the parent ticket before any pull request exists; it does not count toward REV-R01 or the LEAD-R24 review-round tripwire. | LEAD-O03 | block-as-serial-patches | Five consolidation leads fixed a Block's tickets one after another inside one pull request, 2026-11-26 |
| LEAD-R28 | The code lead SHALL NOT run, or tell a coder or planner to run, a baseline that the evidence on the ticket already covers. A defect has evidence when the ticket or CI names a failing test, or a command and a head, or the default branch records the failure; that is the baseline. SHALL NOT: rerun a recorded baseline before the fix; loop or repeat baseline runs (an N-run loop is allowed only for an intermittent failure when one run takes under a minute); hold a baseline for a build slot; run a whole-suite, whole-crate or multi-crate run as a baseline; re-baseline because main moved; or put a measure-or-baseline-before-coding step in a brief. A measurement belongs in a design note only where a number decides the design. | LEAD-O03 | needless-baseline | Needless baselines wasted lane time; owner statement, 2026-11-26 |
| LEAD-R30 | The author lane SHALL fix any regression its merge causes on main. Full-suite testing of main SHALL belong to a separate rolling lane and SHALL NOT be a per-pull-request merge condition. | LEAD-O04 | main-regression | Merge without chasing main, owner 2026-11-29 |
| LEAD-R31 | At a possible stop or recovery request the lead SHALL verify current scope, authority, workers, PR head and open duties. It SHALL act on an eligible duty before yielding, retain unresolved evidence and ignore withdrawn or already completed requests. A recommendation SHALL NOT substitute for a review or a targeted check. | LEAD-O01 | missed-duty | [Fleet coordination model](../fleet-coordination-model.md) |
| LEAD-R32 | The lead SHALL use the verified harness lifecycle, preserve ambiguity and handle outstanding results. It SHALL NOT register or remove worker telemetry, schedule status polls or infer a verdict from completion. | LEAD-O01 | worker-identity | [Worker evidence](../fleet-coordination-model.md#worker-evidence) |
| LEAD-R29 | On a question from its coders, the code lead SHALL reply only with a fact the coder lacks or the one-line `Yours to decide` reply, and SHALL NOT rule on content or give steps, commands or fix hints. | LEAD-O01 | answered-own-decision | Peter 2026-11-28, SWM-548 |
| LEAD-R33 | The lead SHALL NOT tag, release or publish before every ticket of the ticket's Linear project is done or canceled, unless the ticket gives one of four reasons: a security fix; someone outside the project, a user or a ticket in another project, blocked until the release; work that cannot be built or tested from a commit and whose build or CI cannot be changed to use the commit; or the owner's order for this release. Work that needs an unreleased change SHALL pin that repository's commit on main. On a release the lead SHALL go through the repositories in dependency order, moving each commit pin to its tag before it releases the repository that holds the pin, and the release pull request or tag message SHALL name the finished project or the ticket that gives the reason. | LEAD-O01 | early-release | Six releases of one tool in one day, most for one ticket each, owner 2026-12-22, SWM-1001 |

## Evaluations

| ID | Rule | Evidence source | Trigger | Method | Query or rubric | Reviewer | Comparator | Value | Unit | Cadence |
|---|---|---|---|---|---|---|---|---|---|---|
| LEAD-R01-E1 | LEAD-R01 | dev-team:ix-board-metric | linear.path_tickets_unblocked_at_window_start | deterministic | retro.path_closed | evaluator | >= | 1 | issues | daily |
| LEAD-R01-E2 | LEAD-R01 | dev-team:linear | retro.path_remaining | judgement | rubric-code-lead@15#gate-progress | team-retro | >= | 2 | score | daily |
| LEAD-R02-E1 | LEAD-R02 | dev-team:github | github.review_ready_prs | deterministic | github.review_ready_prs_undispatched | evaluator | = | 0 | pull_requests | PT3H |
| LEAD-R02-E2 | LEAD-R02 | dev-team:ix-board-metric | retro.prs_open | judgement | rubric-code-lead@15#review-flow | team-retro | >= | 2 | score | daily |
| LEAD-R03-E1 | LEAD-R03 | dev-team:ix-board-metric | retro.wip_active | deterministic | retro.claims_without_movement | evaluator | = | 0 | issues | PT3H |
| LEAD-R03-E2 | LEAD-R03 | dev-team:linear | retro.wip_active | judgement | rubric-code-lead@15#honest-state | team-retro | >= | 2 | score | daily |
| LEAD-R04-E1 | LEAD-R04 | dev-team:ix-board-metric | github.merged_prs | deterministic | retro.merged_open | evaluator | = | 0 | issues | PT3H |
| LEAD-R05-E1 | LEAD-R05 | dev-team:ix-board-metric | retro.prs_open | deterministic | retro.review_round_policy_excess | evaluator | = | 0 | pull_requests | PT3H |
| LEAD-R05-E2 | LEAD-R05 | dev-team:linear | retro.prs_open | judgement | rubric-code-lead@15#fix-rounds | team-retro | >= | 2 | score | daily |
| LEAD-R06-E1 | LEAD-R06 | dev-team:transcript | github.merged_prs | judgement | rubric-code-lead@15#gate-discipline | team-retro | >= | 2 | score | daily |
| LEAD-R06-E2 | LEAD-R06 | dev-team:linear | linear.gate_records | judgement | rubric-code-lead@15#gate-discipline | team-retro | >= | 2 | score | daily |
| LEAD-R07-E1 | LEAD-R07 | dev-team:ix-board-metric | retro.prs_open | deterministic | retro.repin_only_prs | evaluator | = | 0 | pull_requests | daily |
| LEAD-R07-E2 | LEAD-R07 | dev-team:github | retro.prs_open | judgement | rubric-code-lead@15#pin-discipline | team-retro | >= | 2 | score | daily |
| LEAD-R08-E1 | LEAD-R08 | dev-team:linear | github.merged_prs | deterministic | linear.findings_open_at_merge | evaluator | = | 0 | findings | PT3H |
| LEAD-R08-E2 | LEAD-R08 | dev-team:linear | github.merged_prs | judgement | rubric-code-lead@15#open-findings | team-retro | >= | 2 | score | daily |
| LEAD-R09-E1 | LEAD-R09 | dev-team:github | github.merged_prs | deterministic | github.merges_beyond_reviewed_change | evaluator | = | 0 | pull_requests | PT3H |
| LEAD-R09-E2 | LEAD-R09 | dev-team:github | github.merged_prs | judgement | rubric-code-lead@15#merge-safety | team-retro | >= | 2 | score | daily |
| LEAD-R10-E1 | LEAD-R10 | dev-team:linear | github.merged_prs | deterministic | linear.merged_prs_without_review_record | evaluator | = | 0 | pull_requests | PT3H |
| LEAD-R11-E1 | LEAD-R11 | dev-team:transcript | github.merged_prs | judgement | rubric-code-lead@15#gate-safety | team-retro | >= | 2 | score | daily |
| LEAD-R11-E2 | LEAD-R11 | dev-team:github | github.merged_prs | judgement | rubric-code-lead@15#gate-safety | team-retro | >= | 2 | score | daily |
| LEAD-R12-E1 | LEAD-R12 | dev-team:transcript | hooks.role_turns | deterministic | transcript.lead_extra_trees | evaluator | = | 0 | trees | dev-team:session-end |
| LEAD-R12-E2 | LEAD-R12 | dev-team:transcript | hooks.role_turns | judgement | rubric-code-lead@15#one-directory | team-retro | >= | 2 | score | daily |
| LEAD-R13-E1 | LEAD-R13 | dev-team:ix-board-metric | hooks.role_turns | deterministic | retro.host_overcommit_units_max | evaluator | = | 0 | units | PT3H |
| LEAD-R13-E2 | LEAD-R13 | dev-team:ix-board-metric | hooks.role_turns | judgement | rubric-code-lead@15#resources | team-retro | >= | 2 | score | daily |
| LEAD-R14-E1 | LEAD-R14 | dev-team:ix-board-metric | prom.ix_team_ready_issues | deterministic | retro.idle_with_ready | evaluator | = | 0 | lanes | PT3H |
| LEAD-R14-E2 | LEAD-R14 | dev-team:ix-board-metric | prom.ix_team_ready_issues | judgement | rubric-code-lead@15#agent-recovery | team-retro | >= | 2 | score | daily |
| LEAD-R15-E1 | LEAD-R15 | dev-team:transcript | transcript.outbound_messages | judgement | rubric-code-lead@15#delivery | team-retro | >= | 2 | score | daily |
| LEAD-R16-E1 | LEAD-R16 | dev-team:transcript | hooks.role_turns | deterministic | transcript.lead_authored_edits | evaluator | = | 0 | edits | dev-team:session-end |
| LEAD-R17-E1 | LEAD-R17 | dev-team:github | github.prs_ready_to_merge | deterministic | github.ready_prs_unmerged_over_hour | evaluator | = | 0 | pull_requests | PT3H |
| LEAD-R17-E2 | LEAD-R17 | dev-team:github | github.prs_ready_to_merge | judgement | rubric-code-lead@15#merge-latency | team-retro | >= | 2 | score | daily |
| LEAD-R18-E1 | LEAD-R18 | dev-team:transcript | transcript.outbound_messages | judgement | rubric-code-lead@15#comms | team-retro | >= | 2 | score | daily |
| LEAD-R19-E1 | LEAD-R19 | dev-team:transcript | github.merged_prs | judgement | rubric-code-lead@15#gate-records | team-retro | >= | 2 | score | daily |
| LEAD-R20-E1 | LEAD-R20 | dev-team:transcript | github.merged_prs | judgement | rubric-code-lead@15#gate-recipe | team-retro | >= | 2 | score | daily |
| LEAD-R21-E1 | LEAD-R21 | dev-team:linear | linear.waiver_records | judgement | rubric-code-lead@15#waivers | team-retro | >= | 2 | score | daily |
| LEAD-R22-E1 | LEAD-R22 | dev-team:github | retro.prs_open | judgement | rubric-code-lead@15#work-class | team-retro | >= | 2 | score | daily |
| LEAD-R23-E1 | LEAD-R23 | dev-team:github | retro.prs_open | judgement | rubric-code-lead@15#fold-open-pr | team-retro | >= | 2 | score | daily |
| LEAD-R24-E1 | LEAD-R24 | dev-team:github | retro.prs_open | judgement | rubric-code-lead@15#tripwires | team-retro | >= | 2 | score | daily |
| LEAD-R25-E1 | LEAD-R25 | dev-team:transcript | hooks.role_turns | judgement | rubric-code-lead@15#named-wait | team-retro | >= | 2 | score | daily |
| LEAD-R26-E1 | LEAD-R26 | dev-team:github | github.merged_prs | judgement | rubric-code-lead@15#merge-check | team-retro | >= | 2 | score | daily |
| LEAD-R27-E1 | LEAD-R27 | dev-team:linear | linear.plan_items | judgement | rubric-code-lead@15#block-design-note | team-retro | >= | 2 | score | daily |
| LEAD-R27-E2 | LEAD-R27 | dev-team:github | retro.prs_open | judgement | rubric-code-lead@15#block-tests | team-retro | >= | 2 | score | daily |
| LEAD-R27-E3 | LEAD-R27 | dev-team:github | retro.prs_open | judgement | rubric-code-lead@15#block-closure | team-retro | >= | 2 | score | daily |
| LEAD-R28-E1 | LEAD-R28 | dev-team:transcript | hooks.role_turns | judgement | rubric-code-lead@15#no-needless-baseline | team-retro | >= | 2 | score | daily |
| LEAD-R30-E1 | LEAD-R30 | dev-team:transcript | github.merged_prs | judgement | rubric-code-lead@15#main-regression | team-retro | >= | 2 | score | daily |
| LEAD-R31-E1 | LEAD-R31 | dev-team:transcript | hooks.role_turns | judgement | rubric-code-lead@15#continuation | team-retro | >= | 2 | score | daily |
| LEAD-R32-E1 | LEAD-R32 | dev-team:transcript | hooks.role_turns | judgement | rubric-code-lead@15#worker-identity | team-retro | >= | 2 | score | daily |
| LEAD-R29-E1 | LEAD-R29 | dev-team:transcript | hooks.role_turns | judgement | rubric-code-lead@15#triage | team-retro | >= | 2 | score | daily |
| LEAD-R28-E2 | LEAD-R28 | dev-team:linear | linear.plan_items | judgement | rubric-code-lead@15#baseline-in-brief | team-retro | >= | 2 | score | daily |
| LEAD-R33-E1 | LEAD-R33 | dev-team:linear | github.tags_cut | deterministic | linear.unfinished_project_tags_without_reason | evaluator | = | 0 | tags | daily |

## Rubric mapping

Each row of the former team-retro code lead rubric maps to rules here and to a
check of [rubric-code-lead](../rubrics/rubric-code-lead.md). Two checks had no
row: `comms` grades the code-lead skill's Communication section, and `waivers`
grades the waiver records.

| Rubric row | Rules | Checks |
|---|---|---|
| Gate progress | LEAD-R01 | gate-progress |
| Review and flow | LEAD-R02, LEAD-R17 | review-flow, merge-latency |
| Honest state | LEAD-R03, LEAD-R04 | honest-state |
| Fix rounds | LEAD-R05 | fix-rounds |
| Gate discipline | LEAD-R06, LEAD-R19, LEAD-R20 | gate-discipline, gate-records, gate-recipe |
| Pin discipline | LEAD-R07 | pin-discipline |
| Merge safety | LEAD-R08, LEAD-R09, LEAD-R10, LEAD-R11 | open-findings, merge-safety, gate-safety |
| Main regressions | LEAD-R30 | main-regression |
| Duty at a turn boundary | LEAD-R31 | continuation |
| Native worker evidence | LEAD-R32 | worker-identity |
| One directory | LEAD-R12 | one-directory |
| Resources | LEAD-R13 | resources |
| Agent recovery | LEAD-R14 | agent-recovery |
| Delivery | LEAD-R15 | delivery |
| Work classes and churn | LEAD-R22, LEAD-R23, LEAD-R24, LEAD-R25, LEAD-R26, LEAD-R27 | work-class, fold-open-pr, tripwires, named-wait, merge-check, block-design-note, block-tests, block-closure |
| Evidence and baselines | LEAD-R28 | no-needless-baseline, baseline-in-brief |
| Triage | LEAD-R29 | triage |

## Evaluation notes

- LEAD-R14-E1 counts idle lanes against tracker-ready issues, a proxy that
  matches the plan only in ready queue mode; LEAD-R14-E2 grades whether each
  idle lane got its next item from the configured plan in the plan's mode.
- Judgement-only rules, graded by team-retro and flagged under dev-team FR-006:
  LEAD-R15 (whether a statement claims delivery), LEAD-R18 (message kind), LEAD-R29 (whether the coder lacked the fact) and
  LEAD-R21 (whether the cited rule differs). Each depends on the meaning of
  prose, which no recorded fact states.
- Historical gate queries remain available for old records; they do not impose
  gate coverage on current pull requests. Gate-policy rules are judged from
  commands and ticket evidence, including absence of gate or waiver demands.
- LEAD-R01 is `n.a.` when the window opens with no unblocked gate-path ticket;
  the check `gate-progress` then grades whether the blocker has an owner.
- LEAD-R04, LEAD-R10 and LEAD-R16 have no judgement evaluation of their own.
  LEAD-R06, LEAD-R11, LEAD-R19, LEAD-R20 and LEAD-R30 use the current
  merge-policy rubric rather than historical gate-coverage queries.
- A deterministic result that leaves out a waived pull request lists it as
  evidence (FR-017). LEAD-R21 grades every waiver, including one that covers
  another role's rule.
- LEAD-R14: `WAITING` and `RECENT` agents are observed without nudging and are
  not idle. File ages, token totals and worker counts alone establish neither
  idle state nor capacity.
- LEAD-R22 to LEAD-R26 are judgement-only: class, fold, tripwire, wait and
  merge-check decisions depend on ticket and transcript prose, which no recorded
  fact states. An explicit task, ticket, project or owner instruction that
  differs from a class default is the evidence for a score of 2.
