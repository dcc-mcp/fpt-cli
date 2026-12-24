use fpt_core::{CommandSpec, RiskLevel};

const SCHEMA_ENTITIES_EXAMPLES: &[&str] = &[
    "fpt schema entities --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt schema entities --site ... --auth-mode user-password --username ... --password ...",
    "fpt schema entities --input '{\"project_id\": 123}' --site ...",
];
const SCHEMA_FIELDS_EXAMPLES: &[&str] = &[
    "fpt schema fields Shot --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt schema fields Shot --input '{\"project_id\": 123}' --site ...",
];

const SCHEMA_NOTES: &[&str] = &[
    "Schema endpoints currently return raw ShotGrid REST JSON",
    "Auth configuration supports script, user-password, and session-token",
    "Optional --input accepts query parameters such as project_id for project-scoped schema reads",
];

pub const SCHEMA_ENTITIES_SPEC: CommandSpec = CommandSpec {
    name: "schema.entities",
    summary: "Fetch schema for all entity types",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: Some("rpc"),
    input: "optional query parameters JSON",
    output: "json",
    examples: SCHEMA_ENTITIES_EXAMPLES,
    notes: SCHEMA_NOTES,
};

pub const SCHEMA_FIELDS_SPEC: CommandSpec = CommandSpec {
    name: "schema.fields",
    summary: "Fetch field schema for a specific entity",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: Some("rpc"),
    input: "entity name + optional query parameters JSON",
    output: "json",
    examples: SCHEMA_FIELDS_EXAMPLES,
    notes: SCHEMA_NOTES,
};

const SCHEMA_FIELD_CREATE_EXAMPLES: &[&str] = &[
    "fpt schema field-create Shot --input '{\"data_type\":\"text\",\"properties\":{\"name\":{\"value\":\"Custom Field\"}}}' --site ...",
];
const SCHEMA_FIELD_UPDATE_EXAMPLES: &[&str] = &[
    "fpt schema field-update Shot sg_custom_field --input '{\"properties\":{\"name\":{\"value\":\"Renamed Field\"}}}' --site ...",
];
const SCHEMA_FIELD_DELETE_EXAMPLES: &[&str] =
    &["fpt schema field-delete Shot sg_custom_field --site ..."];

const SCHEMA_FIELD_NOTES: &[&str] = &[
    "Schema field mutations require admin-level credentials",
    "field-create accepts a JSON body with `data_type` and `properties`",
    "field-delete is irreversible and requires careful use",
];

pub const SCHEMA_FIELD_CREATE_SPEC: CommandSpec = CommandSpec {
    name: "schema.field-create",
    summary: "Create a new custom field on an entity type",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + field definition JSON",
    output: "json",
    examples: SCHEMA_FIELD_CREATE_EXAMPLES,
    notes: SCHEMA_FIELD_NOTES,
};

pub const SCHEMA_FIELD_UPDATE_SPEC: CommandSpec = CommandSpec {
    name: "schema.field-update",
    summary: "Update properties of an existing custom field",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + field_name + properties JSON",
    output: "json",
    examples: SCHEMA_FIELD_UPDATE_EXAMPLES,
    notes: SCHEMA_FIELD_NOTES,
};

pub const SCHEMA_FIELD_DELETE_SPEC: CommandSpec = CommandSpec {
    name: "schema.field-delete",
    summary: "Delete a custom field from an entity type",
    risk: RiskLevel::Destructive,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + field_name",
    output: "json",
    examples: SCHEMA_FIELD_DELETE_EXAMPLES,
    notes: SCHEMA_FIELD_NOTES,
};

const SCHEMA_FIELD_READ_EXAMPLES: &[&str] = &[
    "fpt schema field-read Shot code --site ...",
    "fpt schema field-read Shot code --input '{\"project_id\": 123}' --site ...",
];

pub const SCHEMA_FIELD_READ_SPEC: CommandSpec = CommandSpec {
    name: "schema.field-read",
    summary: "Read the schema definition of a single field on an entity type",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + field_name + optional query parameters JSON",
    output: "json",
    examples: SCHEMA_FIELD_READ_EXAMPLES,
    notes: SCHEMA_NOTES,
};

