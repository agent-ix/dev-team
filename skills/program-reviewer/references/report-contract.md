# Program review report contract

Generate the HTML report from the JSON emitted by the commands run during this
review. Keep those command outputs as the source values for the report; do not
recount, hand-edit counts, or reuse a saved tally. Add only the reviewer's
judgments (verdict, status assessment, value-test decisions, and owner
decisions) as authored prose. Record the observation cutoff and the commands
whose output supplied the data.

## Sections

Emit these sections in this order. Each has a one-line description in the
HTML:

1. **Verdict** — the reviewer's short assessment and observation cutoff.
2. **Roadmap** — one row per project under its primary initiative, including
   unplaced projects once under an Unplaced heading.
3. **Per-program status** — a short assessment per initiative or program;
   reference roadmap rows instead of repeating project rows.
4. **Blockers by owner** — the affected owner, each unique blocking ticket,
   and its blocker chain.
5. **Lane and server allocation** — allocations reported by the relevant
   command outputs.
6. **What the leads reported** — each returned lane response with its source;
   preserve timestamps and their meaning according to ix-relay's canonical
   FR-056 contract. Identify nonresponders as of the status-replies read that
   supplied the report.
7. **Linear changes made** — changes actually run after owner approval. Keep
   each change once and reference existing issue rows by link instead of
   repeating their titles as rows.
8. **Decisions needed from the owner** — open decisions with the evidence and
   options needed to decide.

Never invent a number or fill a missing source with an estimate. If a command
or lane response is unavailable, name the missing source and leave its values
undetermined. Check factual claims in ticket and lane status content against
the current command evidence.

## Lane status evidence

Use the installed `agent-msg` CLI output as the source for lane status evidence.
Preserve its returned JSON, lane attribution, timestamps, partial results, and
unknown values without inventing or recalculating them. Follow ix-relay's
canonical FR-056 and installed command help for the reply schema and command
semantics; this report contract does not redefine them. Verify ticket and
pull-request claims against live Linear and GitHub results before relying on
them. If a required command is unavailable, report that source as unavailable
and continue with independent evidence.

## Filing convention and ix-board evidence

The program convention is one primary initiative per scoped project, every
project in an initiative, and every in-scope ticket in a project. Linear has no
primary-initiative flag, so the program scope (`ix-board scope show --program P`) identifies exactly one primary
initiative for each scoped project and records any additional initiative
memberships. That primary determines the project's single roadmap row. Do not
infer a primary from Linear membership order.

Inspect the current `ix-board roadmap` output for placement gaps between the
program scope and Linear, and the current `ix-board orphans` output for open and
completed unprojected tickets in scope teams. Follow installed help and output
for current JSON fields; do not maintain a second copy of either schema. These
outputs are evidence to review, not a promise that every diagnostic is printed
verbatim in the HTML. The renderer currently shows the roadmap roster, an
available multiple-membership note, and duplicate normalized-name findings. It
does not render the other roadmap placement diagnostics or orphan findings as
raw output. Summarize relevant interpreted findings in per-program status or
owner decisions, sourced from the captured JSON, and keep project and ticket
rows canonical. The orphan command is read-only, does not audit tickets that
already have a project, and supplies candidate destinations only; never treat
suggestions as writes. A bulk filing batch should be accompanied by a project
update that explains the denominator change if it affects the reported
progress percent.

## De-duplication

- Treat the installed ix-board roadmap JSON as the canonical project roster.
  Follow the command's current help and output contract for primary placement
  and unplaced projects; do not maintain a second copy of its schema here.
  Keep one row per normalized project name and report any duplicate as a
  data-quality finding, even when ix-board does not report one.
- Use the installed ix-board reconcile output as the source for reconciliation
  findings. Follow its current command help and output contract, merge repeated
  evidence by the trimmed issue identifier, and include every ticket finding in its
  canonical row, including tickets absent from chain output. Do not create
  project rows from reconcile output. If required findings or identifiers are
  missing or malformed, flag the source and leave those values undetermined.
- For blocker-chain, orphan, lead-response, and capacity data, follow the
  installed command's current help, JSON output, and implementation-owned
  contract. Do not republish those command schemas here or assume fields for
  unavailable commands.
- Give each issue identifier one canonical ticket row in the blocker section.
  Merge repeated chain or reconcile evidence into that row, even when the
  ticket appears only in reconcile output, and link to it from other sections.
  Do not create a second row for the same issue in another section.
- Fail rendering on malformed blocker data rather than silently dropping or
  misinterpreting it. Validate it against ix-board's current output contract.

## Rendering rules

- Escape all source values for their HTML context. Use text escaping for text nodes,
  attribute escaping for attributes, and a safe URL allowlist for links. Never
  insert ticket, relay, or command text as executable markup.
- Replace every template token exactly once and fail the render if a `{{...}}`
  token remains unresolved.
- For every table cell, set `data-label` to its column heading; the template uses
  that label to keep tables readable on narrow screens.
- Keep report prose short and avoid wide fixed-width layouts. The template stacks
  table rows below 42rem for phone-width viewing.

## Source limits

Do not claim identifiers or relationships that an authoritative command
output does not provide. For unavailable command outputs, name the command,
leave its values undetermined, and continue with independent sources.
