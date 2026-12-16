//! Exercise real home lookup without mutating the test process environment.
use super::*;
use std::{env, process::Command};

#[tokio::test]
async fn personal_and_custom_provider_locations() {
    if let Some(home) = env::var_os("CT_TEST_SKILLS_HOME") {
        let tool = SkillTool::for_workspace(&Path::new(&home).join("work"));
        let all = list(&tool, "ct-home-").await;
        assert!(all.contains("Available skills (9)"), "{all}");
        let project = load(&tool, "ct-home-1").await;
        assert!(project.output.ends_with("project"));
        assert!(load(&tool, "ct-home-0").await.output.ends_with("personal"));
        return;
    }
    let home = tempdir().unwrap();
    let roots = [
        ".copilot/skills",
        ".agents/skills",
        ".codetether/skills",
        "config/opencode/skills",
        "custom-claude/skills",
        "custom-codex/skills",
        "work/extras",
        "work/shared",
        "work/third",
    ];
    for (index, root) in roots.iter().enumerate() {
        let file = format!("{root}/ct-home-{index}/SKILL.md");
        write(home.path(), &file, "personal");
    }
    write(home.path(), ".agents/skills/ct-home-0.md", "shared");
    write(home.path(), "work/.github/skills/ct-home-1.md", "project");
    let status = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::personal::personal_and_custom_provider_locations",
        ])
        .env("CT_TEST_SKILLS_HOME", home.path())
        .env("HOME", home.path())
        .env("CODEX_HOME", home.path().join("custom-codex"))
        .env("CLAUDE_CONFIG_DIR", home.path().join("custom-claude"))
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env_remove("COPILOT_HOME")
        .env("COPILOT_SKILLS_DIRS", "extras, , shared")
        .env("CODETETHER_SKILLS_DIRS", "third")
        .status()
        .unwrap();
    assert!(status.success());
}
