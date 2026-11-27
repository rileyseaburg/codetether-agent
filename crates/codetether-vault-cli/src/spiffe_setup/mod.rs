//! Guided walkthrough to diagnose, start, recover, and optionally persist the local SPIRE agent.

pub(crate) mod config;
mod process;
#[cfg(test)]
mod tests;

use crate::{
    identity_setup::prompt::Prompt,
    spiffe_args::SpiffeSetupArgs,
    spiffe_diag::{
        SocketState, default_state_dir, detect_agent_bin, detect_kube_context, detect_kubectl_bin,
        probe_socket_path, systemd_user_available, tcp_port_open,
    },
};
use anyhow::{Context, Result, ensure};
use codetether_secrets::{
    login,
    spiffe::{self, SpiffeSource},
};
use config::{
    SetupPlan, current_uid, detect_hostname, parse_agent_conf_trust_domain, render_agent_conf,
};
use std::{
    io::{self, BufRead, IsTerminal, Write},
    path::{Path, PathBuf},
    time::Duration,
};

/// Execute `codetether vault spiffe setup` interactively (or non-interactively with `--yes`).
pub(crate) async fn execute(args: SpiffeSetupArgs) -> Result<()> {
    if !args.yes {
        ensure!(
            io::stdin().is_terminal() && io::stderr().is_terminal(),
            "Guided SPIRE setup requires a terminal; pass --yes to accept detected defaults non-interactively"
        );
    }
    let mut ui = Prompt {
        input: io::BufReader::new(io::stdin()),
        output: io::stderr(),
    };
    run(&mut ui, &args).await
}

