//! MCP merge replaces whole named entries only from trusted project overlays.
use crate::config::project_policy::sanitize_project_overlay;
use crate::{Config, ProjectTrustLevel};

fn base() -> Config {
    toml::from_str(
        r#"
[mcp.servers.keep]
command = "keep"
[mcp.servers.replace]
command = "old"
args = ["old arg"]
enabled = false
"#,
    )
    .unwrap()
}
fn overlay() -> Config {
    toml::from_str(
        r#"
trust_level = "trusted"
[mcp.servers.replace]
command = "new"
[mcp.servers.add]
command = "add"
enabled = false
"#,
    )
    .unwrap()
}
#[test]
fn mcp_merge_preserves_absent_and_replaces_whole_entries() {
    let mut base = base();
    assert_eq!(base.clone().merge(Config::default()).mcp, base.mcp);
    base.trust_level = Some(ProjectTrustLevel::Trusted);
    let merged = base
        .clone()
        .merge(sanitize_project_overlay(&base, overlay()));
    assert_eq!(merged.mcp.servers.len(), 3);
    assert_eq!(merged.mcp.servers["keep"], base.mcp.servers["keep"]);
    assert_eq!(merged.mcp.servers["replace"].command, "new");
    assert!(merged.mcp.servers["replace"].args.is_empty());
    assert!(merged.mcp.servers["replace"].enabled);
    assert!(!merged.mcp.servers["add"].enabled);
}
#[test]
fn mcp_untrusted_project_cannot_override_or_self_authorize() {
    let base = base();
    let sanitized = sanitize_project_overlay(&base, overlay());
    assert!(sanitized.mcp.servers.is_empty());
    assert_eq!(base.clone().merge(sanitized).mcp, base.mcp);
}
