## Description:

Control application UI through project-owned DCC-CUA for explicit DCC-CUA requests, including browsers, non-DCC apps, and DCC-MCP UI fallback.

This skill is ready for commercial/non-commercial use.

## Publisher:

[loonghao](https://clawhub.ai/user/loonghao)

### License/Terms of Use:

MIT-0

## Use Case:

Developers and automation agents use this skill to route explicit DCC-CUA UI tasks through the project-owned runtime, bind exact application or browser targets, and verify UI state changes without substituting generic computer-use providers.

### Deployment Geography for Use:

Global

## Known Risks and Mitigations:

Risk: UI automation may act on the wrong application, window, or browser tab if target binding is stale or incomplete.

Mitigation: Bind the exact process ID, native window handle, and browser target identifier when applicable; take a fresh observation whenever target identity changes.

Risk: Unexpected authentication, purchase, account-security, CAPTCHA, or permission prompts can cross trusted human boundaries.

Mitigation: Treat those prompts as human boundaries and stop for explicit handling or authorization before continuing.

Risk: Provider substitution or runtime repair failure could move UI work outside the intended DCC-CUA route.

Mitigation: Fail closed, report the exact runtime, readiness, capability, permission, or action blocker, and use another provider only after the user explicitly changes the requirement.

## Reference(s):

- [DCC-CUA skill homepage](https://github.com/dcc-mcp/dcc-mcp-agent-plugins/blob/main/plugins/dcc-mcp/skills/dcc-cua/SKILL.md)
- [Browser and non-DCC route](references/BROWSER_AND_DESKTOP.md)
- [Continuity, batching, and token budgets](references/CONTINUITY.md)
- [DCC-host route](references/DCC_HOST.md)

## Skill Output:

**Output Type(s):** [Guidance, Text, Shell commands]

**Output Format:** [Markdown with inline shell commands]

**Output Parameters:** [1D]

**Other Properties Related to Output:** [Provider-routing guidance with exact target binding and final-state verification requirements.]

## Skill Version(s):

0.19.106 (source: release metadata and skill metadata)

## Ethical Considerations:

Users should evaluate whether this skill is appropriate for their environment, review any generated or modified files before relying on them, and apply their organization's safety, security, and compliance requirements before deployment.
