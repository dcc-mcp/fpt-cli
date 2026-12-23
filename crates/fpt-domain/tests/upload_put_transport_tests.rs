use fpt_domain::transport::{RestTransport, ShotgridTransport};
use fpt_domain::{ConnectionSettings, Credentials};
use httpmock::prelude::*;
use serde_json::json;

fn script_config(server: &MockServer) -> ConnectionSettings {
    ConnectionSettings {
        site: server.base_url(),
        credentials: Credentials::Script {
            script_name: "openclaw".to_string(),
            script_key: "secret-key".to_string(),
        },
        api_version: "v1.1".to_string(),
    }
}

#[tokio::test]
async fn record_upload_put_sends_raw_bytes_to_presigned_url() {
    let server = MockServer::start();
    let upload_response = json!({
        "data": {"upload_id": "upload-123", "original_filename": "movie.mp4"},
        "links": {"complete_upload": "/api/v1.1/entity/shots/42/_upload"}
    });
    let mock = server.mock(|when, then| {
        when.method(PUT)
            .path("/api/v1.1/entity/shots/42/_upload")
            .query_param("filename", "movie.mp4")
            .query_param("signature", "signed-token")
            .query_param("user_id", "1")
            .query_param("user_type", "HumanUser")
            .query_param("expiration", "1893456000")
            .header("content-type", "application/octet-stream")
            .body("binary-file-bytes");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(upload_response.clone());
    });

    let upload_url = format!(
        "{}/api/v1.1/entity/shots/42/_upload?filename=movie.mp4&signature=signed-token&user_id=1&user_type=HumanUser&expiration=1893456000",
        server.base_url()
    );
    let response = RestTransport::default()
        .record_upload_put(
            &script_config(&server),
            &upload_url,
            b"binary-file-bytes".to_vec(),
            None,
        )
        .await
        .expect("record_upload_put succeeds");

    assert_eq!(response, upload_response);
    mock.assert_calls(1);
}

#[tokio::test]
async fn field_upload_put_sends_raw_bytes_with_custom_content_type() {
    let server = MockServer::start();
    let upload_response = json!({
        "data": {"upload_id": "upload-456", "original_filename": "clip.mov"}
    });
    let mock = server.mock(|when, then| {
        when.method(PUT)
            .path("/api/v1.1/entity/versions/77/sg_uploaded_movie/_upload")
            .query_param("filename", "clip.mov")
            .query_param("signature", "signed-token")
            .header("content-type", "video/quicktime")
            .body("mov-bytes");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(upload_response.clone());
    });

    let upload_url = format!(
        "{}/api/v1.1/entity/versions/77/sg_uploaded_movie/_upload?filename=clip.mov&signature=signed-token",
        server.base_url()
    );
    let response = RestTransport::default()
        .field_upload_put(
            &script_config(&server),
            &upload_url,
            b"mov-bytes".to_vec(),
            Some("video/quicktime"),
        )
        .await
        .expect("field_upload_put succeeds");

    assert_eq!(response, upload_response);
    mock.assert_calls(1);
}

#[tokio::test]
async fn presigned_upload_put_accepts_relative_upload_url() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(PUT)
            .path("/api/v1.1/entity/shots/42/_upload")
            .query_param("signature", "signed-token")
            .body("relative-bytes");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"data": {"upload_id": "upload-789"}}));
    });

    let response = RestTransport::default()
        .record_upload_put(
            &script_config(&server),
            "/api/v1.1/entity/shots/42/_upload?signature=signed-token",
            b"relative-bytes".to_vec(),
            None,
        )
        .await
        .expect("relative presigned URL resolves against site");

    assert_eq!(response["data"]["upload_id"], "upload-789");
    mock.assert_calls(1);
}

#[tokio::test]
async fn presigned_upload_put_rejects_unsupported_scheme() {
    let server = MockServer::start();
    let error = RestTransport::default()
        .record_upload_put(
            &script_config(&server),
            "ftp://example.test/upload?signature=signed-token",
            b"bytes".to_vec(),
            None,
        )
        .await
        .expect_err("non-http scheme must be rejected");

    assert!(
        error
            .to_string()
            .contains("unsupported pre-signed upload URL scheme")
    );
}

#[tokio::test]
async fn presigned_upload_put_propagates_storage_error() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(PUT)
            .path("/api/v1.1/entity/shots/42/_upload")
            .query_param("signature", "expired");
        then.status(403)
            .header("content-type", "application/json")
            .json_body(json!({"errors": ["signature expired"]}));
    });

    let upload_url = format!(
        "{}/api/v1.1/entity/shots/42/_upload?signature=expired",
        server.base_url()
    );
    let error = RestTransport::default()
        .field_upload_put(
            &script_config(&server),
            &upload_url,
            b"bytes".to_vec(),
            None,
        )
        .await
        .expect_err("storage error must propagate");

    assert!(error.to_string().contains("403"));
    mock.assert_calls(1);
}
