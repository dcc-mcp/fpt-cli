use fpt_core::{AppError, Result};
use serde_json::Value;

use crate::config::{ConnectionOverrides, ConnectionSettings};
use crate::transport::ShotgridTransport;

use super::App;

fn validate_entity_type(entity_type: &str) -> Result<()> {
    if entity_type.trim().is_empty() {
        return Err(AppError::invalid_input("entity_type must not be empty")
            .with_operation("validate_custom_entity_type")
            .with_invalid_field("entity_type")
            .with_hint("Provide a custom entity type name, for example `CustomEntity01`."));
    }
    if entity_type.contains('/') || entity_type.contains('?') || entity_type.contains('#') {
        return Err(AppError::invalid_input(format!(
            "entity_type `{entity_type}` must not contain path or query delimiters"
        ))
        .with_operation("validate_custom_entity_type")
        .with_invalid_field("entity_type"));
    }
    Ok(())
}

impl<T> App<T>
where
    T: ShotgridTransport,
{
    /// Read the configuration of a custom entity type.
    pub async fn preferences_custom_entity_config(
        &self,
        overrides: ConnectionOverrides,
        entity_type: &str,
    ) -> Result<Value> {
        validate_entity_type(entity_type)?;
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .preferences_custom_entity_config_read(&config, entity_type)
            .await
    }

    /// Update the configuration of a custom entity type.
    pub async fn preferences_custom_entity_configure(
        &self,
        overrides: ConnectionOverrides,
        entity_type: &str,
        body: Value,
    ) -> Result<Value> {
        validate_entity_type(entity_type)?;
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .preferences_custom_entity_configure(&config, entity_type, &body)
            .await
    }

    /// Enable or disable a custom entity type.
    pub async fn preferences_custom_entity_activate(
        &self,
        overrides: ConnectionOverrides,
        entity_type: &str,
        body: Value,
    ) -> Result<Value> {
        validate_entity_type(entity_type)?;
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .preferences_custom_entity_activate(&config, entity_type, &body)
            .await
    }
}
