use fpt_core::{CommandSpec, RiskLevel};

const IDENTITY_SCOPES_EXAMPLES: &[&str] =
    &["fpt identity scopes --site ... --auth-mode script --script-name ... --script-key ..."];

const IDENTITY_SCOPES_NOTES: &[&str] = &[
    "Uses the REST endpoint GET /identity/scopes",
    "Returns the active logins for the caller's Autodesk identity",
    "Requires a site-issued JWT bearer token; human-user logins may be rejected",
];

pub const IDENTITY_SCOPES_SPEC: CommandSpec = CommandSpec {
    name: "identity.scopes",
    summary: "List active logins for the caller's Autodesk identity",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "none",
    output: "json identity scopes",
    examples: IDENTITY_SCOPES_EXAMPLES,
    notes: IDENTITY_SCOPES_NOTES,
};
