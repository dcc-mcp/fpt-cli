use fpt_core::{CommandSpec, RiskLevel};

const PREFERENCES_GET_EXAMPLES: &[&str] = &[
    "fpt preferences get --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt preferences get --input '{\"prefs\":\"project_name,*\"}' --site ...",
];

const PREFERENCES_GET_NOTES: &[&str] = &[
    "Uses the REST endpoint GET /preferences",
    "Returns site-level ShotGrid preferences and configuration",
    "Read-only; optional --input accepts query parameters such as prefs",
    "prefs is a comma-separated list of preference names; `*` returns all preferences",
];

pub const PREFERENCES_GET_SPEC: CommandSpec = CommandSpec {
    name: "preferences.get",
    summary: "Read site-level ShotGrid preferences",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "optional query parameters JSON",
    output: "json preferences object",
    examples: PREFERENCES_GET_EXAMPLES,
    notes: PREFERENCES_GET_NOTES,
};

const PREFERENCES_UPDATE_EXAMPLES: &[&str] = &[
    "fpt preferences update --input '{\"name\":\"value\"}' --site ... --auth-mode script --script-name ... --script-key ...",
];

const PREFERENCES_UPDATE_NOTES: &[&str] = &[
    "Uses the REST endpoint PUT /preferences/update",
    "Updates site-level ShotGrid preferences",
    "Input must be a JSON object with preference key-value pairs",
];

pub const PREFERENCES_UPDATE_SPEC: CommandSpec = CommandSpec {
    name: "preferences.update",
    summary: "Update site-level ShotGrid preferences",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "JSON object with preference key-value pairs",
    output: "json preferences object",
    examples: PREFERENCES_UPDATE_EXAMPLES,
    notes: PREFERENCES_UPDATE_NOTES,
};

const PREFERENCES_CUSTOM_ENTITY_EXAMPLES: &[&str] = &[
    "fpt preferences custom-entity --input '{\"entity_type\":\"CustomEntity01\"}' --site ... --auth-mode script --script-name ... --script-key ...",
];

const PREFERENCES_CUSTOM_ENTITY_NOTES: &[&str] = &[
    "Uses the REST endpoint POST /preferences/custom_entity",
    "Enables a custom entity type on the ShotGrid site",
    "Input must be a JSON object containing the `entity_type` to enable",
];

pub const PREFERENCES_CUSTOM_ENTITY_SPEC: CommandSpec = CommandSpec {
    name: "preferences.custom-entity",
    summary: "Enable a custom entity type on the ShotGrid site",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "JSON object with entity_type",
    output: "json",
    examples: PREFERENCES_CUSTOM_ENTITY_EXAMPLES,
    notes: PREFERENCES_CUSTOM_ENTITY_NOTES,
};

const CUSTOM_ENTITY_CONFIG_EXAMPLES: &[&str] = &[
    "fpt preferences custom-entity-config CustomEntity01 --site ... --auth-mode script --script-name ... --script-key ...",
];

const CUSTOM_ENTITY_CONFIG_NOTES: &[&str] = &[
    "Uses GET /preferences/custom_entity/{entity_type}/configuration",
    "Returns the current configuration for the custom entity type",
];

pub const PREFERENCES_CUSTOM_ENTITY_CONFIG_SPEC: CommandSpec = CommandSpec {
    name: "preferences.custom-entity-config",
    summary: "Read a custom entity type configuration",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity_type",
    output: "json configuration",
    examples: CUSTOM_ENTITY_CONFIG_EXAMPLES,
    notes: CUSTOM_ENTITY_CONFIG_NOTES,
};

const CUSTOM_ENTITY_CONFIGURE_EXAMPLES: &[&str] = &[
    "fpt preferences custom-entity-configure CustomEntity01 --input '{\"name\":\"Assets\"}' --site ...",
];

const CUSTOM_ENTITY_CONFIGURE_NOTES: &[&str] = &[
    "Uses PUT /preferences/custom_entity/{entity_type}/configuration",
    "The custom entity must be enabled before it can be configured",
];

pub const PREFERENCES_CUSTOM_ENTITY_CONFIGURE_SPEC: CommandSpec = CommandSpec {
    name: "preferences.custom-entity-configure",
    summary: "Update a custom entity type configuration",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity_type + JSON configuration body",
    output: "json",
    examples: CUSTOM_ENTITY_CONFIGURE_EXAMPLES,
    notes: CUSTOM_ENTITY_CONFIGURE_NOTES,
};

const CUSTOM_ENTITY_ACTIVATE_EXAMPLES: &[&str] = &[
    "fpt preferences custom-entity-activate CustomEntity01 --input '{\"enabled\":true}' --site ...",
];

const CUSTOM_ENTITY_ACTIVATE_NOTES: &[&str] = &[
    "Uses PUT /preferences/custom_entity/{entity_type}/activation",
    "The input body must contain a boolean `enabled` field",
];

pub const PREFERENCES_CUSTOM_ENTITY_ACTIVATE_SPEC: CommandSpec = CommandSpec {
    name: "preferences.custom-entity-activate",
    summary: "Enable or disable a custom entity type",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity_type + JSON body with enabled flag",
    output: "json",
    examples: CUSTOM_ENTITY_ACTIVATE_EXAMPLES,
    notes: CUSTOM_ENTITY_ACTIVATE_NOTES,
};