async fn run<R: BufRead, W: Write>(ui: &mut Prompt<R, W>, args: &SpiffeSetupArgs) -> Result<()> {
    let profile = login::load().ok().flatten();
    let saved = profile.as_ref().and_then(|p| p.spiffe.as_ref());
    let default_dir = args
        .state_dir
        .clone()
        .or_else(default_state_dir)
        .context("Could not determine SPIRE state directory; pass --state-dir")?;
    let default_sock = default_dir.join("agent.sock");
    let sock_state = probe_socket_path(&default_sock);

    ui.say("CodeTether Guided SPIRE Agent Setup")?;
    ui.say("This walkthrough checks your local SPIRE socket, syncs the trust bundle, starts the local port-forward and spire-agent, and verifies Vault SPIFFE access.")?;
    ui.say(&format!(
        "Detected socket {}: {}",
        default_sock.display(),
        sock_state.summary()
    ))?;

    if sock_state == SocketState::Healthy && !args.yes {
        if let Ok(Ok(report)) = tokio::time::timeout(
            Duration::from_secs(10),
            spiffe::inspect(
                &SpiffeSource::Socket(default_sock.clone()),
                &args.audience,
                None,
                None,
            ),
        )
        .await
        {
            ui.say(&format!(
                "Local SPIRE agent is already running: {} (trust_domain={}, bundle_synced={}).",
                report.spiffe_id, report.trust_domain, report.bundle_synced
            ))?;
            if !ui.confirm("Reconfigure or enable systemd persistence anyway?")? {
                verify_vault_status(ui, profile.as_ref()).await?;
                return Ok(());
            }
        }
    }

    let plan = collect_plan(ui, args, &default_dir, saved)?;
    plan.validate()?;
    ui.say(&format!(
        "\nPlan summary:\n  State dir:    {}\n  Socket:       {}\n  spire-agent:  {}\n  kubectl:      {} (context={}, ns={}, pod={})\n  Port-forward: 127.0.0.1:{} -> {}:443 (currently {})\n  Trust domain: {}\n  Workload ID:  {} (unix:uid:{})",
        plan.state_dir.display(),
        plan.socket_path().display(),
        plan.agent_bin.display(),
        plan.kubectl_bin.display(),
        plan.kube_context,
        plan.namespace,
        plan.server_pod,
        plan.forward_port,
        plan.server_service,
        if tcp_port_open(plan.forward_port) { "listening" } else { "stopped" },
        plan.trust_domain,
        plan.workload_id,
        plan.uid,
    ))?;

    if !confirm_or_yes(
        ui,
        args.yes,
        "Step 1/4: Sync trust bundle from spire-server and write agent.conf?",
    )? {
        ui.say("Setup cancelled before making changes.")?;
        return Ok(());
    }
    process::ensure_private_dir(&plan.state_dir)?;
    process::ensure_private_dir(&plan.data_dir())?;
    let bundle = process::fetch_bundle(&plan)?;
    process::write_private_file(&plan.bundle_path(), &bundle)?;
    let conf = render_agent_conf(&plan)?;
    process::write_private_file(&plan.agent_conf_path(), &conf)?;
    ui.say(&format!(
        "Wrote trust bundle and agent.conf in {}.",
        plan.state_dir.display()
    ))?;

    let count = process::workload_entry_count(&plan)?;
    if count == 0 {
        ui.say(&format!(
            "No SPIRE registration entry found for {}.",
            plan.workload_id
        ))?;
        if confirm_or_yes(
            ui,
            args.yes,
            "Step 2/4: Register this host workload ID in spire-server?",
        )? {
            process::create_workload_entry(&plan)?;
            ui.say("Registered SPIRE workload entry.")?;
        } else {
            anyhow::bail!("Cannot attest workload without a SPIRE registration entry");
        }
    } else {
        ui.say(&format!(
            "Step 2/4: SPIRE workload registration entry already exists ({count} matching)."
        ))?;
    }

    let mut ad_hoc_pids = Vec::new();
    if confirm_or_yes(
        ui,
        args.yes,
        "Step 3/4: Start/verify local port-forward and spire-agent?",
    )? {
        if let Some(pid) = process::ensure_port_forward(&plan)? {
            ui.say(&format!(
                "Started kubectl port-forward on 127.0.0.1:{} (pid {pid}).",
                plan.forward_port
            ))?;
            ad_hoc_pids.push(pid);
        } else {
            ui.say(&format!(
                "Port-forward already listening on 127.0.0.1:{}.",
                plan.forward_port
            ))?;
        }
        if let Some(pid) = process::ensure_spire_agent(&plan)? {
            ui.say(&format!(
                "Started spire-agent and passed healthcheck (pid {pid})."
            ))?;
            ad_hoc_pids.push(pid);
        } else {
            ui.say("Local spire-agent passed healthcheck.")?;
        }
    } else {
        ui.say("Skipped starting port-forward and spire-agent.")?;
        return Ok(());
    }

    if systemd_user_available() {
        let want_systemd = if args.yes {
            args.systemd
        } else {
            ui.confirm("Step 4/4 (optional): Install and enable systemd --user units so port-forward and spire-agent auto-restart and survive reboots?")?
        };
        if want_systemd {
            process::install_systemd_user_units(&plan, &ad_hoc_pids)?;
            ui.say("Enabled systemd --user services: codetether-spire-port-forward.service and codetether-spire-agent.service.")?;
        }
    }

    let report = tokio::time::timeout(
        Duration::from_secs(15),
        spiffe::inspect(
            &SpiffeSource::Socket(plan.socket_path()),
            &plan.audience,
            Some(&plan.trust_domain),
            Some(&plan.workload_id),
        ),
    )
    .await
    .context("Timed out verifying live SPIRE Workload API after startup")??;
    ui.say(&format!(
        "\nSPIRE ready: {} (trust_domain={}, bundle_synced={}).",
        report.spiffe_id, report.trust_domain, report.bundle_synced
    ))?;

    verify_vault_status(ui, profile.as_ref()).await?;
    Ok(())
}

