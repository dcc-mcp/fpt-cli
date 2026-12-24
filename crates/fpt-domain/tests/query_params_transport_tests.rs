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

#[tokio::test]
async fn schema_entities_forwards_project_id_query_param() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/schema")
            .query_param("project_id", "123")
            .header("authorization", "Bearer token-123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"data": ["Asset", "Shot"]}));
    });

    let response = RestTransport::default()
        .schema_entities(
            &script_config(&server),
            &[("project_id".to_string(), "123".to_string())],
        )
        .await
        .expect("schema entities succeeds");
    assert_eq!(response["data"][0], "Asset");
    mock.assert_calls(1);
}

#[tokio::test]
async fn schema_fields_forwards_project_id_query_param() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/schema/Shot/fields")
            .query_param("project_id", "123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"entity": "Shot", "fields": ["code"]}));
    });

    let response = RestTransport::default()
        .schema_fields(
            &script_config(&server),
            "Shot",
            &[("project_id".to_string(), "123".to_string())],
        )
        .await
        .expect("schema fields succeeds");
    assert_eq!(response["entity"], "Shot");
    mock.assert_calls(1);
}

#[tokio::test]
async fn schema_entity_read_forwards_project_id_query_param() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/schema/Shot")
            .query_param("project_id", "123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"entity": "Shot"}));
    });

    let response = RestTransport::default()
        .schema_entity_read(
            &script_config(&server),
            "Shot",
            &[("project_id".to_string(), "123".to_string())],
        )
        .await
        .expect("schema entity read succeeds");
    assert_eq!(response["entity"], "Shot");
    mock.assert_calls(1);
}

#[tokio::test]
async fn schema_field_read_forwards_project_id_query_param() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/schema/Shot/fields/code")
            .query_param("project_id", "123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"data_type": "text"}));
    });

    let response = RestTransport::default()
        .schema_field_read(
            &script_config(&server),
            "Shot",
            "code",
            &[("project_id".to_string(), "123".to_string())],
        )
        .await
        .expect("schema field read succeeds");
    assert_eq!(response["data_type"], "text");
    mock.assert_calls(1);
}

#[tokio::test]
async fn preferences_get_forwards_prefs_query_param() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/preferences")
            .query_param("prefs", "project_name,*");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"project_name": "Demo"}));
    });

    let response = RestTransport::default()
        .preferences_get(
            &script_config(&server),
            &[("prefs".to_string(), "project_name,*".to_string())],
        )
        .await
        .expect("preferences get succeeds");
    assert_eq!(response["project_name"], "Demo");
    mock.assert_calls(1);
}

#[tokio::test]
async fn entity_field_download_returns_base64_envelope_for_alt_original() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/entity/assets/42/sg_uploaded_movie")
            .query_param("alt", "original")
            .header("authorization", "Bearer token-123");
        then.status(200)
            .header("content-type", "image/png")
            .body(vec![0x00, 0x01, 0xff]);
    });

    let response = RestTransport::default()
        .entity_field_download(
            &script_config(&server),
            "Asset",
            42,
            "sg_uploaded_movie",
            "original",
            None,
        )
        .await
        .expect("field download succeeds");
    assert_eq!(response["content_type"], "image/png");
    assert_eq!(response["size"], 3);
    assert_eq!(response["data_base64"], "AAH/");
    mock.assert_calls(1);
}

#[tokio::test]
async fn entity_field_download_sends_range_header_for_alt_thumbnail() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/entity/assets/42/sg_uploaded_movie")
            .query_param("alt", "thumbnail")
            .header("range", "bytes=0-2");
        then.status(206)
            .header("content-type", "image/jpeg")
            .body("abc");
    });

    let response = RestTransport::default()
        .entity_field_download(
            &script_config(&server),
            "Asset",
            42,
            "sg_uploaded_movie",
            "thumbnail",
            Some("bytes=0-2"),
        )
        .await
        .expect("thumbnail range download succeeds");
    assert_eq!(response["content_type"], "image/jpeg");
    assert_eq!(response["size"], 3);
    assert_eq!(response["data_base64"], "YWJj");
    mock.assert_calls(1);
}

#[tokio::test]
async fn entity_field_download_propagates_error_status() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/entity/assets/42/sg_uploaded_movie")
            .query_param("alt", "original");
        then.status(404)
            .header("content-type", "application/json")
            .json_body(json!({"errors": ["file not found"]}));
    });

    let error = RestTransport::default()
        .entity_field_download(
            &script_config(&server),
            "Asset",
            42,
            "sg_uploaded_movie",
            "original",
            None,
        )
        .await
        .expect_err("missing file returns an error");
    assert!(error.to_string().contains("404"));
    mock.assert_calls(1);
}
