//! Offline unit tests for SPIRE setup rendering, JSON parsing, socket diagnosis, and recovery hints.

use super::config::{
    SetupPlan, parse_agent_conf_trust_domain, parse_entry_count, parse_join_token,
    render_agent_conf, render_systemd_agent_unit, render_systemd_port_forward_unit,
};
use crate::{
    attach_recovery_context,
    spiffe_diag::{SocketState, is_spire_socket_error, probe_socket_path, spire_recovery_guidance},
};
use std::path::PathBuf;

fn sample_plan() -> SetupPlan {
    SetupPlan {
        state_dir: PathBuf::from("/home/tester/.local/state/codetether/spire-federated"),
        agent_bin: PathBuf::from("/usr/local/bin/spire-agent"),
        kubectl_bin: PathBuf::from("/usr/bin/kubectl"),
        kube_context: "kubernetes-admin@cluster.local".into(),
        namespace: "spire".into(),
        server_pod: "spire-server-0".into(),
        server_service: "svc/spire-server".into(),
        forward_port: 18082,
        trust_domain: "codetether.io".into(),
        node_alias: "spiffe://codetether.io/dev/hosts/devbox/codetether-node".into(),
        workload_id: "spiffe://codetether.io/dev/hosts/devbox/codetether-agent".into(),
        uid: 1000,
        audience: "vault".into(),
    }
}

#[test]
fn renders_agent_conf_and_systemd_units_and_parses_trust_domain() {
    let plan = sample_plan();
    let conf = render_agent_conf(&plan).unwrap();
    assert!(conf.contains("trust_domain = \"codetether.io\""));
    assert!(conf.contains("server_port = \"18082\""));
    assert!(conf.contains(
        "socket_path = \"/home/tester/.local/state/codetether/spire-federated/agent.sock\""
    ));
    assert_eq!(
        parse_agent_conf_trust_domain(&conf).as_deref(),
        Some("codetether.io")
    );

    let pf = render_systemd_port_forward_unit(&plan).unwrap();
    assert!(pf.contains("port-forward --address 127.0.0.1 \"svc/spire-server\" 18082:443"));
    assert!(pf.contains("Restart=always"));

    let agent = render_systemd_agent_unit(&plan).unwrap();
    assert!(agent.contains("Requires=codetether-spire-port-forward.service"));
    assert!(agent.contains("UMask=0077"));
    assert!(agent.contains("Restart=always"));
}

#[test]
fn rejects_unsafe_plan_inputs_and_mismatched_trust_domain() {
    let mut bad = sample_plan();
    bad.trust_domain = "bad\"domain".into();
    assert!(render_agent_conf(&bad).is_err());

    let mut mismatched = sample_plan();
    mismatched.workload_id = "spiffe://other.example/agent".into();
    assert!(mismatched.validate().is_err());
}

#[test]
fn parses_spire_server_json_without_echoing_join_tokens() {
    assert_eq!(parse_entry_count(r#"{"entries": []}"#).unwrap(), 0);
    assert_eq!(
        parse_entry_count(r#"{"entries": [{"id": "a"}]}"#).unwrap(),
        1
    );
    assert_eq!(
        parse_join_token(r#"{"value": "secret-join-token-123"}"#).unwrap(),
        "secret-join-token-123"
    );
    let err = parse_join_token("not-json-secret-join-token-123").unwrap_err();
    assert!(!err.to_string().contains("secret-join-token-123"));
}

#[test]
fn probes_missing_non_socket_and_stale_socket_paths() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.sock");
    assert_eq!(probe_socket_path(&missing), SocketState::Missing);

    let regular = dir.path().join("not-a-socket");
    std::fs::write(&regular, "hello").unwrap();
    #[cfg(unix)]
    assert_eq!(probe_socket_path(&regular), SocketState::NotASocket);

    #[cfg(unix)]
    {
        use std::os::unix::net::UnixListener;
        let sock = dir.path().join("stale.sock");
        let listener = UnixListener::bind(&sock).unwrap();
        assert_eq!(probe_socket_path(&sock), SocketState::Healthy);
        drop(listener);
        assert_eq!(
            probe_socket_path(&sock),
            SocketState::StaleConnectionRefused
        );
    }
}

#[test]
fn spire_socket_errors_show_spire_recovery_instead_of_generic_token_workflow() {
    let io_err = std::io::Error::new(
        std::io::ErrorKind::ConnectionRefused,
        "Connection refused (os error 111)",
    );
    let err = anyhow::Error::new(io_err)
        .context("Could not connect to SPIRE Workload API socket at /tmp/agent.sock");
    assert!(is_spire_socket_error(&err));
    let guidance = spire_recovery_guidance(&err);
    assert!(guidance.contains("stale socket"));
    assert!(guidance.contains("codetether vault spiffe doctor"));
    assert!(guidance.contains("codetether vault spiffe setup"));

    let wrapped = attach_recovery_context(Err(err)).unwrap_err();
    let rendered = format!("{wrapped:#}");
    assert!(rendered.contains("codetether vault spiffe setup"));
    assert!(!rendered.contains("Paste your Vault token at the prompt"));

    let non_spire = attach_recovery_context(Err(anyhow::anyhow!("invalid Vault URL"))).unwrap_err();
    assert!(format!("{non_spire:#}").contains("Vault/provider setup"));
}
