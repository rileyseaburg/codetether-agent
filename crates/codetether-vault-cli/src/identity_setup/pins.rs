//! Confirm identity pins without relabeling an inspected enrollment.
use super::prompt::Prompt;
use anyhow::Result;
use codetether_secrets::spiffe::{parse_spiffe_id, validate_trust_domain};
use std::io::{BufRead, Write};

pub(super) fn collect<R: BufRead, W: Write>(
    ui: &mut Prompt<R, W>,
    domain: &str,
    id: &str,
    inspected: bool,
) -> Result<(String, String)> {
    ui.say("Identity pins must match the enrolled source, not your website or Vault hostname. To use another enrollment, cancel (Ctrl+C) and select its source; setup cannot change SPIRE enrollment.")?;
    let trust_domain = loop {
        let value = ui.ask("Confirm expected trust domain", domain)?;
        if let Err(error) = validate_trust_domain(&value) {
            ui.say(&error.to_string())?;
        } else if inspected && value != domain {
            ui.say(&format!("The selected source is enrolled in {domain}, not {value}. Accept {domain} only if intended, or cancel and ask your administrator for the required enrollment."))?;
        } else {
            break value;
        }
    };
    let spiffe_id = loop {
        let value = ui.ask("Confirm exact enrolled SPIFFE ID", id)?;
        match parse_spiffe_id(&value) {
            Err(error) => ui.say(&error.to_string())?,
            Ok(identity) if identity.trust_domain != trust_domain => {
                ui.say(&format!("This ID belongs to {}, but the expected trust domain is {trust_domain}. Enter the actual enrolled ID for that domain or cancel; changing text does not re-enroll a workload.", identity.trust_domain))?;
            }
            Ok(_) if inspected && value != id => {
                ui.say(&format!("The selected source reports {id}, not {value}. Accept the observed ID only if intended, or cancel and select the correct source."))?;
            }
            Ok(_) => break value,
        }
    };
    Ok((trust_domain, spiffe_id))
}
