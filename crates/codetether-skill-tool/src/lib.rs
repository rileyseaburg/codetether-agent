//! Discover local agent skills and load their Markdown instructions on demand.
//!
//! Register [SkillTool::for_workspace] with the session directory. Its tool
//! description advertises a short catalog. The list and load actions refresh
//! from disk without executing any code from skill packages.
//!
//! ```
//! use codetether_skill_tool::SkillTool;
//! let tool = SkillTool::with_dir("skills".into());
//! assert!(tool.cache().is_empty());
//! ```
use std::{collections::HashMap, sync::OnceLock};

mod catalog;
mod description;
mod files;
mod frontmatter;
mod list_action;
mod load;
mod load_action;
mod roots;
mod schema;
mod tool;

#[cfg(test)]
mod tests;

/// Read-only skill catalog scoped to a workspace or a single skills directory.
///
/// # Examples
/// ```
/// let _tool = codetether_skill_tool::SkillTool::new();
/// ```
#[derive(Default)]
pub struct SkillTool {
    scope: roots::Scope,
    description: OnceLock<String>,
    cache: HashMap<String, String>,
}

impl SkillTool {
    /// Discover skills for the current directory and user.
    ///
    /// # Examples
    /// ```
    /// let _tool = codetether_skill_tool::SkillTool::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Inspect the legacy cache. Instruction bodies are never cached.
    ///
    /// # Examples
    /// ```
    /// assert!(codetether_skill_tool::SkillTool::new().cache().is_empty());
    /// ```
    pub fn cache(&self) -> &HashMap<String, String> {
        &self.cache
    }
}
