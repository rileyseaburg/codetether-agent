//! Prevent repository symlinks from redirecting skill reads.
use super::*;
#[tokio::test]
async fn project_cannot_redirect_discovery_through_symlinks() {
    use std::os::unix::fs::symlink;
    let dir = tempdir().unwrap();
    let project = dir.path().join("repo");
    write(
        dir.path(),
        "outside/skills/ct-link-escape/SKILL.md",
        "secret",
    );
    let outside = dir.path().join("outside");
    let skills = project.join(".agents/skills");
    fs::create_dir_all(&skills).unwrap();
    symlink(&outside, project.join(".github")).unwrap();
    symlink(
        outside.join("skills/ct-link-escape"),
        skills.join("ct-link-dir"),
    )
    .unwrap();
    symlink(
        outside.join("skills/ct-link-escape/SKILL.md"),
        skills.join("ct-link-file.md"),
    )
    .unwrap();
    let tool = SkillTool::for_workspace(&project);
    assert!(list(&tool, "ct-link-").await.contains("No matching"));
}
