# Trace impact and verify critical preconditions

Start from the fixed source and base SHAs plus the requested behavior. List the
changed files, then trace each risky change from its real entry point through
callers, authorization, validation, state changes, external effects, and error
handling. Follow generated queries and the source query, not just the caller's
name. Identify adjacent routes, runtimes, agents, jobs, migrations, and shared
consumers that could observe the same state.

For every critical safety claim, record the code path and the strongest evidence
available:

| Claim | Evidence to verify |
| --- | --- |
| Only the intended actor can reach a mutation | Route and handler checks, then allowed and denied tests on the reviewed SHA |
| Data remains valid across the change | Read/write paths, schema constraints, migration ordering, rollback or compatibility tests |
| Failure does not leave partial or stale state | Transaction/error/cancellation paths and executed failure tests |
| The intended workflow still works | Tests or controlled end-to-end receipts for the affected caller and downstream consumer |

Read exact-target CI receipts when they contain the required evidence. Verify
the command, target SHA, fixture/prerequisites, actual test events, exit status,
and whether the result is terminal. If critical execution evidence is missing,
run the smallest existing validation in an authorized review-owned copy or
isolated fixture; never run it against a production service. If no suitable
fixture exists, report it as unexecuted. A test name, source assertion,
successful build, skipped test, or old-head receipt alone proves no runtime
behavior. Mark code inspection and execution evidence separately.

Estimate blast radius from the concrete call graph: who can trigger the change,
which records or services it can affect, what neighboring paths share those
resources, and what the user-visible failure and recovery are. Keep the review
within the requested target. Do not prescribe broader rewrites or claim a
deployment, OS sandbox, or production check that was not observed.
