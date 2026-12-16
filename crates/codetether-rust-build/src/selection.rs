//! Check every workspace target with its default features unless scoped by CLI selectors.
//! Enabling all features together would select platform-only backends such as Accelerate.
use crate::{RustAction, RustArgs};

pub(crate) fn args(input: &RustArgs) -> Vec<String> {
    if input.action == RustAction::Check && input.package.is_none() && input.bin.is_none() {
        return ["--workspace", "--all-targets"].map(str::to_owned).to_vec();
    }
    let mut args = Vec::new();
    for (flag, value) in [("--package", &input.package), ("--bin", &input.bin)] {
        if let Some(value) = value {
            args.extend([flag.into(), value.clone()]);
        }
    }
    args
}
