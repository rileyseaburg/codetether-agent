//! Exercise discovery and loading through the same tool contract as providers.
use super::SkillTool;
use codetether_tool_core::{Tool, ToolResult};
use serde_json::json;
use std::{fs, path::Path};
use tempfile::tempdir;

mod budget;
mod catalog;
#[cfg(unix)]
mod links;
mod loading;
#[cfg(unix)]
mod personal;
mod safety;
mod workspace;

fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

async fn load(tool: &SkillTool, name: &str) -> ToolResult {
    tool.execute(json!({"action":"load", "skill_name":name}))
        .await
        .unwrap()
}

async fn list(tool: &SkillTool, query: &str) -> String {
    let result = tool
        .execute(json!({"action":"list", "query":query}))
        .await
        .unwrap();
    assert!(result.success);
    result.output
}
