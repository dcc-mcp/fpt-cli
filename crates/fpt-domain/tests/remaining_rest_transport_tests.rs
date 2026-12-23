use fpt_domain::transport::{RestTransport, ShotgridTransport};
use fpt_domain::{ConnectionSettings, Credentials};
use httpmock::Mock;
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

fn mock_auth(server: &MockServer) -> Mock<'_> {
    server.mock(|when, then| {
        when.method(POST)
            .path("/api/v1.1/auth/access_token")
            .body_includes("grant_type=client_credentials");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"access_token": "token-123", "expires_in": 3600}));
    })
}

fn json_response() -> serde_json::Value {
    json!({"data": {"ok": true}})
}

#[tokio::test]
async fn identity_scopes_hits_identity_scopes_endpoint() {
    let server = MockServer::start();
    let auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/identity/scopes")
            .header("authorization", "Bearer token-123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });

    let response = RestTransport::default()
        .identity_scopes(&script_config(&server))
        .await
        .expect("identity scopes succeeds");
    assert_eq!(response["data"]["ok"], true);
    mock.assert_calls(1);
    assert_eq!(auth.calls(), 1);
}

#[tokio::test]
async fn license_uses_license_info_path() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/license_info")
            .header("authorization", "Bearer token-123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });

    RestTransport::default()
        .license(&script_config(&server))
        .await
        .expect("license succeeds");
    mock.assert_calls(1);
}

#[tokio::test]
async fn entity_field_read_hits_field_path() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/entity/assets/42/sg_uploaded_movie")
            .header("authorization", "Bearer token-123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });

    RestTransport::default()
        .entity_field_read(&script_config(&server), "Asset", 42, "sg_uploaded_movie")
        .await
        .expect("field read succeeds");
    mock.assert_calls(1);
}

#[tokio::test]
async fn custom_entity_configuration_uses_spec_paths() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let read = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/preferences/custom_entity/CustomEntity01/configuration");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let configure = server.mock(|when, then| {
        when.method(PUT)
            .path("/api/v1.1/preferences/custom_entity/CustomEntity01/configuration")
            .json_body(json!({"name": "Assets"}));
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let activate = server.mock(|when, then| {
        when.method(PUT)
            .path("/api/v1.1/preferences/custom_entity/CustomEntity01/activation")
            .json_body(json!({"enabled": true}));
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let transport = RestTransport::default();
    let config = script_config(&server);

    transport
        .preferences_custom_entity_config_read(&config, "CustomEntity01")
        .await
        .expect("config read succeeds");
    transport
        .preferences_custom_entity_configure(&config, "CustomEntity01", &json!({"name": "Assets"}))
        .await
        .expect("configure succeeds");
    transport
        .preferences_custom_entity_activate(&config, "CustomEntity01", &json!({"enabled": true}))
        .await
        .expect("activate succeeds");

    read.assert_calls(1);
    configure.assert_calls(1);
    activate.assert_calls(1);
}

#[tokio::test]
async fn record_upload_family_uses_expected_methods_and_paths() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let url = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/entity/shots/42/_upload")
            .query_param("filename", "movie.mp4")
            .query_param("multipart_upload", "false");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let complete = server.mock(|when, then| {
        when.method(POST)
            .path("/api/v1.1/entity/shots/42/_upload")
            .json_body(json!({"key": "value"}));
        then.status(201)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let multipart = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/entity/shots/42/_upload/multipart")
            .query_param("part_number", "2");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let abort = server.mock(|when, then| {
        when.method(POST)
            .path("/api/v1.1/entity/shots/42/_upload/multipart_abort")
            .json_body(json!({"upload_id": "abc"}));
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let transport = RestTransport::default();
    let config = script_config(&server);

    transport
        .record_upload_url(&config, "Shot", 42, "movie.mp4", false)
        .await
        .expect("record upload url succeeds");
    transport
        .record_upload_complete(&config, "Shot", 42, &json!({"key": "value"}))
        .await
        .expect("record upload complete succeeds");
    transport
        .record_upload_multipart(
            &config,
            "Shot",
            42,
            &[("part_number".to_string(), "2".to_string())],
        )
        .await
        .expect("record multipart succeeds");
    transport
        .record_upload_abort(&config, "Shot", 42, &json!({"upload_id": "abc"}))
        .await
        .expect("record abort succeeds");

    url.assert_calls(1);
    complete.assert_calls(1);
    multipart.assert_calls(1);
    abort.assert_calls(1);
}

#[tokio::test]
async fn field_upload_family_uses_expected_methods_and_paths() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let url = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/entity/assets/7/sg_uploaded_movie/_upload")
            .query_param("filename", "clip.mov")
            .query_param("multipart_upload", "false");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let complete = server.mock(|when, then| {
        when.method(POST)
            .path("/api/v1.1/entity/assets/7/sg_uploaded_movie/_upload")
            .query_param("filename", "clip.mov")
            .json_body(json!({"key": "value"}));
        then.status(201)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let multipart = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/entity/assets/7/sg_uploaded_movie/_upload/multipart")
            .query_param("upload_id", "abc");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let abort = server.mock(|when, then| {
        when.method(POST)
            .path("/api/v1.1/entity/assets/7/sg_uploaded_movie/_upload/multipart_abort")
            .json_body(json!({"upload_id": "abc"}));
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });
    let transport = RestTransport::default();
    let config = script_config(&server);

    transport
        .field_upload_url(&config, "Asset", 7, "sg_uploaded_movie", "clip.mov", false)
        .await
        .expect("field upload url succeeds");
    transport
        .field_upload_complete(
            &config,
            "Asset",
            7,
            "sg_uploaded_movie",
            "clip.mov",
            &json!({"key": "value"}),
        )
        .await
        .expect("field upload complete succeeds");
    transport
        .field_upload_multipart(
            &config,
            "Asset",
            7,
            "sg_uploaded_movie",
            &[("upload_id".to_string(), "abc".to_string())],
        )
        .await
        .expect("field multipart succeeds");
    transport
        .field_upload_abort(
            &config,
            "Asset",
            7,
            "sg_uploaded_movie",
            &json!({"upload_id": "abc"}),
        )
        .await
        .expect("field abort succeeds");

    url.assert_calls(1);
    complete.assert_calls(1);
    multipart.assert_calls(1);
    abort.assert_calls(1);
}

#[tokio::test]
async fn schedule_work_day_rules_set_uses_spec_put_path() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let body = json!({
        "date": "2026-04-01",
        "working": false,
        "user_id": 5,
        "description": "Studio holiday"
    });
    let mock = server.mock(|when, then| {
        when.method(PUT)
            .path("/api/v1.1/schedule/work_day_rules")
            .header("authorization", "Bearer token-123")
            .json_body(body.clone());
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json_response());
    });

    let response = RestTransport::default()
        .schedule_work_day_rules_set(&script_config(&server), &body)
        .await
        .expect("schedule work day rules set succeeds");
    assert_eq!(response["data"]["ok"], true);
    mock.assert_calls(1);
}
