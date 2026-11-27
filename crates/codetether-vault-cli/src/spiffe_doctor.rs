//! Read-only diagnostics for local SPIRE Workload API sockets, binaries, and Vault alignment.

use crate::{
    spiffe_args::SpiffeDoctorArgs,
    spiffe_diag::{
        SocketState, default_state_dir, detect_agent_bin, detect_kube_context, detect_kubectl_bin,
        probe_socket_path, systemd_user_available, tcp_port_open,
    },
};
use anyhow::Result;
use codetether_secrets::{
    login,
    spiffe::{self, SpiffeSource},
};
use serde::Serialize;
use std::{path::PathBuf, time::Duration};

#[derive(Debug, Serialize)]
struct DoctorReport {
    socket_path: Option<String>,
    socket_origin: String,
    socket_state: Option<SocketState>,
    state_dir: Option<String>,
    agent_conf_present: bool,
    bundle_pem_present: bool,
    spire_agent_bin: Option<String>,
    kubectl_bin: Option<String>,
    kube_context: Option<String>,
    forward_port: u16,
    forward_port_listening: bool,
    systemd_user_available: bool,
    systemd_units_installed: bool,
    saved_spiffe_role: Option<String>,
    saved_spiffe_trust_domain: Option<String>,
    saved_spiffe_id: Option<String>,
    live_spiffe_id: Option<String>,
    live_trust_domain: Option<String>,
    bundle_synced: Option<bool>,
    inspect_error: Option<String>,
    recommended_next_steps: Vec<String>,
}

/// Run read-only diagnostics on the local SPIRE workload agent environment.
pub(crate) async fn run(args: &SpiffeDoctorArgs) -> Result<()> {
    let report = collect(args).await?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }
    print_human(&report);
    Ok(())
}

async fn collect(args: &SpiffeDoctorArgs) -> Result<DoctorReport> {
    let profile = login::load().ok().flatten();
    let saved = profile
        .as_ref()
        .and_then(|p| p.spiffe.as_ref())
        .or_else(|| {
            profile.as_ref().and_then(|p| match p.identity.as_ref() {
                Some(login::IdentityAuth::Spiffe { settings }) => Some(settings),
                _ => None,
            })
        });
    let state_dir = args.state_dir.clone().or_else(default_state_dir);
    let (socket_path, socket_origin) = resolve_diagnostic_socket(args, saved, state_dir.as_ref());
    let socket_state = socket_path.as_deref().map(probe_socket_path);
    let spire_agent_bin = detect_agent_bin(args.agent_bin.as_deref());
    let kubectl_bin = detect_kubectl_bin();
    let kube_context = detect_kube_context(args.kube_context.as_deref(), kubectl_bin.as_deref());
    let forward_port_listening = tcp_port_open(args.forward_port);
    let agent_conf_present = state_dir
        .as_ref()
        .is_some_and(|dir| dir.join("agent.conf").is_file());
    let bundle_pem_present = state_dir
        .as_ref()
        .is_some_and(|dir| dir.join("bundle.pem").is_file());
    let systemd_available = systemd_user_available();
    let systemd_units_installed = check_systemd_units_installed();

    let (mut live_spiffe_id, mut live_trust_domain, mut bundle_synced, mut inspect_error) =
        (None, None, None, None);
    if socket_state == Some(SocketState::Healthy)
        && let Some(path) = socket_path.as_ref()
    {
        let source = SpiffeSource::Socket(path.clone());
        match tokio::time::timeout(
            Duration::from_secs(10),
            spiffe::inspect(
                &source,
                &args.status.audience,
                args.status.trust_domain.as_deref(),
                args.status.spiffe_id.as_deref(),
            ),
        )
        .await
        {
            Ok(Ok(live)) => {
                live_spiffe_id = Some(live.spiffe_id);
                live_trust_domain = Some(live.trust_domain);
                bundle_synced = Some(live.bundle_synced);
            }
            Ok(Err(err)) => inspect_error = Some(format!("{err:#}")),
            Err(_) => inspect_error = Some("Timed out inspecting live SPIRE Workload API".into()),
        }
    }

    let recommended_next_steps = build_recommendations(
        socket_state.as_ref(),
        spire_agent_bin.is_some(),
        kubectl_bin.is_some(),
        bundle_synced,
        saved.is_some(),
        systemd_available && !systemd_units_installed,
    );

    Ok(DoctorReport {
        socket_path: socket_path.map(|p| p.display().to_string()),
        socket_origin,
        socket_state,
        state_dir: state_dir.map(|p| p.display().to_string()),
        agent_conf_present,
        bundle_pem_present,
        spire_agent_bin: spire_agent_bin.map(|p| p.display().to_string()),
        kubectl_bin: kubectl_bin.map(|p| p.display().to_string()),
        kube_context,
        forward_port: args.forward_port,
        forward_port_listening,
        systemd_user_available: systemd_available,
        systemd_units_installed,
        saved_spiffe_role: saved.map(|s| s.role.clone()),
        saved_spiffe_trust_domain: saved.map(|s| s.trust_domain.clone()),
        saved_spiffe_id: saved.map(|s| s.spiffe_id.clone()),
        live_spiffe_id,
        live_trust_domain,
        bundle_synced,
        inspect_error,
        recommended_next_steps,
    })
}

