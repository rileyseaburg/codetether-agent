//! Select the full workspace for unqualified checks, or explicit CLI targets.
use crate::{RustAction, RustArgs};

pub(crate) fn args(input: &RustArgs) -> Vec<String> {
    if input.action == RustAction::Check && input.package.is_none() && input.bin.is_none() {
        return ["--workspace", "--all-targets", "--all-features"]
            .map(str::to_owned)
            .to_vec();
    }
    let mut args = Vec::new();
    for (flag, value) in [("--package", &input.package), ("--bin", &input.bin)] {
        if let Some(value) = value {
            args.extend([flag.into(), value.clone()]);
        }
    }
    args
}
