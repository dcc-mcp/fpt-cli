use fpt_core::{AppError, Result};
use serde_json::Value;

use crate::config::{ConnectionOverrides, ConnectionSettings};
use crate::transport::ShotgridTransport;

use super::App;
use super::query_helpers::build_query_params;

impl<T> App<T>
where
    T: ShotgridTransport,
{
    pub async fn schedule_work_day_rules(
        &self,
        overrides: ConnectionOverrides,
        input: Option<Value>,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        let params = build_query_params(input)?;
        self.transport
            .schedule_work_day_rules(&config, &params)
            .await
    }

    pub async fn schedule_work_day_rules_update(
        &self,
        overrides: ConnectionOverrides,
        rule_id: u64,
        body: Value,
    ) -> Result<Value> {
        validate_work_day_rule_body(&body, "schedule_work_day_rules_update")?;
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .schedule_work_day_rules_update(&config, rule_id, &body)
            .await
    }

    pub async fn schedule_work_day_rules_set(
        &self,
        overrides: ConnectionOverrides,
        body: Value,
    ) -> Result<Value> {
        validate_schedule_work_day_rules_set_body(&body)?;
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .schedule_work_day_rules_set(&config, &body)
            .await
    }

    pub async fn schedule_work_day_rules_create(
        &self,
        overrides: ConnectionOverrides,
        body: Value,
    ) -> Result<Value> {
        validate_work_day_rule_body(&body, "schedule_work_day_rules_create")?;
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .schedule_work_day_rules_create(&config, &body)
            .await
    }

    pub async fn schedule_work_day_rules_read(
        &self,
        overrides: ConnectionOverrides,
        rule_id: u64,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .schedule_work_day_rules_read(&config, rule_id)
            .await
    }

    pub async fn schedule_work_day_rules_delete(
        &self,
        overrides: ConnectionOverrides,
        rule_id: u64,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .schedule_work_day_rules_delete(&config, rule_id)
            .await
    }
}

fn validate_schedule_work_day_rules_set_body(body: &Value) -> Result<()> {
    let operation = "schedule_work_day_rules_set";
    let object = body.as_object().ok_or_else(|| {
        AppError::invalid_input("work day rule body must be a JSON object")
            .with_operation(operation)
            .with_expected_shape(
                "a JSON object with `date` (YYYY-MM-DD string) and `working` (boolean)",
            )
    })?;

    let date = object.get("date").filter(|value| value.is_string());
    let working = object.get("working").filter(|value| value.is_boolean());
    match (date, working) {
        (Some(_), Some(_)) => Ok(()),
        _ => {
            let mut missing = Vec::new();
            if date.is_none() {
                missing.push("date");
            }
            if working.is_none() {
                missing.push("working");
            }
            Err(AppError::invalid_input(
                "work day rule body is missing required fields",
            )
            .with_operation(operation)
            .with_missing_fields(missing)
            .with_expected_shape(
                "a JSON object with `date` (YYYY-MM-DD string) and `working` (boolean), plus optional `user_id`, `project_id`, `recalculate_field`, and `description`",
            ))
        }
    }
}

fn validate_work_day_rule_body(body: &Value, operation: &str) -> Result<()> {
    body.as_object()
        .ok_or_else(|| {
            AppError::invalid_input("work day rule body must be a JSON object")
                .with_operation(operation)
                .with_expected_shape(
                    "a JSON object containing work day rule fields such as `date`, `description`, or `is_working`",
                )
        })
        .map(|_| ())
}
