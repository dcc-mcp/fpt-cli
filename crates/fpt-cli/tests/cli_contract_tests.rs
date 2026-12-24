use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn capabilities_uses_json_as_default_output() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"name\":\"fpt\""));
}

#[test]
fn capabilities_still_supports_explicit_toon_output() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "toon"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("name: fpt"));
}

#[test]
fn capabilities_outputs_entity_update_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"entity.update\""));
}

#[test]
fn capabilities_lists_user_password_auth_mode() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("\"user_password\"")
            .and(predicate::str::contains("\"FPT_USERNAME\""))
            .and(predicate::str::contains("\"FPT_SESSION_TOKEN\"")),
    );
}

#[test]
fn inspect_command_shows_dry_run_support() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "entity.update", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"supports_dry_run\":true"));
}

#[test]
fn inspect_auth_test_mentions_session_token_mode() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "auth.test", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("session-token"));
}

#[test]
fn inspect_auth_login_mentions_secure_profiles() {
    let mut command = Command::cargo_bin("fpt").expect("fpt binary");
    command.args(["inspect", "command", "auth.login", "--output", "json"]);
    command
        .assert()
        .success()
        .stdout(predicate::str::contains("system_keyring"))
        .stdout(predicate::str::contains(
            "operating system credential store",
        ));
}

#[test]
fn inspect_entity_find_mentions_structured_search() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "entity.find", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("filter-dsl")
            .and(predicate::str::contains("structured `search` object"))
            .and(predicate::str::contains("additional_filter_presets")),
    );
}

#[test]
fn inspect_entity_find_one_is_registered() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "entity.find-one", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("first matching record or null")
            .and(predicate::str::contains("same as entity.find")),
    );
}

#[test]
fn inspect_entity_summarize_is_registered() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "entity.summarize", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("ShotGrid summary operators")
            .and(predicate::str::contains("summary_fields"))
            .and(predicate::str::contains("summarize")),
    );
}

#[test]
fn entity_update_dry_run_outputs_rest_request_plan() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "entity",
        "update",
        "Task",
        "42",
        "--input",
        "{\"data\":{\"type\":\"Task\",\"id\":42}}",
        "--dry-run",
        "--output",
        "json",
    ]);

    command.assert().success().stdout(
        predicate::str::contains("\"dry_run\":true")
            .and(predicate::str::contains("/api/v1.1/entity/tasks/42")),
    );
}

#[test]
fn work_schedule_read_requires_input_json() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["work-schedule", "read", "--output", "json"]);

    command.assert().failure().stderr(predicate::str::contains(
        "required arguments were not provided",
    ));
}

#[test]
fn delete_without_yes_is_blocked() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["entity", "delete", "Task", "42", "--output", "json"]);

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("POLICY_BLOCKED"));
}

// --- #49: capabilities version must match the CLI binary version ---

#[test]
fn capabilities_version_matches_cli_version() {
    let expected_version = env!("CARGO_PKG_VERSION");
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "\"version\":\"{expected_version}\""
        )));
}

// --- #48: config clear must not panic ---

#[test]
fn config_clear_all_does_not_panic() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["config", "clear", "--all", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"command\":\"config.clear\""));
}

#[test]
fn config_clear_fields_does_not_panic() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "config",
        "clear",
        "--fields",
        "site,auth-mode",
        "--output",
        "json",
    ]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"command\":\"config.clear\""));
}

#[test]
fn config_clear_all_recovers_from_invalid_config_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let config_path = temp_dir.path().join("config.json");
    std::fs::write(&config_path, "{ not valid json").expect("write invalid config");

    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command
        .env("FPT_CONFIG_PATH", &config_path)
        .args(["config", "clear", "--all", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"command\":\"config.clear\""));
}

#[test]
fn config_clear_no_args_returns_error() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["config", "clear", "--output", "json"]);

    command.assert().failure().stderr(
        predicate::str::contains("INVALID_INPUT")
            .and(predicate::str::contains("--all"))
            .and(predicate::str::contains("--fields")),
    );
}

#[test]
fn config_clear_invalid_field_returns_error() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "config",
        "clear",
        "--fields",
        "nonexistent",
        "--output",
        "json",
    ]);

    command.assert().failure().stderr(
        predicate::str::contains("INVALID_INPUT")
            .and(predicate::str::contains("unknown field name")),
    );
}

