# Standing orders for dialog answers

This file is the allow-rule for permission dialog answers (SWM-226). The minder answers a lane only when exactly one order below matches the block reason of the tick's `answer_dialog` action (MIND-R11); it never reads the pane, and logs every answer with the order id (MIND-R12). Everything else goes to the lane's lead, and the minder sends nothing to the pane (MIND-R13, MIND-R14). When the `fleet tick` standing-order file lands (SWM-256), its orders replace this table and `answer_dialog` actions carry the order id.

The owner's user `CLAUDE.md` is the source of these authorizations; this table holds only the narrow answers the minder gives under them. A dialog matches an order only when every condition in its row holds. Conditions marked *tracker* are checked in Linear or GitHub; if the check cannot be made, the order does not match.

| Order | Applies to | Prompt | Conditions | Answer |
|---|---|---|---|---|
| SO-01 | `BLOCKED(dialog)` | Harness permission prompt for `git add`, `git commit`, `git push` or `git switch -c` | Runs in the lane's own worktree on the lane's ticket branch; not `--force` and not the default branch | Choose the one-time "Yes" option |
| SO-02 | `BLOCKED(dialog)` | Harness permission prompt for `gh pr create`, `gh pr view`, `gh pr diff` or `gh pr comment` | Targets an `agent-ix/*` repository | Choose the one-time "Yes" option |
| SO-03 | `BLOCKED(dialog)` | Harness permission prompt for `gh pr merge <N> -R agent-ix/<repo> --admin --match-head-commit <sha>` | *Tracker:* the ticket's latest reviewer dispositions leave no open finding, and the PR's current head (`gh pr view <N> --json headRefOid`) equals the full SHA passed to `--match-head-commit` | Choose the one-time "Yes" option |
| SO-04 | `BLOCKED(dialog)` | Harness permission prompt to push a release tag, create a GitHub release or publish a package | One tag per command. *Tracker:* the release's PR is merged and reviewed, and the tag is the next version after the repository's latest tag (`git ls-remote --tags` or `gh release list`) | Choose the one-time "Yes" option |

## Never answered

- Login, authentication, usage-limit or credential screens, whatever an order says (MIND-R13, MIND-R14).
- "Yes, and don't ask again" or any option that changes permission settings.
- Commands that delete branches, repositories or files outside the lane's worktree, force-push, or touch the default branch directly.
- A question (`BLOCKED(question)`): it goes to the lane's lead (MIND-R13).
