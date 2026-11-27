//! Safe local process orchestration for SPIRE bundle sync, port-forward, agent startup, and systemd units.

use super::config::{
    SetupPlan, parse_entry_count, parse_join_token, render_systemd_agent_unit,
    render_systemd_port_forward_unit,
};
use crate::spiffe_diag::tcp_port_open;
use anyhow::{Context, Result, ensure};
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

/// Create a directory with `0700` permissions on Unix.
pub(crate) fn ensure_private_dir(path: &Path) -> Result<()> {
    std::fs::create_dir_all(path)
        .with_context(|| format!("Failed to create directory {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
            .with_context(|| format!("Failed to set 0700 permissions on {}", path.display()))?;
    }
    Ok(())
}

/// Write a file with `0600` permissions on Unix.
pub(crate) fn write_private_file(path: &Path, content: &str) -> Result<()> {
    let mut opts = OpenOptions::new();
    opts.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(path)
        .with_context(|| format!("Failed to write {}", path.display()))?;
    file.write_all(content.as_bytes())
        .with_context(|| format!("Failed to write bytes to {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .with_context(|| format!("Failed to set 0600 permissions on {}", path.display()))?;
    }
    Ok(())
}

/// Fetch the current trust bundle PEM from the cluster SPIRE server pod.
pub(crate) fn fetch_bundle(plan: &SetupPlan) -> Result<String> {
    let out = kubectl_exec(
        plan,
        &[
            "/opt/spire/bin/spire-server",
            "bundle",
            "show",
            "-format",
            "pem",
        ],
    )?;
    ensure!(
        out.contains("BEGIN CERTIFICATE"),
        "Cluster SPIRE server did not return a PEM trust bundle"
    );
    Ok(out)
}

/// Count existing SPIRE workload registration entries matching `plan.workload_id`.
pub(crate) fn workload_entry_count(plan: &SetupPlan) -> Result<usize> {
    let out = kubectl_exec(
        plan,
        &[
            "/opt/spire/bin/spire-server",
            "entry",
            "show",
            "-spiffeID",
            &plan.workload_id,
            "-output",
            "json",
        ],
    )?;
    parse_entry_count(&out)
}

/// Register the host workload SPIFFE ID for the current Unix UID.
pub(crate) fn create_workload_entry(plan: &SetupPlan) -> Result<()> {
    let selector = format!("unix:uid:{}", plan.uid);
    let _ = kubectl_exec(
        plan,
        &[
            "/opt/spire/bin/spire-server",
            "entry",
            "create",
            "-spiffeID",
            &plan.workload_id,
            "-parentID",
            &plan.node_alias,
            "-selector",
            &selector,
            "-jwtSVIDTTL",
            "600",
            "-x509SVIDTTL",
            "3600",
        ],
    )?;
    Ok(())
}

/// Run `spire-agent healthcheck -socketPath <sock>` with a short timeout.
pub(crate) fn agent_healthcheck(plan: &SetupPlan) -> bool {
    let mut cmd = Command::new(&plan.agent_bin);
    cmd.arg("healthcheck")
        .arg("-socketPath")
        .arg(plan.socket_path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let Ok(mut child) = cmd.spawn() else {
        return false;
    };
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(100)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// Ensure `127.0.0.1:<forward_port>` forwards to the cluster SPIRE server service.
/// Returns `Some(pid)` if this call spawned a new detached `kubectl port-forward`.
pub(crate) fn ensure_port_forward(plan: &SetupPlan) -> Result<Option<u32>> {
    if tcp_port_open(plan.forward_port) {
        return Ok(None);
    }
    let log_path = plan.state_dir.join("port-forward.log");
    let log = open_append_private(&log_path)?;
    let log_err = log.try_clone()?;
    let mut cmd = Command::new(&plan.kubectl_bin);
    cmd.args([
        "--context",
        &plan.kube_context,
        "-n",
        &plan.namespace,
        "port-forward",
        "--address",
        "127.0.0.1",
        &plan.server_service,
        &format!("{}:443", plan.forward_port),
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::from(log))
    .stderr(Stdio::from(log_err));
    detach_process(&mut cmd);
    let child = cmd
        .spawn()
        .context("Failed to start kubectl port-forward")?;
    let pid = child.id();
    let _ = write_private_file(
        &plan.state_dir.join("port-forward.pid"),
        &format!("{pid}\n"),
    );
    for _ in 0..40 {
        if tcp_port_open(plan.forward_port) {
            return Ok(Some(pid));
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    anyhow::bail!(
        "Timed out waiting for kubectl port-forward on 127.0.0.1:{}. Inspect {}",
        plan.forward_port,
        log_path.display()
    )
}

/// Ensure the local `spire-agent` is healthy; spawns it with an in-memory join token over stdin pipe.
/// Returns `Some(pid)` if this call spawned a new detached `spire-agent`.
pub(crate) fn ensure_spire_agent(plan: &SetupPlan) -> Result<Option<u32>> {
    if agent_healthcheck(plan) {
        return Ok(None);
    }
    let sock = plan.socket_path();
    if sock.exists() {
        let _ = std::fs::remove_file(&sock);
    }
    let token_json = kubectl_exec(
        plan,
        &[
            "/opt/spire/bin/spire-server",
            "token",
            "generate",
            "-spiffeID",
            &plan.node_alias,
            "-ttl",
            "60",
            "-output",
            "json",
        ],
    )?;
    let token = parse_join_token(&token_json)?;
    let log_path = plan.state_dir.join("agent.log");
    let log = open_append_private(&log_path)?;
    let log_err = log.try_clone()?;

    let mut cmd = Command::new(&plan.agent_bin);
    cmd.arg("run")
        .arg("-config")
        .arg(plan.agent_conf_path())
        .arg("-joinTokenFile")
        .arg("/dev/stdin")
        .stdin(Stdio::piped())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err));
    detach_process(&mut cmd);
    let mut child = cmd.spawn().context("Failed to start spire-agent")?;
    if let Some(mut stdin) = child.stdin.take() {
        // Keep join token strictly in memory over an anonymous pipe; close immediately for EOF.
        let _ = stdin.write_all(token.as_bytes());
        let _ = stdin.write_all(b"\n");
    }
    drop(token);

    let pid = child.id();
    let _ = write_private_file(&plan.state_dir.join("agent.pid"), &format!("{pid}\n"));
    for _ in 0..40 {
        if agent_healthcheck(plan) {
            return Ok(Some(pid));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    anyhow::bail!(
        "Timed out waiting for spire-agent healthcheck at {}. Inspect {}",
        sock.display(),
        log_path.display()
    )
}

/// Install and enable `systemd --user` units so port-forward and spire-agent survive reboots.
pub(crate) fn install_systemd_user_units(plan: &SetupPlan, ad_hoc_pids: &[u32]) -> Result<()> {
    let home =
        std::env::var_os("HOME").context("HOME is not set; cannot locate systemd user dir")?;
    let unit_dir = PathBuf::from(home).join(".config/systemd/user");
    std::fs::create_dir_all(&unit_dir)
        .with_context(|| format!("Failed to create {}", unit_dir.display()))?;

    let pf_unit = render_systemd_port_forward_unit(plan)?;
    let agent_unit = render_systemd_agent_unit(plan)?;
    write_private_file(
        &unit_dir.join("codetether-spire-port-forward.service"),
        &pf_unit,
    )?;
    write_private_file(
        &unit_dir.join("codetether-spire-agent.service"),
        &agent_unit,
    )?;

    for &pid in ad_hoc_pids {
        stop_pid(pid);
    }
    if !ad_hoc_pids.is_empty() {
        std::thread::sleep(Duration::from_millis(400));
        let sock = plan.socket_path();
        if sock.exists() && !agent_healthcheck(plan) {
            let _ = std::fs::remove_file(&sock);
        }
    }

    run_systemctl(&["--user", "daemon-reload"])?;
    run_systemctl(&[
        "--user",
        "enable",
        "--now",
        "codetether-spire-port-forward.service",
        "codetether-spire-agent.service",
    ])?;

    for _ in 0..40 {
        if agent_healthcheck(plan) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    anyhow::bail!(
        "systemd --user units were enabled, but spire-agent healthcheck did not pass yet. \
         Check `systemctl --user status codetether-spire-port-forward.service codetether-spire-agent.service`."
    )
}

fn kubectl_exec(plan: &SetupPlan, remote_cmd: &[&str]) -> Result<String> {
    let out = Command::new(&plan.kubectl_bin)
        .args([
            "--context",
            &plan.kube_context,
            "-n",
            &plan.namespace,
            "exec",
            &plan.server_pod,
            "-c",
            "spire-server",
            "--",
        ])
        .args(remote_cmd)
        .output()
        .context("Failed to execute kubectl exec against spire-server")?;
    ensure!(
        out.status.success(),
        "kubectl exec failed (context={}, namespace={}, pod={}): {}",
        plan.kube_context,
        plan.namespace,
        plan.server_pod,
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn run_systemctl(args: &[&str]) -> Result<()> {
    let out = Command::new("systemctl")
        .args(args)
        .output()
        .context("Failed to run systemctl")?;
    ensure!(
        out.status.success(),
        "systemctl {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(())
}

fn open_append_private(path: &Path) -> Result<File> {
    let mut opts = OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)
        .with_context(|| format!("Failed to open log file {}", path.display()))
}

fn detach_process(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(not(unix))]
    {
        let _ = cmd;
    }
}

fn stop_pid(pid: u32) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
    }
}
