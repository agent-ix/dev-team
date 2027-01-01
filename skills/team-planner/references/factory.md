# Managed factory guidance for planner

Use this guide once the owning service verifies the exact role, native profile, session generation, assignment and case. Unavailable or refused managed authority ends the invocation. The separately selected manual route uses the instructions in the parent skill.

Board E158 reads the protected case and E159 selects one move on its immutable revision. A qualified command records the original E160 attempt and reads back its provider effect before Board E161 records the move. The table identifies the owning operation or receipt. A row supplies no command until the owning adapter returns its current authorized binding.

| Role binding | Owner row | State change | Original receipt | Managed use |
|---|---|---|---|---|
| Clarify intake | [M01 / m01_t03](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/work-intake/machine.md) | Proposed → Clarifying | E011 | Use only the current authorized owner command |
| Accept intake | [M01 / m01_t10](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/work-intake/machine.md) | Proposed → Accepted | E012 | Use only the current authorized owner command |
| Fold intake | [M01 / m01_t09](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/work-intake/machine.md) | Proposed → Folded | E013 | Use only the current authorized owner command |
| Dispose of intake | [M01 / m01_t08](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/work-intake/machine.md) | Proposed → Declined | E014 | Use only the current authorized owner command |
| Declare specification | [M02 / declare](https://github.com/agent-ix/quoin/blob/602dced53e1b452265ed032e8b205ff858a01176/spec/machines/design-approval.md) | Draft → Draft | E015 | Use only the current authorized owner command |
| Submit specification for design review | [M02 / submit_specified](https://github.com/agent-ix/quoin/blob/602dced53e1b452265ed032e8b205ff858a01176/spec/machines/design-approval.md) | Specified → UnderReview | E017 | Use only the current authorized owner command |
| Activate program | [M03 / m03_t05](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/program-and-scope/machine.md) | Validating → Active | E023 | Use only the current authorized owner command |
| Read retired program | [M03 / m03_t17_01](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/program-and-scope/machine.md) | Active → Retired | E025 | Observe only |
| Add plan item | [M04 / m04_t02](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/plan-and-dependency-order/machine.md) | Draft → Draft | E026 | Use only the current authorized owner command |
| Set plan order | [M04 / m04_t03](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/plan-and-dependency-order/machine.md) | Draft → Ordered | E027 | Use only the current authorized owner command |
| Set plan constraints | [M04 / m04_t04_03](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/plan-and-dependency-order/machine.md) | Ordered → Ordered | E028 | Use only the current authorized owner command |
| Change plan hold | [M04 / m04_t09](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/plan-and-dependency-order/machine.md) | Committed → Held | E030 | Use only the current authorized owner command |
| Read committed successor plan | [M04 / m04_t13_01](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/plan-and-dependency-order/machine.md) | Committed → Superseded | E031 | Observe only |
| Approve grant | [M05 / m05_t03](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/start-and-replenishment-grant/machine.md) | Proposed → Approved | E033 | Use only the current authorized owner command |
| Read ended grant | [M05 / m05_t13_01](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/start-and-replenishment-grant/machine.md) | Proposed → Revoked | E037 | Observe only |

A wait requires the original registered E122 for the exact obligation, provider and generation and verified wake coverage. On E126, re-read both the original provider request and the current case. Verified recipient E105 and exact Board adoption E075 cover only the corresponding handoff. Managed Stop sends the exact E209 and holds until its allowing Runtime E210 covers outstanding custody. HALT and ROLE_STATE can summarize the recorded result.
