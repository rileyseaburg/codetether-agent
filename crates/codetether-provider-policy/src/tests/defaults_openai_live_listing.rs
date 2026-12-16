//! Session default for the regular `openai` provider once its API listed models.
//!
//! The listing memory is process-wide, so each scenario runs in a child
//! process spawned from this test binary.

use crate::default_model_for_provider;

const CHILD: &str = "CODETETHER_DEFAULTS_OPENAI_LISTING_CHILD";
const TEST: &str = "tests::defaults_openai_live_listing::live_listing_decides_the_openai_default";

#[test]
fn live_listing_decides_the_openai_default() {
    let Ok(mode) = std::env::var(CHILD) else {
        for (mode, expected) in [("with", "gpt-6.3-astra"), ("without", "gpt-4o")] {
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
    if mode == "with" {
        let listed = ["text-embedding-3-small", "gpt-6.3-astra", "gpt-4o"];
        let listed = listed.iter().map(|id| id.to_string()).collect();
        codetether_provider_core::openai_model_catalog::store(listed);
    }
    let default = default_model_for_provider("openai");
    println!("default={default}");
}
