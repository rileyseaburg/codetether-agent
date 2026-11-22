//! Validate mount and least-privileged role before inspecting an identity source.
use super::prompt::Prompt;
use anyhow::Result;
use codetether_secrets::login::http::auth_path;
use std::io::{BufRead, Write};

pub(super) fn collect<R: BufRead, W: Write>(
    ui: &mut Prompt<R, W>,
    mount_default: &str,
    role_default: &str,
) -> Result<(String, String)> {
    let mount = loop {
        let value = ui.ask("Vault authentication mount", mount_default)?;
        match auth_path(&value, "agent") {
            Ok(_) => break value,
            Err(error) => ui.say(&error.to_string())?,
        }
    };
    let role = loop {
        let value = ui.ask(
            "Vault role supplied by your administrator (not admin/root)",
            role_default,
        )?;
        match auth_path(&mount, &value) {
            Ok(_) => break value,
            Err(error) => ui.say(&format!("{error}. Ask your administrator for the existing workload role; setup does not create one."))?,
        }
    };
    Ok((mount, role))
}