fn resolve_diagnostic_socket(
    args: &SpiffeDoctorArgs,
    saved: Option<&login::SavedSpiffe>,
    state_dir: Option<&PathBuf>,
) -> (Option<PathBuf>, String) {
    if let Some(raw) = args
        .status
        .socket
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && let Ok(path) = spiffe::parse_socket_endpoint(raw)
    {
        return (Some(path), "cli_or_env".into());
    }
    if let Ok(raw) = std::env::var("VAULT_SPIFFE_SOCKET")
        && !raw.trim().is_empty()
        && let Ok(path) = spiffe::parse_socket_endpoint(&raw)
    {
        return (Some(path), "VAULT_SPIFFE_SOCKET".into());
    }
    if let Some(SpiffeSource::Socket(path)) = saved.map(|s| &s.source) {
        return (Some(path.clone()), "saved_profile".into());
    }
    if let Some(path) = spiffe::default_socket_path() {
        return (Some(path), "default_discovery".into());
    }
    if let Some(dir) = state_dir {
        return (Some(dir.join("agent.sock")), "default_state_dir".into());
    }
    (None, "unresolved".into())
}

fn check_systemd_units_installed() -> bool {
    let Some(home) = std::env::var_os("HOME") else {
        return false;
    };
    let dir = PathBuf::from(home).join(".config/systemd/user");
    dir.join("codetether-spire-port-forward.service").is_file()
        && dir.join("codetether-spire-agent.service").is_file()
}

fn build_recommendations(
    socket_state: Option<&SocketState>,
    has_agent_bin: bool,
    has_kubectl: bool,
    bundle_synced: Option<bool>,
    has_saved_spiffe: bool,
    can_suggest_systemd: bool,
) -> Vec<String> {
    let mut steps = Vec::new();
    match socket_state {
        Some(SocketState::Healthy) if bundle_synced == Some(true) => {
            if has_saved_spiffe {
                steps.push("Run 'codetether vault status' to verify Vault authentication.".into());
            } else {
                steps.push("Run 'codetether vault login spiffe --role codetether-agent' (or 'codetether vault identity setup') to save this SPIFFE identity.".into());
            }
            if can_suggest_systemd {
                steps.push("Optional: run 'codetether vault spiffe setup --systemd' to enable systemd --user persistence across reboots.".into());
            }
        }
        Some(SocketState::StaleConnectionRefused) | Some(SocketState::Missing) => {
            if !has_agent_bin {
                steps.push("Install 'spire-agent' (or set CODETETHER_SPIRE_AGENT_BIN), then run 'codetether vault spiffe setup'.".into());
            } else if !has_kubectl {
                steps.push("Install/configure 'kubectl' for cluster SPIRE bootstrap, or point SPIFFE_ENDPOINT_SOCKET to an existing SPIRE agent socket.".into());
            } else {
                steps.push("Run 'codetether vault spiffe setup' to walk through starting/recovering the local SPIRE agent (no separate script needed).".into());
            }
        }
        Some(SocketState::PermissionDenied) => {
            steps.push("Check socket ownership/permissions or point --socket to a user-owned SPIRE Workload API socket.".into());
        }
        _ => {
            steps.push("Run 'codetether vault spiffe setup' to diagnose and configure a local SPIRE workload agent.".into());
        }
    }
    steps
}

fn print_human(r: &DoctorReport) {
    println!("CodeTether SPIFFE / SPIRE Diagnostics");
    println!(
        "  Socket:         {} ({})",
        r.socket_path.as_deref().unwrap_or("<none>"),
        r.socket_origin
    );
    if let Some(state) = &r.socket_state {
        println!("  Socket state:   {}", state.summary());
    }
    println!(
        "  State dir:      {} (agent.conf={}, bundle.pem={})",
        r.state_dir.as_deref().unwrap_or("<none>"),
        r.agent_conf_present,
        r.bundle_pem_present
    );
    println!(
        "  spire-agent:    {}",
        r.spire_agent_bin.as_deref().unwrap_or("NOT FOUND")
    );
    println!(
        "  kubectl:        {} (context={})",
        r.kubectl_bin.as_deref().unwrap_or("NOT FOUND"),
        r.kube_context.as_deref().unwrap_or("<none>")
    );
    println!(
        "  Port-forward:   127.0.0.1:{} ({})",
        r.forward_port,
        if r.forward_port_listening {
            "listening"
        } else {
            "not listening"
        }
    );
    println!(
        "  systemd --user: available={}, units_installed={}",
        r.systemd_user_available, r.systemd_units_installed
    );
    if let Some(id) = &r.live_spiffe_id {
        println!(
            "  Live identity:  {} (trust_domain={}, bundle_synced={})",
            id,
            r.live_trust_domain.as_deref().unwrap_or(""),
            r.bundle_synced.unwrap_or(false)
        );
    }
    if let Some(err) = &r.inspect_error {
        println!("  Inspect error:  {err}");
    }
    if let Some(role) = &r.saved_spiffe_role {
        println!(
            "  Saved profile:  role={role}, trust_domain={}, spiffe_id={}",
            r.saved_spiffe_trust_domain.as_deref().unwrap_or(""),
            r.saved_spiffe_id.as_deref().unwrap_or("")
        );
    } else {
        println!("  Saved profile:  none (no saved SPIFFE Vault profile)");
    }
    if !r.recommended_next_steps.is_empty() {
        println!("\nNext steps:");
        for (i, step) in r.recommended_next_steps.iter().enumerate() {
            println!("  {}. {step}", i + 1);
        }
    }
}
