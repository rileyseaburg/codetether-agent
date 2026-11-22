//! Write and address a test workspace's MCP configuration.
use super::Fixture;
impl Fixture {
    pub fn write(&self, value: &str, enabled: bool) {
        let path = serde_json::to_string(&self.root.join("server with spaces.cjs")).unwrap();
        let value = serde_json::to_string(value).unwrap();
        std::fs::write(self.root.join(".codetether/config.toml"),
            format!("[mcp.servers.fixture]\ncommand = 'node'\nargs = [{path}, {value}]\nenabled = {enabled}\n")).unwrap();
    }
    pub fn args(&self, action: &str) -> serde_json::Value {
        serde_json::json!({"action": action, "server": "fixture", "__ct_parent_workspace": self.root})
    }
}
