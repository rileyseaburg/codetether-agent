//! Verify prompt size limits and catalog fallback.
use super::*;
#[tokio::test]
async fn prompt_has_a_byte_budget_and_search_reaches_omitted_entries() {
    let dir = tempdir().unwrap();
    for id in 0..50 {
        let data = format!("---\ndescription: {}\n---\nhidden body", "界".repeat(300));
        write(dir.path(), &format!("skill-{id:02}.md"), &data);
    }
    let tool = SkillTool::with_dir(dir.path().into());
    assert!(tool.description().len() <= 4096);
    assert!(!tool.description().contains("skill-49"));
    assert!(!tool.description().contains("hidden body"));
    assert!(
        list(&tool, "skill-49")
            .await
            .contains("Available skills (1)")
    );
}
