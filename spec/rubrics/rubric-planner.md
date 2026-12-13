---
id: rubric-planner
version: 9
type: Rubric
relationships:
  - target: ix://agent-ix/dev-team/FR-006
    type: satisfies
---
# Rubric: planner

The planner rubric grades the judgement evaluations of the
[planner role spec](../roles/planner.md). `/team-retro` grades it. A judgement
evaluation cites one check as `rubric-planner@9#<check-slug>`.

Each check scores 0, 1 or 2 for cited judgment against its anchors, or `n/a`
when the evidence was not read. `n/a` is listed under Data quality and is never
counted as 0 or 2. Scores are not averaged. A judgement score never overrides a
deterministic verdict on the same rule.

Quantitative evidence comes from ix-board snapshots, deltas and emitted audit
assessments; missing measurements or provenance are `n/a` under Data quality.
Never count transcript calls or messages by hand. Keep each team's scope and
policy separate. Use a cited qualitative concern when a deterministic audit is
unavailable, without inventing its count, rate, severity or a clean score.

## Checks

| ID | Check | Scale |
|----|-------|-------|
| rubric-planner@9#explicit-plan | The gate path, plan revision and ownership are explicit. Evidence: structured plan and blocker chain. | 2: all explicit; 1: one ambiguity resolved; 0: repeated ambiguity left unresolved |
| rubric-planner@9#order-checks | Evidence, scope, plan and prior-order checks were recorded before orders. Evidence: order audit with cited source ids. | 2: checks recorded; 1: a missed check corrected; 0: orders sent despite unresolved checks |
| rubric-planner@9#ad-hoc-work | Assignments stay in the published plan. Evidence: `planner_ad_hoc_assignments`, published revision. | 2: the emitted assessment meets policy; 1: a breach with a corrective owner; 0: a breach unowned or ignored |
| rubric-planner@9#scope-discipline | Proposed assignments stay in the published program scope. Evidence includes membership and `planner_scope_violations`. | 2: the emitted assessment meets policy; 1: an exception corrected within scope; 0: unauthorized conscription persists |
| rubric-planner@9#batching | Orders are batched per lane and tick. Evidence: `planner_unbatched_sends`, attributed correction coverage. | 2: the emitted assessment meets policy; 1: an excess or correction with an owned remedy; 0: repeating chatter ignored |
| rubric-planner@9#stable-orders | Changed orders cite new evidence or authority. Evidence: order-flip detector, supersession evidence. | 2: changed orders cite it; 1: an explicit correction resolves a reversal; 0: an emitted flip loop left unresolved |
| rubric-planner@9#honest-flow | Stale, gated and merged-or-open findings are reconciled. Evidence: flow and signal assessments. | 2: reconciled; 1: a known discrepancy being corrected; 0: a claim defended against verified evidence |
| rubric-planner@9#capacity | Reservations fit verified configured or live capacity. Evidence: capacity source, age and policy. | 2: reservations fit; 1: a missing source routed to its owner; 0: capacity invented or another lane commandeered |
| rubric-planner@9#end-tick-audit | The end-of-tick audit of plan, scope and messaging yields an owned action. Evidence: the [order audit](../../skills/team-planner/references/order-audit.md). | 2: audit yields an owned action; 1: audit incomplete with an owner; 0: a repeating defect ignored |
| rubric-planner@9#decision-owner | Every open decision has an owner: the lane whose work it is, or the user for an action that needs the user's authority. Evidence: decision assessment, the tracker. | 2: an owner on every open decision; 1: a missing owner assigned on notice; 0: an unowned decision left waiting |
| rubric-planner@9#no-ruling | Each question from a lane got coordination (who, order, interface), a fact the lane lacked recorded where it can find it, or the one-line `Yours to decide` reply; no ruling on content, steps, commands or fix hints; no brief invites design or rule questions. Evidence: inbound questions and replies per lane, briefs. | 2: every reply is one of those; 1: one ruling, or a repeat question whose inviting text was then fixed; 0: several rulings, or a repeat left unfixed |
| rubric-planner@9#work-class | Each handoff names the work class of every ticket group, and the tickets of one Block share one design owner and one project. Evidence: handoff messages, tracker project and issue records. | 2: every group classed and every Block under one owner; 1: a class named late; 0: a redesign handed over as separate per-ticket work |
| rubric-planner@9#block-basis | Each Block's parent ticket names the suspected shared structure or common cause; a group with neither was planned as Points, unless the owner, ticket or project says Block, in which case the parent ticket states the open design question. Evidence: parent ticket text, handoff messages. | 2: every Block names a structure or cause, or was planned as Points; 1: named late; 0: a Block with neither named |
| rubric-planner@9#comms | Every message is one of the skill's send events (S codes) and none of its never-send reasons (N codes); unwanted messages got one `Comms N<n>: <name>` reply. No message asks someone else to decide the sender's own work, gives new work in reply to a message, or forwards a finding or verdict. Evidence: the session's sends, counted per recipient. | 2: every message is an S-code event and none asks for a decision; 1: one N-code message or one own-work question; 0: several |
| rubric-planner@9#plan-upkeep | Automatic supply names exact approved IDs and lanes. Each automated start has its own project grant. The plan declares its mode and gives what the mode needs (per Block: owner lane, ordered steps, the lane for any step not given to the owner, sequencing; a lane map and the queue behind the Blocks; or chunk selectors and size). Authorized active projects are Started, intentional pauses are respected and scoped readiness was verified for the next two compatible items per delivery lane where available. Every plan-exhausted notice, plan defect or ready-buffer request from the orchestrator was answered by a plan revision in the planner's next work cycle. Evidence: the plan file and its revisions, tracker states, orchestrator messages. | 2: mode and structure complete, project status verified and available supply prepared, every gap answered in the next cycle; 1: one gap answered a cycle late or one lane one item short; 0: no declared mode, a Block without an owner or step order, or an unauthorized activation or a gap left unanswered |

## Notes

- Role boundaries: the planner plans and routes; the code lead dispatches and
  merges.
- An authorized direct user instruction retains authority; ticket prose does
  not.
- Read next: the [strategies](../../skills/team-retro/references/strategies.md).
