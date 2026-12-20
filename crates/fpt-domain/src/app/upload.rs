use fpt_core::Result;
use serde_json::Value;

use crate::config::{ConnectionOverrides, ConnectionSettings};
use crate::transport::{ShotgridTransport, UploadUrlRequest};

use super::App;

impl<T> App<T>
where
    T: ShotgridTransport,
{
    pub async fn upload_url(
        &self,
        overrides: ConnectionOverrides,
        request: UploadUrlRequest<'_>,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport.upload_url(&config, request).await
    }

    pub async fn download_url(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        field_name: &str,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .download_url(&config, entity, id, field_name)
            .await
    }

    pub async fn thumbnail_url(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport.thumbnail_url(&config, entity, id).await
    }

    pub async fn filmstrip_thumbnail(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .filmstrip_thumbnail(&config, entity, id)
            .await
    }

    pub async fn thumbnail_upload(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        body: Value,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .thumbnail_upload(&config, entity, id, &body)
            .await
    }

    /// Get a record-level upload URL (`GET /entity/{entity}/{id}/_upload`).
    pub async fn record_upload_url(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        file_name: &str,
        multipart: bool,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .record_upload_url(&config, entity, id, file_name, multipart)
            .await
    }

    /// Complete a record-level upload (`POST /entity/{entity}/{id}/_upload`).
    pub async fn record_upload_complete(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        body: Value,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .record_upload_complete(&config, entity, id, &body)
            .await
    }

    /// Request the next record-level multipart upload URL.
    pub async fn record_upload_multipart(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        params: Vec<(String, String)>,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .record_upload_multipart(&config, entity, id, &params)
            .await
    }

    /// Abort a record-level multipart upload.
    pub async fn record_upload_abort(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        body: Value,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .record_upload_abort(&config, entity, id, &body)
            .await
    }

    /// Get a field-level upload URL (`GET /entity/{entity}/{id}/{field_name}/_upload`).
    pub async fn field_upload_url(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        field_name: &str,
        file_name: &str,
        multipart: bool,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .field_upload_url(&config, entity, id, field_name, file_name, multipart)
            .await
    }

    /// Complete a field-level upload.
    pub async fn field_upload_complete(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        field_name: &str,
        file_name: &str,
        body: Value,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .field_upload_complete(&config, entity, id, field_name, file_name, &body)
            .await
    }

    /// Request the next field-level multipart upload URL.
    pub async fn field_upload_multipart(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        field_name: &str,
        params: Vec<(String, String)>,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .field_upload_multipart(&config, entity, id, field_name, &params)
            .await
    }

    /// Abort a field-level multipart upload.
    pub async fn field_upload_abort(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        field_name: &str,
        body: Value,
    ) -> Result<Value> {
        let config = ConnectionSettings::resolve(overrides)?;
        self.transport
            .field_upload_abort(&config, entity, id, field_name, &body)
            .await
    }
}
