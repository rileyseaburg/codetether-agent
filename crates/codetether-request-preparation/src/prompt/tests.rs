use super::system_prompt_for;

#[test]
fn qwen4_prompt_stays_compact_instead_of_inlining_agents_md() {
    let dir = std::env::temp_dir().join(format!(
        "codetether-qwen4-prompt-test-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(dir.join("AGENTS.md"), "rule\n".repeat(8_000)).expect("write");

    let prompt = system_prompt_for("qwen4", true, &[], &dir, true);
    std::fs::write(dir.join("AGENTS.override.md"), "override").unwrap();
    let nested = dir.join("src");
    std::fs::create_dir_all(&nested).unwrap();
    let scoped = system_prompt_for("qwen4", true, &[], &nested, true);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(scoped.contains("AGENTS.override.md"));
    assert!(!scoped.contains(&dir.join("AGENTS.md").display().to_string()));
    assert!(
        prompt.len() <= 260,
        "qwen4 prompt should stay compact for fast local prefill, got {} bytes",
        prompt.len()
    );
    assert!(prompt.contains("AGENTS.md"));
    assert!(!prompt.contains("Validation evidence rules:"));
}

#[test]
fn qwen4_aliases_keep_instruction_discovery_bounded_in_deep_workspaces() {
    let dir = std::env::temp_dir().join(format!("qwen4-deep-{}", std::process::id()));
    let mut cwd = dir.clone();
    for _ in 0..8 {
        cwd.push("nested-workspace");
        std::fs::create_dir_all(&cwd).unwrap();
        std::fs::write(cwd.join("AGENTS.override.md"), "private rules").unwrap();
    }
    for provider in [
        "qwen4",
        "qwen4-local",
        "qwen4_local",
        "local-qwen4",
        "local_qwen4",
    ] {
        let prompt = system_prompt_for(provider, true, &[], &cwd, true);
        assert!(prompt.len() <= 260, "{provider}: {} bytes", prompt.len());
        assert!(prompt.contains("AGENTS.override.md"));
        assert!(prompt.contains("AGENTS.md"));
        assert!(!prompt.contains("private rules"));
    }
    std::fs::remove_dir_all(dir).unwrap();
}
