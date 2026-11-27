//! Configuration, systemd unit rendering, and SPIRE CLI JSON parsers for guided setup.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::path::PathBuf;

/// Confirmed non-secret parameters for bootstrapping or recovering a local SPIRE agent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SetupPlan {
    pub state_dir: PathBuf,
    pub agent_bin: PathBuf,
    pub kubectl_bin: PathBuf,
    pub kube_context: String,
    pub namespace: String,
    pub server_pod: String,
    pub server_service: String,
    pub forward_port: u16,
    pub trust_domain: String,
    pub node_alias: String,
    pub workload_id: String,
    pub uid: u32,
    pub audience: String,
}

impl SetupPlan {
    /// Absolute path to the local SPIRE Workload API socket.
    pub(crate) fn socket_path(&self) -> PathBuf {
        self.state_dir.join("agent.sock")
    }

    /// Absolute path to the SPIRE agent data directory.
    pub(crate) fn data_dir(&self) -> PathBuf {
        self.state_dir.join("agent")
    }

    /// Absolute path to the generated `agent.conf`.
    pub(crate) fn agent_conf_path(&self) -> PathBuf {
        self.state_dir.join("agent.conf")
    }

    /// Absolute path to the downloaded trust bundle PEM.
    pub(crate) fn bundle_path(&self) -> PathBuf {
        self.state_dir.join("bundle.pem")
    }

    /// Validate that paths and identifiers are safe for HCL and systemd unit generation.
    pub(crate) fn validate(&self) -> Result<()> {
        ensure!(
            self.state_dir.is_absolute(),
            "State directory must be an absolute path"
        );
        ensure!(
            self.agent_bin.is_absolute(),
            "spire-agent path must be an absolute path"
        );
        ensure!(
            self.kubectl_bin.is_absolute(),
            "kubectl path must be an absolute path"
        );
        ensure!(self.forward_port > 0, "Forward port must be non-zero");
        for (label, value) in [
            ("state_dir", self.state_dir.to_string_lossy().as_ref()),
            ("agent_bin", self.agent_bin.to_string_lossy().as_ref()),
            ("kubectl_bin", self.kubectl_bin.to_string_lossy().as_ref()),
            ("kube_context", &self.kube_context),
            ("namespace", &self.namespace),
            ("server_pod", &self.server_pod),
            ("server_service", &self.server_service),
            ("trust_domain", &self.trust_domain),
            ("node_alias", &self.node_alias),
            ("workload_id", &self.workload_id),
        ] {
            ensure!(!value.trim().is_empty(), "{label} must not be empty");
            ensure!(
                !value
                    .chars()
                    .any(|c| c.is_control() || c == '"' || c == '\\'),
                "{label} contains unsupported characters"
            );
        }
        ensure!(
            self.node_alias
                .starts_with(&format!("spiffe://{}/", self.trust_domain)),
            "node_alias must belong to trust domain {}",
            self.trust_domain
        );
        ensure!(
            self.workload_id
                .starts_with(&format!("spiffe://{}/", self.trust_domain)),
            "workload_id must belong to trust domain {}",
            self.trust_domain
        );
        Ok(())
    }
}

/// Render `agent.conf` for the local SPIRE workload agent.
pub(crate) fn render_agent_conf(plan: &SetupPlan) -> Result<String> {
    plan.validate()?;
    let data_dir = plan.data_dir().display().to_string();
    let socket = plan.socket_path().display().to_string();
    let bundle = plan.bundle_path().display().to_string();
    Ok(format!(
        r#"agent {{
    data_dir = "{data_dir}"
    log_level = "INFO"
    trust_domain = "{trust_domain}"
    server_address = "127.0.0.1"
    server_port = "{port}"
    socket_path = "{socket}"
    trust_bundle_path = "{bundle}"
}}
plugins {{
    KeyManager "disk" {{
        plugin_data {{
            directory = "{data_dir}"
        }}
    }}
    NodeAttestor "join_token" {{
        plugin_data {{}}
    }}
    WorkloadAttestor "unix" {{
        plugin_data {{}}
    }}
}}
"#,
        trust_domain = plan.trust_domain,
        port = plan.forward_port,
    ))
}