// --- config get / config path tests ---

#[test]
fn config_get_outputs_config_command_tag() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["config", "get", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"command\":\"config.get\""));
}

#[test]
fn config_path_outputs_config_path_command_tag() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["config", "path", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("\"command\":\"config.path\"")
            .and(predicate::str::contains("\"path\":")),
    );
}

// --- config set tests ---

#[test]
fn config_set_no_args_returns_error() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["config", "set", "--output", "json"]);

    command.assert().failure().stderr(
        predicate::str::contains("INVALID_INPUT").and(predicate::str::contains("config set")),
    );
}

#[test]
fn config_set_with_site_succeeds() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "config",
        "set",
        "--site",
        "https://test.shotgrid.autodesk.com",
        "--output",
        "json",
    ]);

    command.assert().success().stdout(
        predicate::str::contains("\"command\":\"config.set\"")
            .and(predicate::str::contains("test.shotgrid.autodesk.com")),
    );
}

// --- entity create dry-run ---

#[test]
fn entity_create_dry_run_outputs_rest_request_plan() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "entity",
        "create",
        "Shot",
        "--input",
        "{\"data\":{\"type\":\"Shot\",\"attributes\":{\"code\":\"test\"}}}",
        "--dry-run",
        "--output",
        "json",
    ]);

    command.assert().success().stdout(
        predicate::str::contains("\"dry_run\":true")
            .and(predicate::str::contains("/api/v1.1/entity/shots")),
    );
}

// --- entity delete dry-run ---

#[test]
fn entity_delete_dry_run_outputs_rest_request_plan() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "entity",
        "delete",
        "Task",
        "42",
        "--dry-run",
        "--output",
        "json",
    ]);

    command.assert().success().stdout(
        predicate::str::contains("\"dry_run\":true")
            .and(predicate::str::contains("/api/v1.1/entity/tasks/42"))
            .and(predicate::str::contains("DELETE")),
    );
}

// --- entity revive dry-run ---

#[test]
fn entity_revive_dry_run_outputs_rpc_request_plan() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "entity",
        "revive",
        "Shot",
        "860",
        "--dry-run",
        "--output",
        "json",
    ]);

    command.assert().success().stdout(
        predicate::str::contains("\"dry_run\":true").and(predicate::str::contains("revive")),
    );
}

// --- inspect registered command validation ---

#[test]
fn inspect_hierarchy_search_is_registered() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "hierarchy.search", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("hierarchy"));
}

#[test]
fn inspect_entity_text_search_is_registered() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "inspect",
        "command",
        "entity.text-search",
        "--output",
        "json",
    ]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("text"));
}

#[test]
fn inspect_unknown_command_returns_error() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "inspect",
        "command",
        "nonexistent.command",
        "--output",
        "json",
    ]);

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("UNSUPPORTED_CAPABILITY"));
}

#[test]
fn capabilities_outputs_hierarchy_expand_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"hierarchy.expand\""));
}

#[test]
fn capabilities_outputs_schedule_work_day_rules_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"schedule.work-day-rules\""));
}

#[test]
fn capabilities_outputs_license_get_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"license.get\""));
}

#[test]
fn capabilities_outputs_preferences_custom_entity_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"preferences.custom-entity\""));
}

#[test]
fn inspect_hierarchy_expand_command() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "hierarchy.expand", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"hierarchy.expand\""));
}

#[test]
fn inspect_license_get_command() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "license.get", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"license.get\""));
}

#[test]
fn capabilities_outputs_webhook_commands_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"webhook.hooks-list\""))
        .stdout(predicate::str::contains("\"webhook.delivery-redeliver\""));
}

#[test]
fn capabilities_outputs_subscription_commands_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"subscription.user-list\""))
        .stdout(predicate::str::contains("\"subscription.user-assign\""));
}

#[test]
fn inspect_webhook_hook_delete_command() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "inspect",
        "command",
        "webhook.hook-delete",
        "--output",
        "json",
    ]);

    command
        .assert()
        .success()
        .stdout(
            predicate::str::contains("\"webhook.hook-delete\"").and(predicate::str::contains(
                "Deletes a webhook via DELETE /api/",
            )),
        );
}

#[test]
fn inspect_subscription_user_assign_command() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "inspect",
        "command",
        "subscription.user-assign",
        "--output",
        "json",
    ]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"subscription.user-assign\""));
}

