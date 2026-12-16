//! Session default for openai-codex once a live Codex catalog exists.
//!
//! The discovery cache is process-wide, so each scenario runs in a child
//! process spawned from this test binary.

use crate::default_model_for_provider;

const CHILD: &str = "CODETETHER_DEFAULTS_CODEX_LIVE_CATALOG_CHILD";
const TEST: &str =
    "tests::defaults_codex_live_catalog::live_catalog_decides_the_openai_codex_default";

fn store_catalog(body: &str) {
    use codetether_provider_core::codex::model_discovery::{parse_models, store};
    store(parse_models(body.as_bytes()).expect("catalog fixture parses"));
}

#[test]
fn live_catalog_decides_the_openai_codex_default() {
    let Ok(mode) = std::env::var(CHILD) else {
        for (mode, expected) in [("with", "gpt-6.3-astra"), ("without", "gpt-5.5")] {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", TEST, "--nocapture"])
                .env(CHILD, mode)
                .output()
                .expect("child test process starts");
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success(), "{mode} child failed:\n{stdout}");
            assert!(
                stdout.contains(&format!("default={expected}")),
                "{mode}: {stdout}"
            );
        }
        return;
    };
    let listed = match mode.as_str() {
        "with" => {
            r#"{"models":[{"slug":"gpt-6-astra","visibility":"list"},
            {"slug":"gpt-6.3-astra","visibility":"list"}]}"#
        }
        _ => {
            r#"{"models":[{"slug":"gpt-6-astra","visibility":"list"},
            {"slug":"gpt-5.5","visibility":"list"}]}"#
        }
    };
    store_catalog(listed);
    let default = default_model_for_provider("openai-codex");
    println!("default={default}");
}