/// Render the `systemd --user` unit that keeps the cluster SPIRE port-forward alive.
pub(crate) fn render_systemd_port_forward_unit(plan: &SetupPlan) -> Result<String> {
    plan.validate()?;
    Ok(format!(
        "[Unit]\n\
         Description=CodeTether SPIRE Server Port-Forward\n\
         After=network-online.target\n\
         \n\
         [Service]\n\
         Type=simple\n\
         ExecStart=\"{kubectl}\" --context \"{ctx}\" -n \"{ns}\" port-forward --address 127.0.0.1 \"{svc}\" {port}:443\n\
         Restart=always\n\
         RestartSec=3\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n",
        kubectl = plan.kubectl_bin.display(),
        ctx = plan.kube_context,
        ns = plan.namespace,
        svc = plan.server_service,
        port = plan.forward_port,
    ))
}

/// Render the `systemd --user` unit that keeps the attested local `spire-agent` alive.
pub(crate) fn render_systemd_agent_unit(plan: &SetupPlan) -> Result<String> {
    plan.validate()?;
    Ok(format!(
        "[Unit]\n\
         Description=CodeTether Local SPIRE Workload Agent\n\
         After=codetether-spire-port-forward.service\n\
         Requires=codetether-spire-port-forward.service\n\
         \n\
         [Service]\n\
         Type=simple\n\
         UMask=0077\n\
         ExecStart=\"{agent}\" run -config \"{conf}\"\n\
         Restart=always\n\
         RestartSec=5\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n",
        agent = plan.agent_bin.display(),
        conf = plan.agent_conf_path().display(),
    ))
}

/// Parse `spire-server entry show -output json` and return the number of matching entries.
pub(crate) fn parse_entry_count(json: &str) -> Result<usize> {
    #[derive(Deserialize)]
    struct EntryShow {
        #[serde(default)]
        entries: Vec<serde_json::Value>,
    }
    let parsed: EntryShow =
        serde_json::from_str(json).context("Invalid JSON from spire-server entry show")?;
    Ok(parsed.entries.len())
}

/// Parse `spire-server token generate -output json` without ever echoing the token in errors.
pub(crate) fn parse_join_token(json: &str) -> Result<String> {
    #[derive(Deserialize)]
    struct TokenGen {
        value: Option<String>,
    }
    let parsed: TokenGen = serde_json::from_str(json)
        .map_err(|_| anyhow::anyhow!("Invalid JSON from spire-server token generate"))?;
    let token = parsed
        .value
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .context("spire-server token generate returned an empty join token")?;
    Ok(token)
}

/// Extract `trust_domain = "..."` from an existing `agent.conf` when present.
pub(crate) fn parse_agent_conf_trust_domain(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("trust_domain") {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('=') {
                let value = rest.trim().trim_matches('"').trim();
                if !value.is_empty() {
                    return Some(value.to_owned());
                }
            }
        }
    }
    None
}

/// Detect the local hostname for default SPIFFE node/workload IDs.
pub(crate) fn detect_hostname() -> String {
    if let Ok(name) = std::fs::read_to_string("/etc/hostname") {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return sanitize_hostname(trimmed);
        }
    }
    if let Ok(name) = std::env::var("HOSTNAME")
        && !name.trim().is_empty()
    {
        return sanitize_hostname(name.trim());
    }
    if let Ok(out) = std::process::Command::new("hostname").output()
        && out.status.success()
    {
        let name = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if !name.is_empty() {
            return sanitize_hostname(&name);
        }
    }
    "localhost".into()
}

/// Determine the current Unix user ID without shelling out to Python or requiring `libc`.
pub(crate) fn current_uid() -> Result<u32> {
    let out = std::process::Command::new("id")
        .arg("-u")
        .output()
        .context("Failed to execute `id -u` to determine Unix UID for SPIRE workload selector")?;
    ensure!(
        out.status.success(),
        "`id -u` exited with status {}",
        out.status
    );
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<u32>()
        .context("Failed to parse Unix UID from `id -u`")
}

fn sanitize_hostname(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    if clean.is_empty() {
        "localhost".into()
    } else {
        clean
    }
}
