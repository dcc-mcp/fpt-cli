use fpt_core::{CommandSpec, RiskLevel};

const TRANSCODE_EXAMPLES: &[&str] = &[
    "fpt transcode metadata --record-id 1234 --input '{\"key\":\"value\"}' --site ... --auth-mode script --script-name ... --script-key ...",
];

const TRANSCODE_NOTES: &[&str] = &[
    "Transcode metadata endpoint: POST /api/{ver}/transcode/attachment_metadata/{record_id}",
    "Used to set or update transcoding metadata for an attachment record",
    "Requires a JSON body; shape depends on the media type being transcoded",
];

pub const TRANSCODE_METADATA_SPEC: CommandSpec = CommandSpec {
    name: "transcode.metadata",
    summary: "Set or update transcoding metadata for an attachment record",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "attachment record id and JSON body",
    output: "json",
    examples: TRANSCODE_EXAMPLES,
    notes: TRANSCODE_NOTES,
};
