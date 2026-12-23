use fpt_core::{CommandSpec, RiskLevel};

const UPLOAD_URL_EXAMPLES: &[&str] = &[
    "fpt upload url Shot 123 sg_uploaded_movie movie.mp4 --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt upload url Version 456 sg_uploaded_movie render.mov --content-type video/quicktime --site ...",
    "fpt upload url Version 456 sg_uploaded_movie large_file.mov --multipart --site ...",
];

const DOWNLOAD_URL_EXAMPLES: &[&str] = &[
    "fpt download url Shot 123 sg_uploaded_movie --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt download url Attachment 789 this_file --site ...",
];

const THUMBNAIL_URL_EXAMPLES: &[&str] = &[
    "fpt thumbnail url Asset 55 --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt thumbnail url Shot 100 --site ...",
];

const UPLOAD_NOTES: &[&str] = &[
    "Returns a pre-signed upload URL and upload parameters from ShotGrid",
    "Use the returned URL to PUT/POST the file bytes directly to storage",
    "Pass --multipart for large files to receive a multipart upload URL",
    "content-type defaults to application/octet-stream if not specified",
];

const DOWNLOAD_NOTES: &[&str] = &[
    "Returns a pre-signed download URL for the specified entity field attachment",
    "The URL is time-limited; fetch the file immediately after calling this command",
];

const THUMBNAIL_NOTES: &[&str] = &[
    "Returns the thumbnail image URL for the specified entity record",
    "Uses the REST endpoint GET /entity/{type}/{id}/image",
];

pub const UPLOAD_URL_SPEC: CommandSpec = CommandSpec {
    name: "upload.url",
    summary: "Get a pre-signed upload URL for an entity field attachment",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + field_name + file_name",
    output: "json upload parameters",
    examples: UPLOAD_URL_EXAMPLES,
    notes: UPLOAD_NOTES,
};

pub const DOWNLOAD_URL_SPEC: CommandSpec = CommandSpec {
    name: "download.url",
    summary: "Get a pre-signed download URL for an entity field attachment",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + field_name",
    output: "json with download_url",
    examples: DOWNLOAD_URL_EXAMPLES,
    notes: DOWNLOAD_NOTES,
};

pub const THUMBNAIL_URL_SPEC: CommandSpec = CommandSpec {
    name: "thumbnail.url",
    summary: "Get the thumbnail image URL for an entity record",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id",
    output: "json with thumbnail_url",
    examples: THUMBNAIL_URL_EXAMPLES,
    notes: THUMBNAIL_NOTES,
};

const FILMSTRIP_URL_EXAMPLES: &[&str] = &[
    "fpt filmstrip url Version 456 --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt filmstrip url Shot 123 --site ...",
];

const FILMSTRIP_NOTES: &[&str] = &[
    "Returns the filmstrip thumbnail image URL for the specified entity record",
    "Uses the REST endpoint GET /entity/{type}/{id}/filmstrip_image",
    "Filmstrip thumbnails are typically available on Version and Shot entities",
];

pub const FILMSTRIP_URL_SPEC: CommandSpec = CommandSpec {
    name: "filmstrip.url",
    summary: "Get the filmstrip thumbnail image URL for an entity record",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id",
    output: "json with filmstrip_url",
    examples: FILMSTRIP_URL_EXAMPLES,
    notes: FILMSTRIP_NOTES,
};

const THUMBNAIL_UPLOAD_EXAMPLES: &[&str] = &[
    "fpt thumbnail upload Shot 123 --input @image_data.json --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt thumbnail upload Version 456 --input '{\"filename\":\"thumb.jpg\"}' --site ...",
];

const THUMBNAIL_UPLOAD_NOTES: &[&str] = &[
    "Uploads a thumbnail image for the specified entity record via PUT /entity/{type}/{id}/image",
    "Input must be a JSON object with the thumbnail upload payload",
    "Replaces any existing thumbnail on the entity record",
];

pub const THUMBNAIL_UPLOAD_SPEC: CommandSpec = CommandSpec {
    name: "thumbnail.upload",
    summary: "Upload a thumbnail image for an entity record",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + thumbnail upload body JSON",
    output: "json",
    examples: THUMBNAIL_UPLOAD_EXAMPLES,
    notes: THUMBNAIL_UPLOAD_NOTES,
};

const RECORD_UPLOAD_URL_EXAMPLES: &[&str] = &[
    "fpt upload record-url Shot 123 movie.mp4 --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt upload record-url Version 456 large.mov --multipart --site ...",
];