const SCHEMA_ENTITY_READ_EXAMPLES: &[&str] = &[
    "fpt schema entity-read Shot --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt schema entity-read Shot --input '{\"project_id\": 123}' --site ...",
];

pub const SCHEMA_ENTITY_READ_SPEC: CommandSpec = CommandSpec {
    name: "schema.entity-read",
    summary: "Read the full schema definition of an entity type",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity name + optional query parameters JSON",
    output: "json",
    examples: SCHEMA_ENTITY_READ_EXAMPLES,
    notes: SCHEMA_NOTES,
};

const SCHEMA_FIELD_REVIVE_EXAMPLES: &[&str] = &[
    "fpt schema field-revive Shot sg_deleted_field --site ... --auth-mode script --script-name ... --script-key ...",
];

const SCHEMA_FIELD_REVIVE_NOTES: &[&str] = &[
    "Revives a previously deleted custom field via POST /api/{ver}/schema/{entity}/fields/{field_name}?revive=true",
    "The field must have been previously deleted and not yet purged",
];

pub const SCHEMA_FIELD_REVIVE_SPEC: CommandSpec = CommandSpec {
    name: "schema.field-revive",
    summary: "Revive a previously deleted custom field on an entity type",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + field_name",
    output: "json",
    examples: SCHEMA_FIELD_REVIVE_EXAMPLES,
    notes: SCHEMA_FIELD_REVIVE_NOTES,
};

const SCHEMA_ENTITY_UPDATE_EXAMPLES: &[&str] = &[
    "fpt schema entity-update CustomEntity --input '{\"name\":{\"value\":\"Renamed Entity\"}}' --site ...",
];

const SCHEMA_ENTITY_UPDATE_NOTES: &[&str] = &[
    "Updates entity type properties via PUT /api/{ver}/schema/{entity_type}",
    "Requires admin-level credentials",
];

pub const SCHEMA_ENTITY_UPDATE_SPEC: CommandSpec = CommandSpec {
    name: "schema.entity-update",
    summary: "Update properties of an entity type",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity name + properties JSON",
    output: "json",
    examples: SCHEMA_ENTITY_UPDATE_EXAMPLES,
    notes: SCHEMA_ENTITY_UPDATE_NOTES,
};

const SCHEMA_ENTITY_DELETE_EXAMPLES: &[&str] = &[
    "fpt schema entity-delete CustomEntity --site ... --auth-mode script --script-name ... --script-key ...",
];

const SCHEMA_ENTITY_DELETE_NOTES: &[&str] = &[
    "Deletes (retires) an entity type via DELETE /api/{ver}/schema/{entity_type}",
    "This is a destructive operation that requires admin-level credentials",
    "Once deleted, the entity type can no longer be used until revived",
];

pub const SCHEMA_ENTITY_DELETE_SPEC: CommandSpec = CommandSpec {
    name: "schema.entity-delete",
    summary: "Delete (retire) an entity type",
    risk: RiskLevel::Destructive,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity name",
    output: "json",
    examples: SCHEMA_ENTITY_DELETE_EXAMPLES,
    notes: SCHEMA_ENTITY_DELETE_NOTES,
};

const SCHEMA_ENTITY_CREATE_EXAMPLES: &[&str] = &[
    "fpt schema entity-create --input '{\"name\":{\"value\":\"CustomEntity01\"},\"schema_field_type\":{\"value\":\"entity\"}}' --site ...",
];

const SCHEMA_ENTITY_CREATE_NOTES: &[&str] = &[
    "Creates a new custom entity type via POST /api/{ver}/schema",
    "Requires admin-level credentials",
    "The input body must contain at minimum a `name` property",
];

