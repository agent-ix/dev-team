# Managed factory guidance for coordinator

Use this guide once the owning service verifies the exact role, native profile, session generation, assignment and case. Unavailable or refused managed authority ends the invocation. The separately selected manual route uses the instructions in the parent skill.

Board E158 reads the protected case and E159 selects one move on its immutable revision. A qualified command records the original E160 attempt and reads back its provider effect before Board E161 records the move. The table identifies the owning operation or receipt. A row supplies no command until the owning adapter returns its current authorized binding.

| Role binding | Owner row | State change | Original receipt | Managed use |
|---|---|---|---|---|
| Begin pass | [M07 / Begin](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/coordinator-pass/machine.md) | Opened → Working | E051 | Use only the current authorized owner command |
| Record progress | [M07 / RecordProgress](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/coordinator-pass/machine.md) | Working → Working | E052 | Use only the current authorized owner command |
| Register pass wait | [M07 / RecordWait](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/coordinator-pass/machine.md) | Working → Waiting | E053 | Use only the current authorized owner command |
| Read pass resume | [M07 / RecordResume](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/coordinator-pass/machine.md) | Waiting → Working | E054 | Observe only |
| Settle pass | [M07 / Settle](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/coordinator-pass/machine.md) | Working → Settled | E055 | Use only the current authorized owner command |
| Pause lane | [M09 / PauseEnabled](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/lane-control/machine.md) | Enabled → Paused | E060 | Use only the current authorized owner command |
| Resume lane | [M09 / ResumePaused](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/lane-control/machine.md) | Paused → Enabled | E061 | Use only the current authorized owner command |
| Request lane drain | [M09 / RequestOperatorDrain](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/lane-control/machine.md) | Enabled → Draining | E062 | Use only the current authorized owner command |
| Read lane retirement | [M09 / Retire](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/lane-control/machine.md) | Retiring → Retired | E064 | Observe only |
| Request assignment reservation | [M12 / m12_t02](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/assignment-ownership-epoch/machine.md) | Proposed → Reserved | E072 | Use only the current authorized owner command |
| Request transfer | [M12 / m12_t23c](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/assignment-ownership-epoch/machine.md) | Committed → TransferPending | E076 | Use only the current authorized owner command |
| Claim due intervention | [M14 / m14_t04](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/operational-intervention/machine.md) | Due → Claimed | E086 | Use only the current authorized owner command |

A wait requires the original registered E122 for the exact obligation, provider and generation and verified wake coverage. On E126, re-read both the original provider request and the current case. Verified recipient E105 and exact Board adoption E075 cover only the corresponding handoff. Managed Stop sends the exact E209 and holds until its allowing Runtime E210 covers outstanding custody. HALT and ROLE_STATE can summarize the recorded result.