const RECORD_UPLOAD_URL_NOTES: &[&str] = &[
    "Uses GET /entity/{entity}/{id}/_upload",
    "Returns a pre-signed URL for uploading an attachment to the record",
];

pub const RECORD_UPLOAD_URL_SPEC: CommandSpec = CommandSpec {
    name: "upload.record-url",
    summary: "Get a record-level upload URL",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + file_name",
    output: "json upload parameters",
    examples: RECORD_UPLOAD_URL_EXAMPLES,
    notes: RECORD_UPLOAD_URL_NOTES,
};

const RECORD_UPLOAD_FILE_EXAMPLES: &[&str] = &[
    "fpt upload record-file Shot 123 --file ./movie.mp4 --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt upload record-file Shot 123 --file ./movie.mp4 --display-name 'Final Cut' --site ...",
];

const RECORD_UPLOAD_FILE_NOTES: &[&str] = &[
    "Performs the full record upload flow: GET /entity/{entity}/{id}/_upload, PUT file bytes to the pre-signed URL (putRecordUpload), then POST /entity/{entity}/{id}/_upload to complete",
    "The local file is read by fpt; no external HTTP PUT step is needed",
    "Pass --display-name to set an optional Attachment display name in upload_data",
];

pub const RECORD_UPLOAD_FILE_SPEC: CommandSpec = CommandSpec {
    name: "upload.record-file",
    summary: "Upload a local file to an entity record",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + --file <local path> + optional --display-name",
    output: "json upload completion response",
    examples: RECORD_UPLOAD_FILE_EXAMPLES,
    notes: RECORD_UPLOAD_FILE_NOTES,
};

const RECORD_UPLOAD_COMPLETE_EXAMPLES: &[&str] =
    &["fpt upload record-complete Shot 123 --input '{\"filename\":\"movie.mp4\"}' --site ..."];

const RECORD_UPLOAD_COMPLETE_NOTES: &[&str] = &[
    "Uses POST /entity/{entity}/{id}/_upload",
    "Completes a previously started record-level upload and links the attachment",
];

pub const RECORD_UPLOAD_COMPLETE_SPEC: CommandSpec = CommandSpec {
    name: "upload.record-complete",
    summary: "Complete a record-level upload",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + JSON completion body",
    output: "json",
    examples: RECORD_UPLOAD_COMPLETE_EXAMPLES,
    notes: RECORD_UPLOAD_COMPLETE_NOTES,
};

const RECORD_UPLOAD_MULTIPART_EXAMPLES: &[&str] = &[
    "fpt upload record-multipart Shot 123 --input '[[\"upload_type\",\"s3\"],[\"part_number\",\"2\"]]' --site ...",
];

const RECORD_UPLOAD_MULTIPART_NOTES: &[&str] = &[
    "Uses GET /entity/{entity}/{id}/_upload/multipart",
    "Input is a JSON array of [key, value] query parameters (filename, upload_type, timestamp, upload_id, part_number)",
];

pub const RECORD_UPLOAD_MULTIPART_SPEC: CommandSpec = CommandSpec {
    name: "upload.record-multipart",
    summary: "Get the next record-level multipart upload URL",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + JSON array of query parameters",
    output: "json upload URL",
    examples: RECORD_UPLOAD_MULTIPART_EXAMPLES,
    notes: RECORD_UPLOAD_MULTIPART_NOTES,
};

const RECORD_UPLOAD_ABORT_EXAMPLES: &[&str] =
    &["fpt upload record-abort Shot 123 --input '{\"upload_id\":\"abc\"}' --site ..."];

const RECORD_UPLOAD_ABORT_NOTES: &[&str] = &[
    "Uses POST /entity/{entity}/{id}/_upload/multipart_abort",
    "Aborts an in-progress record-level multipart upload",
];

pub const RECORD_UPLOAD_ABORT_SPEC: CommandSpec = CommandSpec {
    name: "upload.record-abort",
    summary: "Abort a record-level multipart upload",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + JSON abort body",
    output: "json",
    examples: RECORD_UPLOAD_ABORT_EXAMPLES,
    notes: RECORD_UPLOAD_ABORT_NOTES,
};

const FIELD_UPLOAD_URL_EXAMPLES: &[&str] = &[
    "fpt upload field-url Shot 123 sg_uploaded_movie movie.mp4 --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt upload field-url Version 456 sg_uploaded_movie large.mov --multipart --site ...",
];

