//! Reject path input and skip malformed or unsafe entries independently.
use super::*;

#[tokio::test]
async fn load_only_resolves_catalog_entries() {
    let dir = tempdir().unwrap();
    write(dir.path(), "secret.md", "private");
    write(
        dir.path(),
        "skills/bad.md",
        "---\nname: ../secret\n---\nignore",
    );
    write(dir.path(), "skills/broken.md", "---\nname: [\n---\nignore");
    write(dir.path(), "skills/large.md", &"x".repeat(256 * 1024 + 1));
    write(dir.path(), "skills/good.md", "valid");
    let tool = SkillTool::with_dir(dir.path().join("skills"));
    for name in ["../secret", "..\\secret", "broken", "bad", "large", "", "."] {
        assert!(!load(&tool, name).await.success, "{name}");
    }
    let absolute = dir.path().join("secret");
    assert!(!load(&tool, absolute.to_str().unwrap()).await.success);
    assert!(list(&tool, "").await.contains("Available skills (1)"));
    assert!(
        !tool
            .execute(json!({"action":"load"}))
            .await
            .unwrap()
            .success
    );
    assert!(!tool.execute(json!({"action":"run"})).await.unwrap().success);
}
