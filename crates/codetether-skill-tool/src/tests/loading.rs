//! Skill name lookup and instruction loading use the same frontmatter rules.
use super::*;

#[tokio::test]
async fn parses_yaml_and_returns_only_instructions_with_source() {
    let dir = tempdir().unwrap();
    let data = "\u{feff}---\r\nname: check-pr\r\ndescription: >-\r\n  Review changes:\r\n  check tests\r\nmetadata:\r\n  tags: [git, ci]\r\n---\r\n# Workflow\r\nInspect diff";
    write(dir.path(), "review/SKILL.md", data);
    let tool = SkillTool::with_dir(dir.path().into());
    assert!(
        tool.description()
            .contains("check-pr: Review changes: check tests")
    );
    assert!(!tool.description().contains("Inspect diff"));
    assert!(list(&tool, "CHECK TESTS").await.contains("check-pr"));
    assert!(!load(&tool, "review").await.success);
    let result = load(&tool, "check-pr").await;
    assert!(result.success);
    assert_eq!(result.metadata["skill_name"], "check-pr");
    assert!(
        result.metadata["path"]
            .as_str()
            .unwrap()
            .ends_with("SKILL.md")
    );
    assert!(!result.output.contains("description:"));
    assert!(result.output.ends_with("# Workflow\r\nInspect diff"));
}

#[tokio::test]
async fn changes_are_picked_up_without_rebuilding_the_tool() {
    let dir = tempdir().unwrap();
    let tool = SkillTool::with_dir(dir.path().into());
    assert!(list(&tool, "").await.contains("No skills found"));
    write(dir.path(), "SKILL.md", "---\nname: hello\n---\nv1");
    assert!(list(&tool, "").await.contains("hello"));
    assert!(load(&tool, "hello").await.output.ends_with("v1"));
    write(dir.path(), "SKILL.md", "---\nname: hello\n---\nv2");
    assert!(load(&tool, "hello").await.output.ends_with("v2"));
    fs::remove_file(dir.path().join("SKILL.md")).unwrap();
    assert!(!load(&tool, "hello").await.success);
}