fn collect_plan<R: BufRead, W: Write>(
    ui: &mut Prompt<R, W>,
    args: &SpiffeSetupArgs,
    default_dir: &Path,
    saved: Option<&login::SavedSpiffe>,
) -> Result<SetupPlan> {
    let detected_agent = detect_agent_bin(args.agent_bin.as_deref());
    let detected_kubectl = detect_kubectl_bin();
    let detected_ctx =
        detect_kube_context(args.kube_context.as_deref(), detected_kubectl.as_deref());
    let existing_domain = std::fs::read_to_string(default_dir.join("agent.conf"))
        .ok()
        .and_then(|text| parse_agent_conf_trust_domain(&text));
    let default_domain = args
        .trust_domain
        .clone()
        .or_else(|| saved.map(|s| s.trust_domain.clone()))
        .or(existing_domain)
        .unwrap_or_else(|| "codetether.io".into());
    let host = detect_hostname();
    let uid = current_uid()?;

    if args.yes {
        let agent_bin = detected_agent.context(
            "Could not find `spire-agent` on PATH or under ~/.local/share/spotlessbinco/spire; pass --agent-bin or set CODETETHER_SPIRE_AGENT_BIN",
        )?;
        let kubectl_bin = detected_kubectl.context(
            "Could not find `kubectl` on PATH; install kubectl or point SPIFFE_ENDPOINT_SOCKET to an existing SPIRE socket",
        )?;
        let kube_context = detected_ctx.context(
            "Could not detect a Kubernetes context; pass --kube-context or set CODETETHER_SPIRE_KUBE_CONTEXT",
        )?;
        return Ok(SetupPlan {
            state_dir: default_dir.to_path_buf(),
            agent_bin,
            kubectl_bin,
            kube_context,
            namespace: args.namespace.clone(),
            server_pod: args.server_pod.clone(),
            server_service: args.server_service.clone(),
            forward_port: args.forward_port,
            node_alias: format!("spiffe://{default_domain}/dev/hosts/{host}/codetether-node"),
            workload_id: format!("spiffe://{default_domain}/dev/hosts/{host}/codetether-agent"),
            trust_domain: default_domain,
            uid,
            audience: args.audience.clone(),
        });
    }

    let state_dir = PathBuf::from(ui.ask(
        "Local SPIRE state directory",
        &default_dir.display().to_string(),
    )?);
    let agent_default = detected_agent
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    if agent_default.is_empty() {
        ui.say(
            "Warning: `spire-agent` was not found on PATH or ~/.local/share/spotlessbinco/spire.",
        )?;
    }
    let agent_bin = PathBuf::from(ui.ask("Path to spire-agent binary", &agent_default)?);
    let kubectl_default = detected_kubectl
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let kubectl_bin = PathBuf::from(ui.ask("Path to kubectl binary", &kubectl_default)?);
    let kube_context = ui.ask(
        "Kubernetes context hosting spire-server",
        detected_ctx.as_deref().unwrap_or(""),
    )?;
    let namespace = ui.ask("Kubernetes namespace", &args.namespace)?;
    let server_pod = ui.ask("SPIRE server pod", &args.server_pod)?;
    let server_service = ui.ask("SPIRE server service", &args.server_service)?;
    let port_str = ui.ask("Local forward port", &args.forward_port.to_string())?;
    let forward_port: u16 = port_str
        .parse()
        .context("Local forward port must be a valid TCP port (1-65535)")?;
    let trust_domain = ui.ask("SPIRE trust domain", &default_domain)?;
    let node_alias = ui.ask(
        "SPIRE node alias SPIFFE ID",
        &format!("spiffe://{trust_domain}/dev/hosts/{host}/codetether-node"),
    )?;
    let workload_id = ui.ask(
        "SPIRE workload SPIFFE ID",
        &format!("spiffe://{trust_domain}/dev/hosts/{host}/codetether-agent"),
    )?;
    Ok(SetupPlan {
        state_dir,
        agent_bin,
        kubectl_bin,
        kube_context,
        namespace,
        server_pod,
        server_service,
        forward_port,
        trust_domain,
        node_alias,
        workload_id,
        uid,
        audience: args.audience.clone(),
    })
}

async fn verify_vault_status<R: BufRead, W: Write>(
    ui: &mut Prompt<R, W>,
    profile: Option<&login::Profile>,
) -> Result<()> {
    if let Some(profile) = profile
        && let Some(saved) = profile.spiffe.as_ref()
    {
        match saved.auth(&profile.address)?.exchange_token().await {
            Ok((token, _)) => match login::validate::token(&profile.address, &token).await {
                Ok(facts) => {
                    ui.say(&format!(
                        "Vault SPIFFE authentication verified ({}, role={}, policies={:?}).",
                        profile.address, saved.role, facts.policies
                    ))?;
                    return Ok(());
                }
                Err(err) => {
                    ui.say(&format!(
                        "SPIRE is healthy, but Vault token validation failed: {err:#}"
                    ))?;
                    return Ok(());
                }
            },
            Err(err) => {
                ui.say(&format!(
                    "SPIRE is healthy, but Vault SPIFFE exchange failed: {err:#}\n\
                     Run 'codetether vault status' or 'codetether vault login spiffe --role {}' to inspect.",
                    saved.role
                ))?;
                return Ok(());
            }
        }
    }
    ui.say("Next: enroll your Vault SPIFFE profile with 'codetether vault login spiffe --role codetether-agent' or 'codetether vault identity setup', then run 'codetether vault status'.")?;
    Ok(())
}

fn confirm_or_yes<R: BufRead, W: Write>(
    ui: &mut Prompt<R, W>,
    yes: bool,
    question: &str,
) -> Result<bool> {
    if yes { Ok(true) } else { ui.confirm(question) }
}
