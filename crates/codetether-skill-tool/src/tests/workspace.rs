//! Workspace lookup follows Git boundaries even with worktree .git files.
use super::*;

#[tokio::test]
async fn nearest_scope_wins_then_provider_order_then_inheritance() {
    let dir = tempdir().unwrap();
    let repo = dir.path().join("repo");
    write(dir.path(), ".github/skills/ct-outer.md", "outside");
    write(&repo, ".git", "gitdir: elsewhere");
    write(&repo, ".github/skills/ct-check/SKILL.md", "copilot");
    write(&repo, ".claude/skills/ct-check/SKILL.md", "claude");
    write(&repo, "sub/.agents/skills/ct-check/SKILL.md", "nearest");
    let top = SkillTool::for_workspace(&repo);
    let sub = SkillTool::for_workspace(&repo.join("sub"));
    assert!(load(&top, "ct-check").await.output.ends_with("copilot"));
    assert!(load(&sub, "ct-check").await.output.ends_with("nearest"));
    assert!(!load(&sub, "ct-outer").await.success);
    write(&repo, ".codetether/skills/ct-check.md", "native");
    assert!(load(&top, "ct-check").await.output.ends_with("native"));
    write(&repo, ".gemini/skills/ct-inherit.md", "inherited");
    assert!(load(&sub, "ct-inherit").await.output.ends_with("inherited"));
}

#[tokio::test]
async fn supports_provider_roots_without_git_or_process_cwd_changes() {
    let dir = tempdir().unwrap();
    let workspace = dir.path().join("nested");
    write(dir.path(), ".github/skills/ct-parent.md", "outside");
    let providers = [
        "github", "copilot", "agents", "claude", "codex", "cursor", "gemini", "kiro", "opencode",
        "windsurf",
    ];
    for provider in providers {
        write(
            &workspace,
            &format!(".{provider}/skills/ct-test-{provider}/SKILL.md"),
            "valid",
        );
    }
    let tool = SkillTool::for_workspace(&workspace);
    let skills = list(&tool, "ct-test-").await;
    for provider in providers {
        assert!(skills.contains(&format!("ct-test-{provider}")));
    }
    assert!(!load(&tool, "ct-parent").await.success);
}
