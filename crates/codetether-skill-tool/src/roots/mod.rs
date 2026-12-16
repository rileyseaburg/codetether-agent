//! Select a fixed workspace for discovery or isolate an explicit directory.
//! Only workspace discovery includes personal and configured directories.
use super::SkillTool;
use std::path::{Path, PathBuf};

mod extra;
mod personal;
mod project;
mod providers;

#[derive(Clone)]
pub(crate) enum Scope {
    Workspace(PathBuf),
    Directory(PathBuf),
}

impl Default for Scope {
    fn default() -> Self {
        Self::Workspace(std::env::current_dir().unwrap_or_else(|_| ".".into()))
    }
}

impl Scope {
    pub(crate) fn paths(&self) -> Vec<PathBuf> {
        match self {
            Self::Directory(dir) => vec![dir.clone()],
            Self::Workspace(cwd) => {
                let mut roots = project::paths(cwd);
                roots.extend(personal::paths(cwd));
                roots
            }
        }
    }
}

impl SkillTool {
    /// Discover project skills from the session directory, then personal skills.
    ///
    /// # Arguments
    /// `cwd` is the assigned workspace, which may differ from the process directory.
    /// # Returns
    /// A tool that keeps this workspace across calls.
    /// # Examples
    /// ```
    /// let _tool = codetether_skill_tool::SkillTool::for_workspace(std::path::Path::new("."));
    /// ```
    pub fn for_workspace(cwd: &Path) -> Self {
        Self {
            scope: Scope::Workspace(std::path::absolute(cwd).unwrap_or_else(|_| cwd.into())),
            ..Self::default()
        }
    }

    /// Restrict discovery to one directory, ignoring workspace and user settings.
    ///
    /// # Arguments
    /// `dir` contains Markdown files or skill packages.
    /// # Returns
    /// An isolated tool.
    /// # Examples
    /// ```
    /// let _tool = codetether_skill_tool::SkillTool::with_dir("skills".into());
    /// ```
    pub fn with_dir(dir: PathBuf) -> Self {
        Self {
            scope: Scope::Directory(dir),
            ..Self::default()
        }
    }
}
