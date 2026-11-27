//! Require the protected launcher to remove privilege-escalation capabilities.
use anyhow::{Result, ensure};

pub(super) fn check(status: &str) -> Result<()> {
    let value = |name: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::trim)
    };
    ensure!(
        value("NoNewPrivs:") == Some("1"),
        "use the protected task-store launcher (NoNewPrivs required)"
    );
    ensure!(
        value("Groups:") == Some(""),
        "protected sessions must drop supplementary groups"
    );
    for capability in ["CapEff:", "CapPrm:", "CapAmb:", "CapBnd:"] {
        ensure!(
            value(capability).and_then(|v| u64::from_str_radix(v, 16).ok()) == Some(0),
            "protected sessions must drop Linux capabilities"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn refuses_sessions_that_can_regain_storage_account_privileges() {
        let safe = "NoNewPrivs:\t1\nGroups:\t\nCapEff:\t00000000\nCapPrm:\t00000000\nCapAmb:\t00000000\nCapBnd:\t00000000\n";
        assert!(super::check(safe).is_ok());
        for unsafe_status in [
            safe.replace("NoNewPrivs:\t1", "NoNewPrivs:\t0"),
            safe.replace("Groups:\t\n", "Groups:\t988\n"),
            safe.replace("00000000", "00000001"),
        ] {
            assert!(super::check(&unsafe_status).is_err());
        }
        assert!(super::check("").is_err());
    }
}
