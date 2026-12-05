# Issues

Product contracts the runtime brief does not fully encode.

- [PR linking and auto-complete](#pr-linking-and-auto-complete)
- [Linking to a Monica issue](#linking-to-a-monica-issue)
- [Reading a linked PR's real state](#reading-a-linked-prs-real-state)
- [Listing and ordering issues](#listing-and-ordering-issues)
- [Custom properties: typed workflow state](#custom-properties-typed-workflow-state)
- [Issue labels: lightweight classification](#issue-labels-lightweight-classification)
- [Gongfeng merge requests](#gongfeng-merge-requests)
- [Status changes have server side effects](#status-changes-have-server-side-effects)
- [Claim ownership without duplicating a run](#claim-ownership-without-duplicating-a-run)
- [Who else is running right now](#who-else-is-running-right-now)
- [Sub-issues: todo starts work now, backlog parks it](#sub-issues-todo-starts-work-now-backlog-parks-it)
- [Charts and files in a comment](#charts-and-files-in-a-comment)
- [Incorrect to correct](#incorrect-to-correct)

To attach a local file to an existing issue description, use `monica issue update <id> --attachment <local-path>`. The CLI appends the file's Markdown reference to the description; when replacing an image, also use `--description-file` to remove its old reference. Do not put local filesystem paths in the description.

## Linking to a Monica issue

When a reply or comment needs a clickable Monica issue reference, use a
verified issue mention such as `[JKAU-94](mention://issue/<verified-issue-uuid>)`
or the issue's complete canonical URL, for example
`[JKAU-94](https://monica.woa.com/<workspace-slug>/issues/<verified-issue-uuid>)`.
Get the UUID from `monica issue get <identifier> --output json` and use the
current issue/workspace context to verify it. Never link an issue identifier to
the bare app origin (`https://monica.woa.com`), and never invent a host, slug,
UUID, or path. If the full destination cannot be verified, leave the identifier
as plain text rather than creating a misleading link.

## PR linking and auto-complete

A PR is linked to an issue when its **title** or **branch name** contains a
routable issue key (`PREFIX-NUMBER`, e.g. `MUL-123`), or when its title or body
puts the key **right after a closing keyword** (`Closes` / `Fixes` /
`Resolves`, optional `:` then whitespace). A key that appears in the body as a
bare mention links nothing. People can also link a PR by URL or remove one on
the issue page; a removed PR is not linked again by later webhooks.

```text
MUL-123: add the thing the issue asks for     # key in title  → links
agent/dana/mul-123-add-the-thing              # key in branch → links
Closes MUL-123   (body)                       # links AND closes
Related to MUL-123   (body only)              # no link
```

**Only a closing keyword completes the issue.** When every PR linked to an issue
is merged and at least one of them puts a closing keyword right before the key
(`Closes MUL-123`; `Fix login MUL-123` does not count, and a branch name never
does), the issue moves to `done` on its own — unless the workspace turned PR
auto-complete off (Settings → Issue statuses) or someone turned it off for that
issue. A title or branch key alone links the PR but never completes the issue.
A linked PR still open or draft keeps the issue waiting, and so does a PR closed
without merging until someone removes it from the issue.

The check runs only when a PR event touches the issue: a linked PR merges, a PR
is linked, or a link is removed. Reopening an issue or changing the setting never
completes it by itself. For example, editing the title or adding a closing
keyword re-runs the scan.

While a PR is open, its automatic links and its closing keyword follow the live
title, branch, and body: removing the key drops the link, and downgrading
`Closes MUL-123` to a plain mention keeps the title link but drops the close.
After merge or close, existing links and the close decision stay. Adding a key to
an already-merged PR still links it, but that late link does not complete the
issue.

### Default for code-changing issue work

When an issue run changes code in a checked-out GitHub repo, the default handoff
is to open or update a PR before posting the final Monica issue comment, unless
the user explicitly asked for a local-only change or no PR. This is a default, not
an unconditional command: if no code changed, say no PR is needed; if PR creation
is blocked by auth, failing tests, or missing remote state, report that blocker
instead of pretending the run is complete.

To make the PR show on the issue, put a routable issue key in the PR **title**
(preferred) or the **branch**. A key that appears only as a bare mention in the
body links nothing. Do not use a closing keyword (`Closes` / `Fixes` /
`Resolves`) unless merging the PR should move the issue to `done`.

```text
MUL-123: fix login redirect        # key in title → links, does not complete
Closes MUL-123                     # only when merge should mark the issue done
Part of MUL-123                    # body mention only → no link at all
```

In the final issue comment, include the PR URL when a PR exists. If the task did
not produce a PR because no code changed or the user asked not to create one, say
that explicitly.

## Reading a linked PR's real state

When a step depends on PR state, query Monica's link table — do not infer it
from branch names, GitHub search, memory, or stale values left on the issue by
an earlier run.

```bash
monica issue pull-requests <issue-id> --output json
```

Returns `{"pull_requests": [...], "auto_complete": {...}}`.
`auto_complete.state` says what the merge rule will do for this issue:
`no_close_intent` (no linked PR closes the issue with a keyword, so merging
completes nothing), `waiting` (some linked PRs are still open or draft),
`not_merged` (one was closed without merging), `all_merged`,
`workspace_disabled`, `issue_disabled`, `terminal`, `triage`, or `none`;
`auto_complete.pull_request_ids` names the PRs the state is about. Each element of `pull_requests` exposes:

- `number`, `html_url`, `title`
- `link_source` — why the PR is on the issue: `title`, `branch`, `manual`, or
  `auto` (any other automatic link, such as a closing keyword in the body).
- `state` — the PR lifecycle as a **single enum**, one of `merged`, `closed`,
  `draft`, `open`. There is no separate `draft` or `merged` boolean in the
  response; the server folds them into `state` (merged wins, then closed, then
  draft, else open).
- `merged_at` — non-null once merged; a second confirmation of `state: merged`.
- `provider` — `github`, `forgejo`, `gitea`, or `gitlab`.
- `mergeable_state` — mirrors GitHub (`clean` / `dirty` surfaced; other values
  round-trip as unknown; retained for compatibility).
- GitHub API snapshot fields: `snapshot_available`, `mergeable`,
  `merge_state_status`, `checks_rollup`, `checks_total`, `checks_passed`,
  `checks_failed`, `checks_running`, `failed_check_names`,
  `snapshot_fetched_at`, and `snapshot_stale`. `snapshot_available == true`
  means the feature is enabled and the snapshot matches the PR's current head.
  Only then does `checks_rollup == null` mean "no checks"; false means the
  snapshot feature is disabled, has not fetched yet, or only has an old head.
- `checks_conclusion` — coarse CI compatibility status: `passed`, `failed`,
  `pending`, or `null`. GitHub derives it from the current API snapshot;
  Forgejo/Gitea/GitLab derive it from webhook commit statuses. Backed by the
  provider-appropriate check counts.

So "is it merged?" is `state == "merged"` (or `merged_at != null`); "is it still
a draft?" is `state == "draft"`; coarse CI status is `checks_conclusion`.

If the command returns no linked PRs after a PR was opened, check the syntax
first: the key must be in the PR title or branch, or right after a closing
keyword in the body — a bare body mention does not count. When the syntax is the
problem, editing the title re-runs the scan. If a person removed
the PR from the issue, it stays removed until someone links it again.

If the key is already written correctly and the list is still empty, stop editing
the PR blind: another no-op edit cannot fix an integration that never received the
event. Check the integration side instead — whether the app is installed on that
repository, whether the installation is bound to this workspace, whether
auto-linking is turned off for the workspace, and whether the event reached the
platform at all. A delivery that failed is not retried on its own, but it can be
redelivered once the receiving side is fixed. Report what you found in the result
comment rather than repeating the edit.

## Listing and ordering issues

`issue list` reads one page at a time, with a server maximum of 100 issues.
Advance `--offset` by the number of issues actually returned. If the server
cannot count matching issues, it returns `failed to count issues` as an error;
do not treat that failure as an empty or complete list. Older servers can
substitute the page length for a failed count, so that value alone is not proof
that all matching issues have been read.

`issue reorder` reads the issue's project-scoped status column before writing
its new position. When a legacy total is unavailable or no larger than its
page, it reads through an empty page. A failed request, malformed page, or
duplicate issue stops the operation before any position write. This protects
against truncated or repeated pages, but does not promise a snapshot across
concurrent edits. There is no CLI bulk-export or `--all` mode.

## Custom properties: typed workflow state

Workspaces may define custom issue properties (Severity, Environment, QA
Status, Reviewer, ...). They are the place for durable, typed issue state:
values are validated against the definition (select options, date format,
http(s) URL, member reference), visible in the issue sidebar, and addressed
by name.

- Read what exists before writing: `monica property list` shows the catalog;
  `monica issue property list <issue-id>` shows values set on the issue.
- Set values by property name and option name — the CLI translates to ids:

```bash
monica issue property set <issue-id> --name Environment --value staging
monica issue property set <issue-id> --name Platforms --value "iOS,Android"
monica issue property set <issue-id> --name Reviewer --value Bohan
monica issue property unset <issue-id> --name Environment
```

- A validation error lists the legal options — fix the value and retry.
- `actor` / `multi_actor` properties (Reviewer, Escalation contact, ...) hold
  workspace members only. `--value` takes a member name, email, UUID, short id,
  or an explicit `member:<uuid>`; `multi_actor` takes a comma-separated list
  (duplicates dropped, order kept, max 20).
- Definitions may include an optional catalog icon for visual identification;
  it does not change the property's type or value validation.
- Agents cannot create or edit property definitions (owner/admin humans only).
  If a needed property does not exist, propose it in a comment instead.
- Where state belongs: workflow state a human should see and filter by goes in
  a property; the stage the issue is at goes in its status; everything else —
  what you did this run, what you found — goes in the result comment.
- `issue list` filters and sorts by property with the same name addressing:

```bash
monica issue list --property "Impact=High" --property "Impact=Medium" --output json
monica issue list --property "QA Status=__none__" --status in_review --output json
monica issue list --sort property:Impact --direction desc --output json
```

- `--property` takes one `Name=Value` per flag. Repeating the same property
  matches ANY of its values; different properties must ALL match. Values are
  option names or ids (select types), `true`/`false` (checkbox), a member
  name/email/id (actor types), or the value itself for text, url, number,
  and date (`YYYY-MM-DD`). The reserved value `__none__` matches
  issues where the property is unset (works for every type; it is not
  index-backed, so use it for targeted audits rather than as a default
  listing filter). Only `=` is supported today; the `>=`, `<=` and `!=`
  spellings are reserved for comparison filters and are rejected.
- `--sort property:<name-or-id>` orders select properties by option order —
  an ordinal scale (Low < Medium < High) sorts by meaning — and number/date/
  text/url by value; issues without the property sort last either way.
  Archived properties and types without an order (multi_select, checkbox,
  actor kinds) are rejected up front.
- `issue list` and `issue get` return `properties` as a map of definition id
  to stored value. Add `--resolve-properties` in JSON mode to get the rows
  `issue property list` prints instead (name, type, stored value, display
  names); the CLI makes at most one catalog request for the whole page, so
  no `property list` call is needed:

```bash
monica issue list --status in_progress --output json --resolve-properties
monica issue get <issue-id> --resolve-properties
```

  Read `display` for a single value and `display_values` for a multi_select
  or multi_actor value; `value` keeps the stored ids.

## Issue labels: lightweight classification

Use labels for lightweight classification and routing that is not durable
workflow state. Labels are attached through the issue-label subcommands, not
through `issue update` and not through a raw `monica api` request:

```bash
monica label list --output json
monica issue label list <issue-id> --output json
monica issue label add <issue-id> --label "claim:active"
monica issue label remove <issue-id> <label-id>
```

- `issue label add` accepts either a label UUID or one exact label name. If
  more than one workspace label has the same name, resolve the full UUID with
  `monica label list --output json` and use that instead.
- Add is idempotent: attaching an already-attached label leaves the issue in
  the same state. Read the current label list before removing a label.
- A label is not a lease or a lock. If work must be claimed exclusively, use
  the issue's supported claim/assignment flow and record the outcome in the
  result comment; never treat `claim:active` as proof that an agent owns work.

## Gongfeng merge requests
For commands and authorization, see [advanced issue workflows](advanced-issue-workflows.md#gongfeng-merge-requests).

## Status changes have server side effects

A status change is not cosmetic — the server enqueues or skips agent work based
on it. These are the contracts, not advice.

The rules below name fixed built-in status keys, not category-wide behaviors.
Custom statuses have only lifecycle semantics: unstarted, started, done
(successful terminal), or closed (cancelled terminal). They do not inherit
Backlog parking, In Review completion, Blocked failure, or In Progress recovery.
Use the built-in key when its special behavior is needed. Built-in definitions
cannot be edited or archived.

Archive a custom status only after moving every issue off it, including
completed/canceled issues. An occupied status returns HTTP 409 with code
`issue_status_in_use` and `issue_count`; it remains active. Use Settings >
View issues to inspect and move its issues, then retry. For terminal-status
replacement, preserve the lifecycle meaning (`done` to `done`, `closed` to
`closed`); do not reopen or cancel completed work just to retire a status.
Archival does not move issues automatically. Historical issues on previously
archived statuses remain readable via an explicit status filter.

- **`backlog`** parks an agent-assigned issue: the assignee is set but no task
  fires. Moving `backlog → todo` (or any non-done/non-cancelled status) enqueues
  the assigned agent then.
- **`in_progress` / `in_review`** are agent-managed CLI mutations, not automatic
  side effects of a task starting or finishing. The runtime brief asks agents to
  write the state the issue is in whenever their work changes it — not from
  the trigger type or the run's lifecycle, and not gated on being the
  assignee. Writes happen whenever the state changes, mid-turn included: a
  turn that advances the issue's own ask sets `in_progress` as soon as that
  is known, so the board shows the work while it runs; a blocker is recorded
  when it is hit; and the turn must not exit with a stale value — delivered
  the issue's own ask → `in_review`; work continues beyond the turn
  (dispatched sub-issues, partial delivery) → `in_progress`; stuck →
  `blocked`. A turn that produces none of the issue's own deliverable —
  answering a question, consulting on work owned elsewhere — writes nothing
  at any point. The kind of activity never decides this: research, design,
  planning, and review all count as the work exactly when they are what the
  issue asks for (a review-the-PR issue is being worked the moment reviewing
  starts). Questions, discussion, or acknowledgements never move the status.
  Squad leaders: dispatching members is not delivery — a dispatch turn
  leaves the parent `in_progress`, and it moves to `in_review` only when a
  later re-trigger confirms the overall goal is met.
- **`in_review`** is an accepted issue status. Some workflows use it while a PR
  is open and awaiting review; moving to it is an explicit mutation.
- **`done`** on a child issue posts a system comment on its parent. If a PR
  carries close intent (`Closes MUL-XXXX`), it advances the issue to `done`
  itself on merge — you do not also need to flip it manually.
- **`cancelled`** is a terminal, user-driven decision to close the issue. Like
  `done` it enqueues no new agent work, but it does **not** stop tasks already in
  flight — a run in progress keeps going. To stop a running task, cancel the
  task itself.
  A cancelled issue may also be marked as a **duplicate** of another issue.
  When you cancel an issue because the work already exists elsewhere, mark it
  with `monica issue status <id> cancelled --duplicate-of <original>` rather
  than cancelling and explaining in a comment: only the mark links the two.
  The original must not itself be a duplicate, and an issue that others are
  marked as duplicates of cannot be marked; the command reports both refusals.
  (`GET /api/issues/<id>/duplicates` shows both sides; issue responses carry
  the original as `duplicate_of` with its id, identifier, title and status
  while the mark counts). Moving it to any
  status other than `cancelled` removes the mark, so reopen a duplicate only
  when it is really separate work. Marking logs `duplicate_marked` on the
  duplicate and `duplicate_added` on the original; removing the mark logs
  `duplicate_unmarked` / `duplicate_removed` (`monica issue timeline --action`).
- **Failed issue-triggered tasks** may roll an issue from `in_progress` back to
  `todo` when no active task / retry remains — that is the main server-owned
  status write on the agent-run path.

## Claim ownership without duplicating a run

Assigning an active issue to an agent normally starts a run. When the work is
already underway and the write only records ownership or progress, pass
`--no-start` on every command in that flow:

```bash
monica issue assign <issue-id> --to-id <agent-id> --no-start
monica issue update <issue-id> --assignee-id <agent-id> --no-start
monica issue status <issue-id> in_progress --no-start
```

Before self-assigning, check the target issue's comment history for an existing
claim. The server also suppresses a trusted self-assignment when the exact
target `(issue, agent)` pair already has a non-terminal task, but it
deliberately keeps same-agent handoffs to a fresh issue starting runs:
cross-issue serial chains and triage batches rely on that.

## Who else is running right now

Nothing about concurrent runs is pushed into your prompt: the answer changes
while a turn is running, and most turns never need it. Ask the server on the
turns that do — before opening a PR against code a sibling issue also touches:

```bash
monica issue runs <issue-id> --active --output json     # in-flight runs on this issue
monica issue runs <issue-id> --siblings --output json   # ...and across the sub-issue family
```

`--active` drops the execution history and returns only `queued` / `dispatched`
/ `running` / `waiting_local_directory` runs. `--siblings` widens the same read
to the issue's family — its parent (or itself, when it has no parent) plus every
child of that parent — and labels each row with the issue it belongs to, which
is how you find another agent already working on a sibling sub-issue before you
open a second PR against the same code.

The family read returns a compact row — task, issue, agent, status, started —
not the full execution-log record. If you need a run's detail, follow the task
id with `monica issue run-messages`.

Rows come back running-first, newest-first within a status, and the family read
is capped at 20. When the cap truncates the answer the CLI prints a warning on
stderr — read it. Without that warning a short list means "nobody else is
there"; with it, the list proves nothing about the runs it did not return.

Both are advisory reads. Nothing here reserves an issue or serialises anything:
a run you see may finish a second later, and one you don't see may start a
second later. Coordinate through the issue's comments — the reads tell you whom
to coordinate with.

## Sub-issues: todo starts work now, backlog parks it

On an agent-assigned issue, create status decides whether the assignee fires
immediately. A non-backlog status (e.g. `todo`) enqueues the agent at create
time; `backlog` sets the assignee without triggering.

Parallel children — all start now:

```bash
monica issue create --title "..." --parent <issue-id> --assignee <agent> --status todo
```

Strictly serial children — park later steps, promote one at a time:

```bash
monica issue create --title "Step 2: ..." --parent <issue-id> --assignee <agent> --status backlog
monica issue status <child-id> todo   # promote when the previous step is truly done
```

Creating every serial step as `todo` enqueues the whole chain at once.

### Stages: order sub-issues into barrier groups

`--stage <N>` (N >= 1) groups sub-issues under the same parent into ordered
stages. The server wakes the parent assignee when a stage closes while a later
stage is waiting, and once more when every sub-issue is closed. A stage closes
when every sub-issue through that stage has reached a terminal status
(`done`/`cancelled`). A completion that closes nothing is silent. A sibling set
with **no** stages wakes the parent once when the last child finishes. A parent
in `backlog` catches up when it leaves backlog; a member assignee receives an
inbox notification instead of an agent run.

Advancement is agent-driven: when a whole stage finishes, the server only
detects the closed barrier and wakes the parent assignee. The assignee then
decides whether to promote the next stage's `backlog` sub-issues to `todo`.

```bash
# Stage 1 runs now; later stages parked until promoted
monica issue create --title "Research A" --parent <id> --assignee <agent> --stage 1 --status todo
monica issue create --title "Research B" --parent <id> --assignee <agent> --stage 1 --status todo
monica issue create --title "Build"      --parent <id> --assignee <agent> --stage 2 --status backlog
monica issue create --title "Ship"       --parent <id> --assignee <agent> --stage 3 --status backlog
```

When both Stage 1 sub-issues finish, the parent's assignee is woken by the
sub-issue rule. Its `[WAKEUP]` block lists the stages and names the next one.
Inspect the layout, then promote the next stage:

```bash
monica issue children <parent-id>             # sub-issues grouped by stage
monica issue status <stage-2-child-id> todo   # promote when its deps are met
```

`issue children --output json` reports per-stage `done` counts, including custom
statuses in terminal categories. When reading issue JSON, `status` is the exact
key; `status_category` retains the seven-value API enum for installed clients:
`backlog` / `todo` mean unstarted, `in_progress` / `in_review` / `blocked` mean
started, `done` means successful terminal, and `cancelled` means cancelled
terminal (the internal closed category). These values encode lifecycle, not
built-in automation behavior. Check `status_category` for `done` / `cancelled`
(or use the stage counts), not just the concrete `status` key, to recognize
terminal children.

Read each sub-issue's description before promoting and only promote items whose
stated dependencies are met; if a description conflicts with the parent's
breakdown, leave it `backlog` and comment to confirm first.

## Charts and files in a comment

For inline chart and attachment behavior, see [advanced issue workflows](advanced-issue-workflows.md#charts-and-files-in-a-comment).

## Incorrect to correct

PR title (link the issue):

```text
Fix login redirect                  # incorrect — no issue key, won't link
MUL-123: fix login redirect        # correct — links the PR
```

Serial / phased sub-issues (don't start the whole chain at once):

```bash
# incorrect — all fire immediately, no ordering
monica issue create --title "Step 2" --parent <issue-id> --assignee <agent> --status todo
monica issue create --title "Step 3" --parent <issue-id> --assignee <agent> --status todo

# correct — stage them; Stage 1 runs, later stages park and are promoted as
# each stage's barrier closes
monica issue create --title "Step 1" --parent <issue-id> --assignee <agent> --stage 1 --status todo
monica issue create --title "Step 2" --parent <issue-id> --assignee <agent> --stage 2 --status backlog
monica issue create --title "Step 3" --parent <issue-id> --assignee <agent> --stage 3 --status backlog
```

### Default for code-changing issue work

When an issue run changes code in a checked-out GitHub repo, the default handoff
is to open or update a PR before posting the final Monica issue comment, unless
the user explicitly asked for a local-only change or no PR. This is a default, not
an unconditional command: if no code changed, say no PR is needed; if PR creation
is blocked by auth, failing tests, or missing remote state, report that blocker
instead of pretending the run is complete. Do not add a closing keyword unless
the issue should auto-advance to done.

Use a routable issue key in the PR title, body, or branch so the webhook can link
the PR back to the issue. If the PR should close the issue on merge, put the key
immediately after a closing keyword in the title or body, for example:

```text
MUL-2759: fix login redirect        # links only
Closes MUL-2759                     # links and records close intent
```

In the final issue comment, include the PR URL when a PR exists. If the task did
not produce a PR because no code changed or the user asked not to create one, say
that explicitly.

## Issue wakeups

For event, condition, timer, and check-in rules, see [advanced issue workflows](advanced-issue-workflows.md#issue-wakeups).
