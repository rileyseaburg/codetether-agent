//! Metadata discovery is bounded and leaves instruction bodies out of prompts.
use super::*;

#[tokio::test]
async fn nested_packages_and_flat_files_are_deduplicated() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    write(root, "review.md", "losing flat skill");
    write(root, "review/SKILL.md", "winning directory skill");
    write(root, "review/references/notes.md", "supporting file");
    write(root, ".system/tools/lint/SKILL.md", "nested skill");
    write(root, "plain.md", "plain skill");
    let tool = SkillTool::with_dir(root.into());
    let all = list(&tool, "").await;
    assert!(all.contains("Available skills (3)"));
    assert!(all.find("lint").unwrap() < all.find("review").unwrap());
    assert!(!all.contains("notes"));
    assert!(
        load(&tool, "review")
            .await
            .output
            .ends_with("winning directory skill")
    );
    assert!(load(&tool, "plain").await.output.ends_with("plain skill"));
    assert!(load(&tool, "lint").await.output.ends_with("nested skill"));
}

#[tokio::test]
async fn explicit_only_is_listed_but_hidden_from_automatic_selection() {
    let dir = tempdir().unwrap();
    write(
        dir.path(),
        "ship/SKILL.md",
        "---\ndisable-model-invocation: true\ndescription: Publish release\n---\nmanual body",
    );
    let tool = SkillTool::with_dir(dir.path().into());
    assert!(!tool.description().contains("ship"));
    assert!(list(&tool, "RELEASE").await.contains("ship [manual]"));
    assert!(load(&tool, "ship").await.metadata["manual"] == true);
}
