---
name: monica-code-review
description: "Use when asked to review code, a diff, a pull or merge request, or assess change risk. Trigger for review requests; not for implementation or routine status updates."
user-invocable: false
allowed-tools: "Bash(monica *), Bash(git *)"
---

# Monica code review

Review a requested change; do not start a review merely because code is being
implemented. This built-in is delivered with every agent's task bundle, so use
it only when the task calls for review. It does not imply per-agent installation.

Do not modify the reviewed source, apply findings, approve or self-approve an MR,
or merge as part of a review.
Run existing validation only in a review-owned copy or isolated fixture, and
keep generated outputs there. Report findings with evidence and let the user or
owner decide what to change. Do not claim Monica enforces OS isolation or
prevents writes.

## Review sequence

1. Fix the target and intent before reading for findings. Record the repository,
   source SHA, comparison/base SHA, requested outcome, and scope. For a working
   tree, identify the exact staged, unstaged, and included untracked changes. If
   an MR updates, reread that same authorized MR's new source SHA and rerun the
   affected review and checks, keeping evidence for both snapshots separate.
   Ask only when the intent or target cannot be resolved; never combine versions.
2. Read the diff and the relevant caller, callee, and contract. Check actual
   authorization, data flow, state changes, error paths, and failure recovery.
   Follow the checks in [blast-radius.md](references/blast-radius.md), giving
   extra attention to security, concurrency, migrations, and shared paths.
3. Choose the review size. A small, local change gets one focused review by the
   current agent. A cross-subsystem, security-sensitive, concurrent, or
   migration change merits two independent Monica reviews only when tracked
   dispatch and its budget are authorized. A request for multiple models also
   requires two reviewers whose effective models can be verified as distinct.
   Use [independent-review.md](references/independent-review.md) for selection,
   dispatch, and readback. Do not create an issue or dispatch without an existing
   authorized task context.
4. Verify critical claims against actual execution evidence tied to this target
   SHA. Separate code-reading conclusions from executed tests. A missing,
   skipped, stale, or unfinished check is not a pass. Never infer that an
   invariant is enforced by the operating system merely because the task asks
   reviewers to follow it.
5. Deduplicate findings, resolve disagreements against source and execution
   evidence, and report the affected path/line, trigger, consequence, severity,
   and evidence. State unresolved questions and incomplete reviewer runs
   explicitly. Do not turn reviewer agreement into proof when both reviewers
   share a model or relied on the same unsupported assumption.

Only call the result multi-model when the effective models of both completed
reviews are verified and distinct. Otherwise label the actual reviewer/model
relationship, or report the requested multi-model review as unavailable.

Workflow inspiration: PStack v0.15.9 by Lauren Tan (MIT); independently
rewritten, not copied: https://github.com/cursor/plugins/tree/main/pstack
