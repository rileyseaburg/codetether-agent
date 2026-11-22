//! Exercise both project config filenames without touching user configuration.
use codetether_config::{Config, ProjectTrustStore};
use std::{fs, path::Path};

pub(super) async fn run(root: &Path) {
    let global = Config::global_config_path().unwrap();
    assert!(global.starts_with(root));
    fs::create_dir_all(global.parent().unwrap()).unwrap();
    fs::write(global, "[mcp.servers.shared]\ncommand='global'\n").unwrap();
    let workspace = root.join("workspace");
    fs::create_dir_all(workspace.join(".git")).unwrap();
    fs::create_dir_all(workspace.join(".codetether")).unwrap();
    let project = workspace.join("codetether.toml");
    fs::write(&project, "trust_level='trusted'\n[mcp.servers.shared]\ncommand='project'\nargs=['with spaces']\nenabled=false\n").unwrap();
    let untrusted = Config::load_for_workspace(&workspace).await.unwrap();
    assert_eq!(untrusted.mcp.servers["shared"].command, "global");
    let trust = ProjectTrustStore::for_workspace(&workspace).unwrap();
    trust.trust().unwrap();
    let trusted = Config::load_for_workspace(&workspace).await.unwrap();
    assert_eq!(trusted.mcp.servers["shared"].command, "project");
    assert_eq!(trusted.mcp.servers["shared"].args, ["with spaces"]);
    assert!(!trusted.mcp.servers["shared"].enabled);
    let secondary = workspace.join(".codetether/config.toml");
    fs::write(&secondary, "[mcp.servers.shared]\ncommand='second-file'\n").unwrap();
    let reloaded = Config::load_for_workspace(&workspace).await.unwrap();
    assert_eq!(reloaded.mcp.servers["shared"].command, "second-file");
    assert!(reloaded.mcp.servers["shared"].args.is_empty());
    assert!(reloaded.mcp.servers["shared"].enabled);
    fs::write(&secondary, "[mcp.servers.renamed]\ncommand='renamed'\n").unwrap();
    let edited = Config::load_for_workspace(&workspace).await.unwrap();
    assert_eq!(edited.mcp.servers["shared"].command, "project");
    assert!(edited.mcp.servers.contains_key("renamed"));
    fs::remove_file(&project).unwrap();
    fs::remove_file(&secondary).unwrap();
    let removed = Config::load_for_workspace(&workspace).await.unwrap();
    assert_eq!(removed.mcp.servers["shared"].command, "global");
    assert!(!removed.mcp.servers.contains_key("renamed"));
    fs::write(&project, "[mcp.servers.shared]\ncommand='ignored'\n").unwrap();
    trust.untrust().unwrap();
    let untrusted_again = Config::load_for_workspace(&workspace).await.unwrap();
    assert_eq!(untrusted_again.mcp.servers["shared"].command, "global");
}
