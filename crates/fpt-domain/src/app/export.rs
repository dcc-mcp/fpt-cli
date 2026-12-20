use fpt_core::Result;
use serde_json::Value;

use crate::config::{ConnectionOverrides, ConnectionSettings};
use crate::transport::ShotgridTransport;

use super::App;

impl<T> App<T>
where
    T: ShotgridTransport,
{
    pub async fn export_page(
        &self,
        overrides: ConnectionOverrides,
        page_id: u64,
        format: &str,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .export_page(&config, page_id, format)
            .await
    }

    pub async fn export_page_layout(
        &self,
        overrides: ConnectionOverrides,
        page_id: u64,
        layout_name: &str,
        format: &str,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .export_page_layout(&config, page_id, layout_name, format)
            .await
    }
}
