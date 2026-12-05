# Independent Monica reviews

Use extra reviewers sparingly: a normal, contained code review stays with the
current agent. For a broad or high-risk change, two independent reviews can help
when dispatch is authorized and the task budget permits it. When the user asks
for multiple models, verify two distinct effective models; agent names or
configured labels alone do not prove that. Never hard-code a provider, model
slug, runtime, or generic task tool. If the effective model cannot be verified,
say so and do not call the result multi-model.

Use only an existing Monica issue explicitly tied to this review. Read it with
`monica issue get <issue-id> --output json`, inspect available agents with
`monica agent list --output json`, and check existing work with
`monica issue runs <issue-id> --active --output json`. Resolve real agent UUIDs
from the returned data. For a multiple-model request, verify the effective
provider/model for each selected agent using its actual Monica configuration;
if configuration does not establish distinct effective models, report the
limitation before dispatch. Do not create a new issue or alter agent bindings.

Send two independent, bounded review notes to two different agent IDs using
separate tracked dispatches:

```text
monica issue dispatch <issue-id> --to-id <first-agent-uuid> --note "Review repository <repo> at source SHA <sha> against base SHA <base-sha> independently, limited to <changed paths and requested behavior>; do not edit files or approve an MR. Return only evidence-backed findings and checks actually run." --output json
monica issue dispatch <issue-id> --to-id <second-agent-uuid> --note "Review repository <repo> at source SHA <sha> against base SHA <base-sha> independently, limited to <changed paths and requested behavior>; do not edit files or approve an MR. Return only evidence-backed findings and checks actually run." --output json
```

These are separate queued runs; separate `issue dispatch` calls do not promise
simultaneous execution. The CLI also has `issue dispatch-plan`, where
`--parallel` groups follow its first `--to`/`--to-id` target and `--then` adds
later handoff steps. Do not assume that plan shape runs the two reviewers
together; check the installed command's `--help` and use it only when its stages
match the review. Do not dispatch to the same reviewer twice, create extra
reviewers, or retry a failed/slow run in a loop. Keep the target SHA and scope
identical in both notes. If a relevant run is already active, coordinate rather
than duplicating it.

Read back the full run list with `monica issue runs <issue-id> --output json`;
inspect each returned run using
`monica issue run-messages <run-id> --output json`. Confirm two distinct run/task
IDs, their actual target agents, and the same source SHA/scope in each review
context. A reused or suppressed run is not a second independent review. Confirm
both runs reached terminal completion before synthesizing. An absent, active,
failed, or incomplete response is not a completed review. Preserve each
review's actual model identity if verified; otherwise label it unknown or the
same model. Group duplicate findings, compare conflicting claims with the
source and test evidence, and record which reviewer supports each remaining
finding. The current agent then performs the final evidence-based synthesis.

`--output json` is machine-readable stdout; keep CLI warnings on stderr rather
than mixing streams. Do not claim the agents ran in parallel unless the run
readback demonstrates overlapping execution.
