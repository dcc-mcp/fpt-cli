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
async fn schema_permission_groups_hits_spec_path_with_query_param() {
    let server = MockServer::start();
    let auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/schema/permission_groups")
            .query_param("permission_rule_set_entity_type", "Project")
            .header("authorization", "Bearer token-123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"data": [{"code": "Admin"}]}));
    });

    let response = RestTransport::default()
        .schema_permission_groups(
            &script_config(&server),
            &[(
                "permission_rule_set_entity_type".to_string(),
                "Project".to_string(),
            )],
        )
        .await
        .expect("permission groups succeeds");

    assert_eq!(response["data"][0]["code"], "Admin");
    mock.assert_calls(1);
    assert_eq!(auth.calls(), 1);
}

#[tokio::test]
async fn schema_permission_group_entity_permissions_hits_spec_path() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/schema/permission_groups/Admin/entity_types/shots")
            .header("authorization", "Bearer token-123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"data": {"create": true}}));
    });

    let response = RestTransport::default()
        .schema_permission_group_entity_permissions(&script_config(&server), "Admin", "shots", &[])
        .await
        .expect("entity permissions succeeds");

    assert_eq!(response["data"]["create"], true);
    mock.assert_calls(1);
}

#[tokio::test]
async fn schema_permission_group_field_permissions_hits_spec_path() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1.1/schema/permission_groups/Admin/entity_types/shots/fields")
            .header("authorization", "Bearer token-123");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({"data": {"code": {"read": true}}}));
    });

    let response = RestTransport::default()
        .schema_permission_group_field_permissions(&script_config(&server), "Admin", "shots", &[])
        .await
        .expect("field permissions succeeds");

    assert_eq!(response["data"]["code"]["read"], true);
    mock.assert_calls(1);
}
