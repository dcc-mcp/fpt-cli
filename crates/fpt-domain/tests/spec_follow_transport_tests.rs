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
async fn user_follow_entities_posts_to_human_user_follow_path() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(POST)
            .path("/api/v1.1/entity/human_users/456/follow")
            .header("authorization", "Bearer token-123")
            .json_body(json!({"entities": [{"type": "Shots", "id": 123}]}));
        then.status(204);
    });

    let response = RestTransport::default()
        .user_follow_entities(
            &script_config(&server),
            456,
            &json!({"entities": [{"type": "Shots", "id": 123}]}),
        )
        .await
        .expect("follow-entities succeeds");

    assert_eq!(response["ok"], true);
    assert_eq!(response["status"], 204);
    mock.assert_calls(1);
}

#[tokio::test]
async fn entity_unfollow_user_puts_to_unfollow_path() {
    let server = MockServer::start();
    let _auth = mock_auth(&server);
    let mock = server.mock(|when, then| {
        when.method(PUT)
            .path("/api/v1.1/entity/shots/123/unfollow")
            .header("authorization", "Bearer token-123")
            .json_body(json!({"user_id": 456}));
        then.status(204);
    });

    let response = RestTransport::default()
        .entity_unfollow_user(
            &script_config(&server),
            "shots",
            123,
            &json!({"user_id": 456}),
        )
        .await
        .expect("unfollow-user succeeds");

    assert_eq!(response["ok"], true);
    assert_eq!(response["status"], 204);
    mock.assert_calls(1);
}
