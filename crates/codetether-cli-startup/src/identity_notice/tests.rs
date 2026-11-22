//! CLI gating keeps onboarding away from structured output and services.
use super::*;
use clap::Parser;
use codetether_cli_command::root::{ApplicationMetadata, Cli};

#[derive(Debug)]
struct App;
impl ApplicationMetadata for App {
    const VERSION: &'static str = "test";
    const ABOUT: &'static str = "test";
}

fn command(args: &[&str]) -> Option<Command> {
    Cli::<App>::try_parse_from(std::iter::once("codetether").chain(args.iter().copied()))
        .unwrap()
        .command
}

#[test]
fn identity_onboarding_cli_is_interactive_and_text_only() {
    let run = command(&["run", "hello"]);
    assert!(eligible(&run, true));
    assert!(!eligible(&run, false));
    let auth = command(&["auth", "codex", "--device-code"]);
    assert!(eligible(&auth, true));
    assert!(!eligible(&auth, false));
    for args in [
        vec!["run", "hello", "--format", "json"],
        vec!["run", "hello", "--format", "jsonl"],
        vec!["models", "--json"],
        vec!["vault", "status"],
        vec!["serve"],
        vec!["tui"],
        vec![],
    ] {
        assert!(!eligible(&command(&args), true), "{args:?}");
    }
}
