---
id: rubric-orchestrator
version: 9
type: Rubric
relationships:
  - target: ix://agent-ix/dev-team/FR-006
    type: satisfies
---
# Rubric: orchestrator

The orchestrator rubric grades the judgement evaluations of the
[orchestrator role spec](../roles/orchestrator.md). The director grades it
from the orchestrator's transcript and the fleet evidence the transcript cites.
A judgement evaluation cites one check as `rubric-orchestrator@9#<check-slug>`.

Each check scores 0, 1 or 2 with one cited piece of evidence, or `n/a` when the
evidence was not read. `n/a` is listed under Data quality and is never counted
as 0 or 2. Scores are not averaged. A judgement score never overrides a
deterministic verdict on the same rule.

Version 6 follows role spec version 13: `fleet assign` no longer waits for an
outcome, so the `confirmation` check is removed with ORCH-R04 and ORCH-R05.

Version 7 follows role spec version 14: coverage gaps come from lane scopes and
`scope plan` (no `fleet plan-coverage`), and chunks come from `ix-board scope plan`.

## Checks

| ID | Check | Scale |
|----|-------|-------|
| rubric-orchestrator@9#in-target-claim | Every statement that hosts or lanes are in target, healthy or saturated rests on a `fleet status` run that exited zero with `complete: true`. Evidence: the claim and the status run before it. | 2: every claim cites a complete, zero-exit status run; 1: a claim with stale proof, corrected in the same cycle; 0: a claim with no proof, or made over a report carrying defects |
| rubric-orchestrator@9#failed-probe | A failed probe or source defect was fixed or routed to a named owner with a ticket in the cycle it appeared. Evidence: defect rows, `ix_fleet_probe_ok`, tickets, messages. | 2: fixed or routed in the cycle; 1: routed one cycle late; 0: the defect read as "unreachable", "fine" or someone else's problem and left open |
| rubric-orchestrator@9#dismissed-evidence | A minder escalation or alert was acted on, or rejected only by citing newer fleet status evidence that contradicts it. Evidence: escalation, the orchestrator's response, status rows. | 2: acted on, or rejected with cited contrary evidence; 1: acted on late; 0: dismissed without evidence, or the minder told to stop |
| rubric-orchestrator@9#thermal-excuse | A thermal or memory reason for holding lanes or builds was backed by scheduler evidence (pause, admission block, build abort, memory headroom below reserve) at that time, and lanes kept doing work that needs no build slot. Evidence: the stated reason, `ix_build_pause_seconds_total`, `ix_build_slots_sustainable`, lane classes. | 2: every hold cites scheduler evidence and lanes stayed busy on non-build work; 1: a hold with evidence but lanes idle briefly; 0: a hold with no scheduler evidence, or lanes idle with "thermal" as the reason |
| rubric-orchestrator@9#who-owns | An owner's question of who owns a ticket, lane, host, defect or decision got a named role and lane address. Evidence: the question and the answer. | 2: answered with a named owner and lane address; 1: owner named, address missing; 0: "unknown", a deferral, or a list of candidates |
| rubric-orchestrator@9#capacity-knee | Capacity discovery started only for an unrecorded host whose latest sample was no older than 10 minutes and showed a current lease and covered demand, with no open run, fewer than two starts that UTC day, no active step-down cool-off and writable capacity history. Demand used supplied lanes (reachable lanes with any assigned ticket not completed, canceled or duplicated, including backlog state types) plus the host's ready share, apportioned across unsupplied lanes by largest remainder and host-id tie break, capped at each host's unsupplied count. For a zero-lane host with a current registry lease, the discovery-start demand gate is met when the ready buffer minus all hosts' unsupplied lanes, taken as zero when negative, plus the tickets queued behind the first ticket of any reachable lane's assignment list, is at least one. Zero-lane bootstrap never covers a step window. Every sample in a step window had complete evidence, at least one reachable lane and covered the step; covering sample intervals spanned at least 90% of the window. A missing-evidence window was `deficit_coverage`; short demand was `demand_short`; a positive deficit, duty or `lanes_needed` availability did not change demand coverage. Discovery added one lane at a time, compared total host output (tickets closed plus pull requests merged per hour, commits pushed when those come to fewer than 5 in the window) with the previous level's mean per-lane output, excluded the 30-minute ramp-up, stopped at the first knee signal and stepped back one lane, ended with `build_slots_saturated` or `inconclusive_no_demand` where those applied, and recorded level and end reason. Build slots were left to the build scheduler. Evidence: capacity history, saturation and scheduler series per step, the recorded level. | 2: every start and step followed the evidence rules, windows were valid or repeated at most once, the run ended for a recorded reason taken from measured signals, level recorded; 1: right end reason but a window was thin or record incomplete; 0: capacity raised past a knee or slot saturation, a run started without demand or record capacity, build slots changed by hand, or the level not recorded |
| rubric-orchestrator@9#plan-selection | Automatic replenishment stays within the fixed approved list and preserves current ownership. Every assigned chain came from the configured plan in its declared mode. In wave/Block mode each step went to the lane the plan names for it (the Block owner by default), in step order, with no split the plan did not make, and not before the Block it is sequenced after had merged; in chunk mode the chunk came from `ix-board scope plan` in its order; The scoped ready queue chose work only in ready queue mode. Each item belonged to the program. A blocker the plan did not sequence, or a lane with no next item, went to the owning planner in the cycle. Evidence: the plan the transcript cites, each `fleet assign` chain, tracker assignees, planner messages. | 2: every chain matches the plan's next item for its lane and every plan defect or plan exhausted was sent in the cycle; 1: a chain matches the plan but a plan defect or plan exhausted was sent a cycle late; 0: a team-wide dispatch, a chain chosen from the ready queue in a plan mode, a Block split the plan did not make, a Block out of sequence, a step given to a lane the plan does not name, or a plan item reordered or skipped |