#[test]
fn webhook_help_lists_the_new_subcommands() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["webhook", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("hooks-list"))
        .stdout(predicate::str::contains("delivery-redeliver"));
}

#[test]
fn webhook_hook_read_rejects_empty_hook_id() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.env("FPT_SITE", "https://example.shotgrid.autodesk.com");
    command.env("FPT_AUTH_MODE", "script");
    command.env("FPT_SCRIPT_NAME", "openclaw");
    command.env("FPT_SCRIPT_KEY", "secret-key");
    command.args(["webhook", "hook-read", "   ", "--output", "json"]);

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("INVALID_INPUT"));
}

#[test]
fn capabilities_outputs_export_and_transcode_contracts() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"export.page\""))
        .stdout(predicate::str::contains("\"export.page-layout\""))
        .stdout(predicate::str::contains("\"transcode.metadata\""));
}

#[test]
fn export_help_lists_page_subcommands() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["export", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("page-layout"))
        .stdout(predicate::str::contains("page"));
}

#[test]
fn transcode_help_lists_metadata_subcommand() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["transcode", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("metadata"));
}

#[test]
fn transcode_metadata_rejects_missing_input() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.env("FPT_SITE", "https://example.shotgrid.autodesk.com");
    command.env("FPT_AUTH_MODE", "script");
    command.env("FPT_SCRIPT_NAME", "openclaw");
    command.env("FPT_SCRIPT_KEY", "secret-key");
    command.args(["transcode", "metadata", "--record-id", "777"]);

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn capabilities_exposes_newly_integrated_rest_commands() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("\"identity.scopes\"")
            .and(predicate::str::contains("\"entity.field-read\""))
            .and(predicate::str::contains("\"upload.record-url\""))
            .and(predicate::str::contains("\"upload.field-url\""))
            .and(predicate::str::contains("\"upload.field-abort\""))
            .and(predicate::str::contains(
                "\"preferences.custom-entity-config\"",
            ))
            .and(predicate::str::contains(
                "\"preferences.custom-entity-activate\"",
            )),
    );
}

#[test]
fn inspect_identity_scopes_contract_is_available() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "command", "identity.scopes", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"identity.scopes\""));
}

#[test]
fn upload_multipart_commands_are_registered() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["inspect", "list", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("upload.record-multipart")
            .and(predicate::str::contains("upload.field-multipart"))
            .and(predicate::str::contains(
                "preferences.custom-entity-configure",
            )),
    );
}

#[test]
fn upload_field_url_contract_is_registered() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["upload", "field-url", "--help"]);

    command.assert().success().stdout(
        predicate::str::contains("field-url")
            .and(predicate::str::contains("multipart"))
            .and(predicate::str::contains("FILE_NAME")),
    );
}

#[test]
fn upload_file_commands_are_registered() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("\"upload.record-file\"")
            .and(predicate::str::contains("\"upload.field-file\"")),
    );
}

#[test]
fn upload_record_file_help_exposes_file_option() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["upload", "record-file", "--help"]);

    command.assert().success().stdout(
        predicate::str::contains("record-file")
            .and(predicate::str::contains("--file"))
            .and(predicate::str::contains("--display-name")),
    );
}

#[test]
fn upload_field_file_help_exposes_file_option() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["upload", "field-file", "--help"]);

    command.assert().success().stdout(
        predicate::str::contains("field-file")
            .and(predicate::str::contains("--file"))
            .and(predicate::str::contains("--display-name")),
    );
}

#[test]
fn upload_record_file_requires_file_option() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.env("FPT_SITE", "https://example.shotgrid.autodesk.com");
    command.env("FPT_AUTH_MODE", "script");
    command.env("FPT_SCRIPT_NAME", "openclaw");
    command.env("FPT_SCRIPT_KEY", "secret-key");
    command.args(["upload", "record-file", "Shot", "123"]);

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("--file"));
}

#[test]
fn capabilities_lists_permission_group_commands() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("\"schema.permission-groups\"")
            .and(predicate::str::contains(
                "\"schema.permission-group-entity-permissions\"",
            ))
            .and(predicate::str::contains(
                "\"schema.permission-group-field-permissions\"",
            )),
    );
}

