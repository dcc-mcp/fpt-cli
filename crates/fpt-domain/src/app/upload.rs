use std::path::Path;

use fpt_core::{AppError, Result};
use serde_json::{Value, json};

use crate::config::{ConnectionOverrides, ConnectionSettings};
use crate::transport::{ShotgridTransport, UploadUrlRequest};

use super::App;

/// Read a local upload file and derive the filename sent to ShotGrid.
fn read_upload_file(file_path: &str) -> Result<(String, Vec<u8>)> {
    let path = Path::new(file_path);
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            AppError::invalid_input(format!(
                "could not determine the upload file name from `{file_path}`"
            ))
            .with_invalid_field("file")
        })?
        .to_string();
    let bytes = std::fs::read(path).map_err(|error| {
        AppError::invalid_input(format!("could not read upload file `{file_path}`: {error}"))
            .with_invalid_field("file")
    })?;
    Ok((file_name, bytes))
}

/// Extract `links.upload` from a `GET .../_upload` response.
fn presigned_upload_url(upload_info_response: &Value) -> Result<String> {
    upload_info_response
        .pointer("/links/upload")
        .and_then(Value::as_str)
        .filter(|url| !url.trim().is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            AppError::api("ShotGrid upload URL response did not include `links.upload`")
                .with_expected_shape("a JSON object with a non-empty `links.upload` string")
                .with_detail("response_body", upload_info_response.clone())
        })
}

/// Build the `POST .../_upload` completion body from the URL and PUT responses.
fn upload_completion_body(
    upload_info_response: &Value,
    put_response: &Value,
    display_name: Option<&str>,
) -> Value {
    let mut info = upload_info_response
        .pointer("/data")
        .filter(|value| value.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    // For `sg` storage, `upload_id` is only assigned after the binary PUT.
    if let Some(upload_id) = put_response
        .pointer("/data/upload_id")
        .and_then(Value::as_str)
        && (info.get("upload_id").is_none() || info["upload_id"].is_null())
    {
        info["upload_id"] = json!(upload_id);
    }
    let mut upload_data = json!({});
    if let Some(display_name) = display_name {
        upload_data["display_name"] = json!(display_name);
    }
    json!({
        "upload_info": info,
        "upload_data": upload_data,
    })
}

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

    /// Upload a local file to a record via the full presigned flow:
    /// `GET .../ _upload` -> `PUT` bytes -> `POST .../_upload` completion.
    pub async fn record_upload_file(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        file_path: &str,
        display_name: Option<&str>,
    ) -> Result<Value> {
        let (file_name, bytes) = read_upload_file(file_path)?;
        let config = ConnectionSettings::resolve(overrides)?;
        let url_response = self
            .transport
            .record_upload_url(&config, entity, id, &file_name, false)
            .await?;
        let upload_url = presigned_upload_url(&url_response)?;
        let put_response = self
            .transport
            .record_upload_put(&config, &upload_url, bytes, None)
            .await?;
        let body = upload_completion_body(&url_response, &put_response, display_name);
        self.transport
            .record_upload_complete(&config, entity, id, &body)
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

    /// Upload a local file to a field via the full presigned flow:
    /// `GET .../ {field}/_upload` -> `PUT` bytes -> `POST .../ {field}/_upload`.
    pub async fn field_upload_file(
        &self,
        overrides: ConnectionOverrides,
        entity: &str,
        id: u64,
        field_name: &str,
        file_path: &str,
        display_name: Option<&str>,
    ) -> Result<Value> {
        let (file_name, bytes) = read_upload_file(file_path)?;
        let config = ConnectionSettings::resolve(overrides)?;
        let url_response = self
            .transport
            .field_upload_url(&config, entity, id, field_name, &file_name, false)
            .await?;
        let upload_url = presigned_upload_url(&url_response)?;
        let put_response = self
            .transport
            .field_upload_put(&config, &upload_url, bytes, None)
            .await?;
        let body = upload_completion_body(&url_response, &put_response, display_name);
        self.transport
            .field_upload_complete(&config, entity, id, field_name, &file_name, &body)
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