pub const SCHEMA_ENTITY_CREATE_SPEC: CommandSpec = CommandSpec {
    name: "schema.entity-create",
    summary: "Create a new custom entity type",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity definition JSON",
    output: "json",
    examples: SCHEMA_ENTITY_CREATE_EXAMPLES,
    notes: SCHEMA_ENTITY_CREATE_NOTES,
};

const SCHEMA_ENTITY_REVIVE_EXAMPLES: &[&str] = &[
    "fpt schema entity-revive CustomEntity01 --site ... --auth-mode script --script-name ... --script-key ...",
];

const SCHEMA_ENTITY_REVIVE_NOTES: &[&str] = &[
    "Revives a previously retired entity type via POST /api/{ver}/schema/{entity_type}?revive=true",
    "Requires admin-level credentials",
    "The entity type must have been previously deleted (retired) and not yet purged",
];

pub const SCHEMA_ENTITY_REVIVE_SPEC: CommandSpec = CommandSpec {
    name: "schema.entity-revive",
    summary: "Revive a previously retired entity type",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity name",
    output: "json",
    examples: SCHEMA_ENTITY_REVIVE_EXAMPLES,
    notes: SCHEMA_ENTITY_REVIVE_NOTES,
};

const SCHEMA_PERMISSION_GROUPS_EXAMPLES: &[&str] = &[
    "fpt schema permission-groups --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt schema permission-groups --input '{\"permission_rule_set_entity_type\":\"Project\"}' --site ...",
];

const SCHEMA_PERMISSION_GROUPS_NOTES: &[&str] = &[
    "Lists permission groups via GET /api/{ver}/schema/permission_groups",
    "Optional --input accepts query parameters such as permission_rule_set_entity_type",
];

pub const SCHEMA_PERMISSION_GROUPS_SPEC: CommandSpec = CommandSpec {
    name: "schema.permission-groups",
    summary: "List permission groups",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "optional query parameters JSON",
    output: "json",
    examples: SCHEMA_PERMISSION_GROUPS_EXAMPLES,
    notes: SCHEMA_PERMISSION_GROUPS_NOTES,
};

const SCHEMA_PERMISSION_GROUP_ENTITY_EXAMPLES: &[&str] = &[
    "fpt schema permission-group-entities 'Admin' shots --site ... --auth-mode script --script-name ... --script-key ...",
];

const SCHEMA_PERMISSION_GROUP_ENTITY_NOTES: &[&str] = &[
    "Reads entity-level permissions via GET /api/{ver}/schema/permission_groups/{code}/entity_types/{entity}",
    "Optional --input accepts query parameters such as permission_rule_set_entity_type",
];

pub const SCHEMA_PERMISSION_GROUP_ENTITY_PERMISSIONS_SPEC: CommandSpec = CommandSpec {
    name: "schema.permission-group-entity-permissions",
    summary: "Read entity-level permissions for a permission group",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "permission group code + entity name + optional query parameters JSON",
    output: "json",
    examples: SCHEMA_PERMISSION_GROUP_ENTITY_EXAMPLES,
    notes: SCHEMA_PERMISSION_GROUP_ENTITY_NOTES,
};

const SCHEMA_PERMISSION_GROUP_FIELD_EXAMPLES: &[&str] = &[
    "fpt schema permission-group-fields 'Admin' shots --site ... --auth-mode script --script-name ... --script-key ...",
];

const SCHEMA_PERMISSION_GROUP_FIELD_NOTES: &[&str] = &[
    "Reads field-level permissions via GET /api/{ver}/schema/permission_groups/{code}/entity_types/{entity}/fields",
    "Optional --input accepts query parameters such as permission_rule_set_entity_type",
];

pub const SCHEMA_PERMISSION_GROUP_FIELD_PERMISSIONS_SPEC: CommandSpec = CommandSpec {
    name: "schema.permission-group-field-permissions",
    summary: "Read field-level permissions for a permission group",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "permission group code + entity name + optional query parameters JSON",
    output: "json",
    examples: SCHEMA_PERMISSION_GROUP_FIELD_EXAMPLES,
    notes: SCHEMA_PERMISSION_GROUP_FIELD_NOTES,
};