#[test]
fn inspect_permission_groups_exposes_query_parameter_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "inspect",
        "command",
        "schema.permission-groups",
        "--output",
        "json",
    ]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("permission_rule_set_entity_type"));
}

#[test]
fn schema_help_lists_permission_group_subcommands() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["schema", "--help"]);

    command.assert().success().stdout(
        predicate::str::contains("permission-groups")
            .and(predicate::str::contains("permission-group-entities"))
            .and(predicate::str::contains("permission-group-fields")),
    );
}

#[test]
fn capabilities_lists_spec_follow_commands() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command.assert().success().stdout(
        predicate::str::contains("\"followers.follow-entities\"")
            .and(predicate::str::contains("\"followers.unfollow-user\"")),
    );
}

#[test]
fn followers_help_lists_spec_follow_subcommands() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["followers", "--help"]);

    command.assert().success().stdout(
        predicate::str::contains("follow-entities").and(predicate::str::contains("unfollow-user")),
    );
}

#[test]
fn followers_follow_entities_rejects_missing_input() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.env("FPT_SITE", "https://example.shotgrid.autodesk.com");
    command.env("FPT_AUTH_MODE", "script");
    command.env("FPT_SCRIPT_NAME", "openclaw");
    command.env("FPT_SCRIPT_KEY", "secret-key");
    command.args(["followers", "follow-entities", "456"]);

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn capabilities_lists_schedule_work_day_rules_set() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"schedule.work-day-rules-set\""));
}

#[test]
fn schedule_help_lists_work_day_rules_set_subcommand() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["schedule", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("work-day-rules-set"));
}

#[test]
fn inspect_schedule_work_day_rules_set_exposes_spec_put_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "inspect",
        "command",
        "schedule.work-day-rules-set",
        "--output",
        "json",
    ]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("PUT schedule/work_day_rules"));
}

#[test]
fn schedule_work_day_rules_set_rejects_missing_input() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.env("FPT_SITE", "https://example.shotgrid.autodesk.com");
    command.env("FPT_AUTH_MODE", "script");
    command.env("FPT_SCRIPT_NAME", "openclaw");
    command.env("FPT_SCRIPT_KEY", "secret-key");
    command.args(["schedule", "work-day-rules-set"]);

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn capabilities_lists_entity_field_download() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["capabilities", "--output", "json"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"entity.field-download\""));
}

#[test]
fn entity_help_lists_field_download_subcommand() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["entity", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("field-download"));
}

#[test]
fn inspect_entity_field_download_exposes_alt_contract() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args([
        "inspect",
        "command",
        "entity.field-download",
        "--output",
        "json",
    ]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("?alt={original|thumbnail}"));
}

#[test]
fn entity_field_download_rejects_invalid_alt() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.env("FPT_SITE", "https://example.shotgrid.autodesk.com");
    command.env("FPT_AUTH_MODE", "script");
    command.env("FPT_SCRIPT_NAME", "openclaw");
    command.env("FPT_SCRIPT_KEY", "secret-key");
    command.args([
        "entity",
        "field-download",
        "Asset",
        "7",
        "sg_uploaded_movie",
        "--alt",
        "full",
    ]);

    command.assert().failure().stderr(predicate::str::contains(
        "`alt` must be either `original` or `thumbnail`",
    ));
}

#[test]
fn schema_entities_help_lists_input_option() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["schema", "entities", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("--input").and(predicate::str::contains("project_id")));
}

#[test]
fn schema_fields_help_lists_input_option() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["schema", "fields", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("--input"));
}

#[test]
fn schema_entity_read_help_lists_input_option() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["schema", "entity-read", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("--input"));
}

#[test]
fn schema_field_read_help_lists_input_option() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["schema", "field-read", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("--input"));
}

#[test]
fn preferences_get_help_lists_input_option() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.args(["preferences", "get", "--help"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("--input").and(predicate::str::contains("prefs")));
}

#[test]
fn schema_entities_rejects_invalid_input_json() {
    let mut command = Command::cargo_bin("fpt").expect("binary exists");
    command.env("FPT_SITE", "https://example.shotgrid.autodesk.com");
    command.env("FPT_AUTH_MODE", "script");
    command.env("FPT_SCRIPT_NAME", "openclaw");
    command.env("FPT_SCRIPT_KEY", "secret-key");
    command.args(["schema", "entities", "--input", "{not-json"]);

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("JSON"));
}
