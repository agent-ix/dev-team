# Managed factory guidance for code-lead

Use this guide once the owning service verifies the exact role, native profile, session generation, assignment and case. Unavailable or refused managed authority ends the invocation. The separately selected manual route uses the instructions in the parent skill.

Board E158 reads the protected case and E159 selects one move on its immutable revision. A qualified command records the original E160 attempt and reads back its provider effect before Board E161 records the move. The table identifies the owning operation or receipt. A row supplies no command until the owning adapter returns its current authorized binding.

| Role binding | Owner row | State change | Original receipt | Managed use |
|---|---|---|---|---|
| Read native uptake and adoption | [M12 / m12_t15n](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/assignment-ownership-epoch/machine.md) | Committed → Adopted | E075 | Observe only |
| Dispatch assigned coder | [M28 / op_m28_t03_01](https://github.com/agent-ix/ix-runtime/blob/11f267cda138309d9bdf89db2c7fd4745262e3f3/spec/machines/child/machine.md) | Reserved → Dispatching | E155 | Use only the current authorized owner command |
| Read verified change start | [M06 / m06_t07](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/change/machine.md) | Assigned → Building | E040 | Observe only |
| Freeze candidate for review | [M06 / m06_t13](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/change/machine.md) | Building → InReview | E041 | Use only the current authorized owner command |
| Register build wait | [M24 / op_m24_t01_build_input](https://github.com/agent-ix/ix-runtime/blob/11f267cda138309d9bdf89db2c7fd4745262e3f3/spec/machines/wait-registration/machine.md) | Intake → Requested | E122 | Use only the current authorized owner command |
| Request review | [M45 / m45_t001](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/review/machine.md) | Requested → Assigned | E190 | Use only the current authorized owner command |
| Read recorded review | [M45 / m45_t006](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/review/machine.md) | Recording → Resolved | E191 | Observe only |
| Request verification of correction | [M46 / m46_t027](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/finding/machine.md) | FixProposed → AwaitingVerification | E194 | Use only the current authorized owner command |
| Refreeze candidate | [M06 / m06_t23](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/change/machine.md) | Fixing → InReview | E043 | Use only the current authorized owner command |
| Request exact merge check | [M47 / m47_t001](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/merge/machine.md) | Candidate → Checking | E198 | Use only the current authorized owner command |
| Request authorized pinned merge | [M47 / m47_t018](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/merge/machine.md) | Reserved → Requested | E201 | Use only the current authorized owner command |
| Request authorized tracker closure | [M48 / m48_t14](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/closure/machine.md) | CloseAuthorized → CloseRequested | E205 | Use only the current authorized owner command |
| Request scoped cleanup | [M49 / m49_t10_cleanup](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/assignment-release/machine.md) | SettlingResources → SettlingResources | E207 | Use only the current authorized owner command |
| Read assignment release | [M49 / m49_t16_ticket](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/assignment-release/machine.md) | ReleaseAuthorized → Released | E208 | Observe only |
| Block with owner and resume trigger | [M06 / m06_t33_02](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/change/machine.md) | Building → Blocked | E044 | Use only the current authorized owner command |
| Escalate to decision owner | [M06 / m06_t38_02](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/change/machine.md) | Building → Escalated | E046 | Use only the current authorized owner command |
| Read applied owner decision | [M06 / m06_t40_02](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/change/machine.md) | Escalated → Building | E047 | Observe only |
| Read return to coordinator | [M06 / m06_t46_01](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/change/machine.md) | Building → Ready | E049 | Observe only |
| Cancel with case authority | [M06 / m06_t49_02](https://github.com/agent-ix/ix-board/blob/67bd3259f71f5751852d95c5ba3c81a0fbfb67ad/spec/machines/change/machine.md) | Building → Cancelled | E048 | Use only the current authorized owner command |

A wait requires the original registered E122 for the exact obligation, provider and generation and verified wake coverage. On E126, re-read both the original provider request and the current case. Verified recipient E105 and exact Board adoption E075 cover only the corresponding handoff. Managed Stop sends the exact E209 and holds until its allowing Runtime E210 covers outstanding custody. HALT and ROLE_STATE can summarize the recorded result.
