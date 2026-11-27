//! OAuth and Code Assist loopback routes for the connected account journey.
use axum::{
    Json,
    body::to_bytes,
    extract::{Request, State},
};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
pub(super) type Requests = Arc<Mutex<Vec<String>>>;

pub(super) async fn handle(State(seen): State<Requests>, request: Request) -> Json<Value> {
    let path = request.uri().path().to_owned();
    let bearer = request.headers().get("authorization").cloned();
    let bytes = to_bytes(request.into_body(), 1024 * 1024).await.unwrap();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    seen.lock().unwrap().push(format!("{path} {body}"));
    let response = match path.as_str() {
        "/token" => {
            assert!(body.contains("client_id=vault-client"));
            assert!(body.contains("client_secret=vault-secret"));
            if body.contains("grant_type=authorization_code") {
                assert!(body.contains("code_verifier=verifier"));
                json!({"access_token":"expired", "refresh_token":"grant", "expires_in":0})
            } else {
                assert!(body.contains("grant_type=refresh_token"));
                assert!(body.contains("refresh_token=grant"));
                json!({"access_token":"fresh", "expires_in":3600})
            }
        }
        "/v1internal:loadCodeAssist" => {
            assert_eq!(bearer.unwrap(), "Bearer fresh");
            json!({"currentTier":{"id":"free-tier"},"cloudaicompanionProject":"project"})
        }
        "/v1internal:generateContent" => {
            assert_eq!(bearer.unwrap(), "Bearer fresh");
            json!({"response":{"candidates":[{"content":{"parts":[{"text":"journey ok"}]},"finishReason":"STOP"}]}})
        }
        _ => panic!("unexpected fixture request: {path}"),
    };
    Json(response)
}
