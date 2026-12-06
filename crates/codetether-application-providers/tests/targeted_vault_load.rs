//! Verify targeted single-provider Vault loading and non-blocking Bedrock refresh.
use axum::{Json, Router, http::StatusCode, routing::any};
use codetether_application_providers::{Application, ProviderRegistry};
use codetether_bedrock_auth::AwsCredentials;
use codetether_provider_core::Provider;
use codetether_secrets::login;
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::sync::{Notify, OnceCell};

static LIST_CALLS: AtomicUsize = AtomicUsize::new(0);
static UNSLOTH_CALLS: AtomicUsize = AtomicUsize::new(0);
static OPENAI_CALLS: AtomicUsize = AtomicUsize::new(0);
static BEDROCK_REFRESH_STARTED: AtomicUsize = AtomicUsize::new(0);
static BEDROCK_REFRESH_ENTERED: OnceCell<Arc<Notify>> = OnceCell::const_new();
static BEDROCK_REFRESH_GATE: OnceCell<Arc<Notify>> = OnceCell::const_new();

struct BlockingBedrockFactory;
impl codetether_provider_factory::Host for BlockingBedrockFactory {
    async fn ensure_bedrock_fresh() {
        BEDROCK_REFRESH_STARTED.fetch_add(1, Ordering::SeqCst);
        if let Some(entered) = BEDROCK_REFRESH_ENTERED.get() {
            entered.notify_one();
        }
        if let Some(notify) = BEDROCK_REFRESH_GATE.get() {
            notify.notified().await;
        }
    }
    fn bedrock_with_credentials(_: AwsCredentials, _: String) -> anyhow::Result<Arc<dyn Provider>> {
        unreachable!()
    }
    fn bedrock_with_region(key: String, region: String) -> anyhow::Result<Arc<dyn Provider>> {
        Ok(Arc::new(
            codetether_provider_bedrock::provider::BedrockProvider::with_region(key, region)?,
        ))
    }
    fn local_cuda_new(_: String) -> anyhow::Result<Arc<dyn Provider>> {
        unreachable!()
    }
    fn local_cuda_with_paths(
        _: String,
        _: String,
        _: Option<String>,
        _: Option<String>,
    ) -> anyhow::Result<Arc<dyn Provider>> {
        unreachable!()
    }
    fn copilot_new(_: String) -> anyhow::Result<Arc<dyn Provider>> {
        unreachable!()
    }
    fn copilot_with_base_url(_: String, _: String, _: &str) -> anyhow::Result<Arc<dyn Provider>> {
        unreachable!()
    }
    fn copilot_enterprise(_: String, _: String) -> anyhow::Result<Arc<dyn Provider>> {
        unreachable!()
    }
}

struct TestApp;
impl Application for TestApp {
    type Factory = BlockingBedrockFactory;
    fn cache() -> &'static OnceCell<Arc<ProviderRegistry<Self>>> {
        static CACHE: OnceCell<Arc<ProviderRegistry<TestApp>>> = OnceCell::const_new();
        &CACHE
    }
}

fn reply(status: StatusCode, mut body: Value) -> (StatusCode, Json<Value>) {
    body["lease_id"] = json!("");
    body["lease_duration"] = json!(0);
    body["renewable"] = json!(false);
    body["request_id"] = json!("targeted-fixture");
    (status, Json(body))
}

async fn start_mock_vault() -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new()
        .route(
            "/v1/secret/metadata/codetether/providers",
            any(|| async {
                LIST_CALLS.fetch_add(1, Ordering::SeqCst);
                reply(
                    StatusCode::OK,
                    json!({"data":{"keys":["unsloth","openai","bedrock"]}}),
                )
            }),
        )
        .route(
            "/v1/secret/data/codetether/providers/unsloth",
            any(|| async {
                UNSLOTH_CALLS.fetch_add(1, Ordering::SeqCst);
                reply(
                    StatusCode::OK,
                    json!({"data":{"data":{"api_key":"u-key","base_url":"http://127.0.0.1:9999/v1"},"metadata":{
                        "created_time":"2026-01-01T00:00:00Z","deletion_time":"","destroyed":false,"version":1
                    }}}),
                )
            }),
        )
        .route(
            "/v1/secret/data/codetether/providers/openai",
            any(|| async {
                OPENAI_CALLS.fetch_add(1, Ordering::SeqCst);
                reply(
                    StatusCode::OK,
                    json!({"data":{"data":{"api_key":"o-key"},"metadata":{
                        "created_time":"2026-01-01T00:00:00Z","deletion_time":"","destroyed":false,"version":1
                    }}}),
                )
            }),
        )
        .route(
            "/v1/secret/data/codetether/providers/bedrock",
            any(|| async {
                reply(
                    StatusCode::OK,
                    json!({"data":{"data":{"api_key":"b-key","region":"us-east-1"},"metadata":{
                        "created_time":"2026-01-01T00:00:00Z","deletion_time":"","destroyed":false,"version":1
                    }}}),
                )
            }),
        );
    let task = tokio::spawn(async { axum::serve(listener, app).await.unwrap() });
    (address, task)
}