const FIELD_UPLOAD_URL_NOTES: &[&str] = &[
    "Uses GET /entity/{entity}/{id}/{field_name}/_upload",
    "Returns a pre-signed URL and upload parameters for the specified field",
    "Pass --multipart for large files to receive a multipart upload URL",
];

pub const FIELD_UPLOAD_URL_SPEC: CommandSpec = CommandSpec {
    name: "upload.field-url",
    summary: "Get a field-level upload URL",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + field_name + file_name",
    output: "json upload parameters",
    examples: FIELD_UPLOAD_URL_EXAMPLES,
    notes: FIELD_UPLOAD_URL_NOTES,
};

const FIELD_UPLOAD_FILE_EXAMPLES: &[&str] = &[
    "fpt upload field-file Shot 123 sg_uploaded_movie --file ./movie.mp4 --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt upload field-file Shot 123 sg_uploaded_movie --file ./movie.mp4 --display-name 'Final Cut' --site ...",
];

const FIELD_UPLOAD_FILE_NOTES: &[&str] = &[
    "Performs the full field upload flow: GET /entity/{entity}/{id}/{field}/_upload, PUT file bytes to the pre-signed URL (putFieldUpload), then POST /entity/{entity}/{id}/{field}/_upload to complete",
    "The local file is read by fpt; no external HTTP PUT step is needed",
    "Pass --display-name to set an optional Attachment display name in upload_data",
];

pub const FIELD_UPLOAD_FILE_SPEC: CommandSpec = CommandSpec {
    name: "upload.field-file",
    summary: "Upload a local file to an entity field",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + field_name + --file <local path> + optional --display-name",
    output: "json upload completion response",
    examples: FIELD_UPLOAD_FILE_EXAMPLES,
    notes: FIELD_UPLOAD_FILE_NOTES,
};

const FIELD_UPLOAD_COMPLETE_EXAMPLES: &[&str] = &[
    "fpt upload field-complete Shot 123 sg_uploaded_movie movie.mp4 --input '{\"key\":\"value\"}' --site ...",
];

const FIELD_UPLOAD_COMPLETE_NOTES: &[&str] = &[
    "Uses POST /entity/{entity}/{id}/{field_name}/_upload",
    "Completes a field-level upload and links the attachment to the given field",
];

pub const FIELD_UPLOAD_COMPLETE_SPEC: CommandSpec = CommandSpec {
    name: "upload.field-complete",
    summary: "Complete a field-level upload",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + field_name + file_name + JSON completion body",
    output: "json",
    examples: FIELD_UPLOAD_COMPLETE_EXAMPLES,
    notes: FIELD_UPLOAD_COMPLETE_NOTES,
};

const FIELD_UPLOAD_MULTIPART_EXAMPLES: &[&str] = &[
    "fpt upload field-multipart Shot 123 sg_uploaded_movie --input '[[\"part_number\",\"2\"]]' --site ...",
];

const FIELD_UPLOAD_MULTIPART_NOTES: &[&str] = &[
    "Uses GET /entity/{entity}/{id}/{field_name}/_upload/multipart",
    "Input is a JSON array of [key, value] query parameters for the multipart upload",
];

pub const FIELD_UPLOAD_MULTIPART_SPEC: CommandSpec = CommandSpec {
    name: "upload.field-multipart",
    summary: "Get the next field-level multipart upload URL",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + field_name + JSON array of query parameters",
    output: "json upload URL",
    examples: FIELD_UPLOAD_MULTIPART_EXAMPLES,
    notes: FIELD_UPLOAD_MULTIPART_NOTES,
};

const FIELD_UPLOAD_ABORT_EXAMPLES: &[&str] = &[
    "fpt upload field-abort Shot 123 sg_uploaded_movie --input '{\"upload_id\":\"abc\"}' --site ...",
];

const FIELD_UPLOAD_ABORT_NOTES: &[&str] = &[
    "Uses POST /entity/{entity}/{id}/{field_name}/_upload/multipart_abort",
    "Aborts an in-progress field-level multipart upload",
];

pub const FIELD_UPLOAD_ABORT_SPEC: CommandSpec = CommandSpec {
    name: "upload.field-abort",
    summary: "Abort a field-level multipart upload",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + field_name + JSON abort body",
    output: "json",
    examples: FIELD_UPLOAD_ABORT_EXAMPLES,
    notes: FIELD_UPLOAD_ABORT_NOTES,
};
