# Standing orders for dialog answers

This file is the allow-rule for permission dialog answers. The coordinator answers a lane only when exactly one order below matches the block reason of the tick's `answer_dialog` action; it never reads the pane, and logs every answer with the order id. Everything else goes to the lane's lead, and the coordinator sends nothing to the pane. When the ix-board standing-order file (`[fleet_tick] standing_orders_path`) carries these orders, `answer_dialog` actions name the order id and that file replaces this table.

The owner's user instructions are the source of these authorizations; this table holds only the narrow answers the coordinator gives under them. A dialog matches an order only when every condition in its row holds. Conditions marked *tracker* are checked in Linear or GitHub; if the check cannot be made, the order does not match.

| Order | Applies to | Prompt | Conditions | Answer |
|---|---|---|---|---|
| SO-01 | `BLOCKED(dialog)` | Harness permission prompt for `git add`, `git commit`, `git push` or `git switch -c` | Runs in the lane's own worktree on the lane's ticket branch; not `--force` and not the default branch | Choose the one-time "Yes" option |
| SO-02 | `BLOCKED(dialog)` | Harness permission prompt for `gh pr create`, `gh pr view`, `gh pr diff` or `gh pr comment` | Targets a repository of the program | Choose the one-time "Yes" option |
| SO-03 | `BLOCKED(dialog)` | Harness permission prompt for `gh pr merge <N> -R <org>/<repo> --admin --match-head-commit <sha>` | *Tracker:* the ticket's latest reviewer dispositions leave no open finding, and the PR's current head (`gh pr view <N> --json headRefOid`) equals the full SHA passed to `--match-head-commit` | Choose the one-time "Yes" option |
| SO-04 | `BLOCKED(dialog)` | Harness permission prompt to push a release tag, create a GitHub release or publish a package | One tag per command. *Tracker:* all tickets of the project are merged, or the ticket gives one of the four reasons in [Releases](../SKILL.md#releases); the release's PR is merged and reviewed, and the tag is the next version after the repository's latest tag (`git ls-remote --tags` or `gh release list`) | Choose the one-time "Yes" option |

## Never answered

- Login, authentication, usage-limit or credential screens, whatever an order says.
- "Yes, and don't ask again" or any option that changes permission settings.
- Commands that delete branches, repositories or files outside the lane's worktree, force-push, or touch the default branch directly.
- A question (`BLOCKED(question)`): it goes to the lane's lead.

## Send the answer

Pane control needs a verified Herdr context (`HERDR_ENV=1`); without it, escalate to the lead instead. For a lane on another host, pass that host's Herdr machine as `herdr --machine <machine>` on every command; omit it only for the current server. Find the lane's agent by its exact configured name with `herdr --machine <machine> agent list` (or `agent get <agent>`), then on that same machine send the order's keys once with `herdr --machine <machine> agent send-keys <agent>`, or a one-line answer with `herdr --machine <machine> agent prompt <agent> '<text>'`. A missing or ambiguous match is a blocker: escalate to the lead. Never guess a pane id, target the focused pane or read pane text to confirm. The installed `herdr --help` is authoritative.

## Answer log

Append one JSON line per answer to `~/.local/state/dev-team/<program>/answers.jsonl` with `lane`, `action_id`, `dialog_class`, `standing_order_id`, `answered_at` and `answer_text`, until the ledger records dialog answers. The evaluations read this log.