async fn run_scenario() {
    let entered = Arc::new(Notify::new());
    let _ = BEDROCK_REFRESH_ENTERED.set(Arc::clone(&entered));
    let _ = BEDROCK_REFRESH_GATE.set(Arc::new(Notify::new()));
    let (address, server) = start_mock_vault().await;
    let mut profile = login::Profile::without_token(address);
    profile.token = Some("fixture-token".into());
    login::save(&profile).unwrap();

    // 1. Targeted single-provider load: 0 LIST calls, 0 reads of other providers,
    //    0 Bedrock refreshes, and does not poison the global cache.
    let targeted = ProviderRegistry::<TestApp>::shared_from_vault_for_model(Some(
        "unsloth/unsloth/Qwen4-35B-A3B-GGUF",
    ))
    .await
    .unwrap();
    assert_eq!(targeted.list(), vec!["unsloth"]);
    assert_eq!(LIST_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(UNSLOTH_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(OPENAI_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(BEDROCK_REFRESH_STARTED.load(Ordering::SeqCst), 0);
    assert!(TestApp::cache().get().is_none());

    // 2. Full Vault load still populates all providers and MUST NOT block on
    //    ensure_bedrock_fresh (which stays parked on BEDROCK_REFRESH_GATE).
    let full = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        ProviderRegistry::<TestApp>::shared_from_vault(),
    )
    .await
    .expect("full Vault load must not block on Bedrock SSO refresh")
    .unwrap();
    assert!(full.get("unsloth").is_some());
    assert!(full.get("openai").is_some());
    assert!(full.get("bedrock").is_some());
    assert_eq!(LIST_CALLS.load(Ordering::SeqCst), 1);

    // Background refresh was spawned asynchronously.
    tokio::time::timeout(std::time::Duration::from_secs(2), entered.notified())
        .await
        .expect("background Bedrock refresh should start asynchronously");
    assert_eq!(BEDROCK_REFRESH_STARTED.load(Ordering::SeqCst), 1);
    if let Some(notify) = BEDROCK_REFRESH_GATE.get() {
        notify.notify_waiters();
    }

    // 3. Once warm, shared_from_vault_for_model reuses the cached registry with 0 extra Vault calls.
    let cached = ProviderRegistry::<TestApp>::shared_from_vault_for_model(Some("unsloth/qwen4"))
        .await
        .unwrap();
    assert!(Arc::ptr_eq(&full, &cached));
    assert_eq!(LIST_CALLS.load(Ordering::SeqCst), 1);

    server.abort();
}

#[test]
fn targeted_vault_load_skips_enumeration_and_bedrock_refresh_is_non_blocking() {
    if std::env::var_os("CODETETHER_TEST_TARGETED_VAULT_LOAD").is_some() {
        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(run_scenario());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "targeted_vault_load_skips_enumeration_and_bedrock_refresh_is_non_blocking",
            "--nocapture",
        ])
        .env("CODETETHER_TEST_TARGETED_VAULT_LOAD", "1")
        .env("CODETETHER_VAULT_CONFIG_DIR", dir.path())
        .env("CODETETHER_DISABLE_ENV_FALLBACK", "1");
    for (key, _) in std::env::vars_os() {
        if key.to_str().is_some_and(|key| {
            key.starts_with("VAULT_")
                || key.starts_with("SPIFFE_")
                || key == "CODETETHER_VAULT_SOURCE"
        }) {
            command.env_remove(key);
        }
    }
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
