use fpt_core::{CommandSpec, RiskLevel};

const EXPORT_EXAMPLES: &[&str] = &[
    "fpt export page --page-id 42 --format csv --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt export page-layout --page-id 42 --layout-name my_layout --format csv --site ...",
];

const EXPORT_NOTES: &[&str] = &[
    "Export endpoints are served under /api/{ver}/exports/page",
    "The format argument becomes the file extension in the path: exports/page/{id}.{format}",
    "Supported formats depend on server configuration; csv and xml are common",
];

const EXPORT_PAGE_LAYOUT_NOTES: &[&str] = &[
    "Exports a named layout for a page: exports/page/{id}/{layout_name}.{format}",
    "The layout_name must match an existing saved layout on the page",
];

pub const EXPORT_PAGE_SPEC: CommandSpec = CommandSpec {
    name: "export.page",
    summary: "Export a ShotGrid page to a file (CSV, XML, etc.)",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "page id and format string",
    output: "json envelope containing file content or download URL",
    examples: EXPORT_EXAMPLES,
    notes: EXPORT_NOTES,
};

pub const EXPORT_PAGE_LAYOUT_SPEC: CommandSpec = CommandSpec {
    name: "export.page-layout",
    summary: "Export a named layout of a ShotGrid page to a file",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "page id, layout name, and format string",
    output: "json envelope containing file content or download URL",
    examples: EXPORT_EXAMPLES,
    notes: EXPORT_PAGE_LAYOUT_NOTES,
};
