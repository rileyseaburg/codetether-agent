//! Project only finite tool categories; discard every message and preview.
use codetether_swarm_core::SwarmEvent;
use codetether_verifier_state::observation::{ProgressReporter, ToolKind};

pub(super) fn record(progress: &ProgressReporter, event: SwarmEvent) {
    match event {
        SwarmEvent::AgentToolCall { tool_name, .. } => {
            progress.tool_started(category(&tool_name));
        }
        SwarmEvent::AgentToolCallDetail { detail, .. } => {
            progress.tool_finished(category(&detail.tool_name));
        }
        SwarmEvent::Started { .. }
        | SwarmEvent::Decomposed { .. }
        | SwarmEvent::SubTaskUpdate { .. }
        | SwarmEvent::AgentStarted { .. }
        | SwarmEvent::AgentMessage { .. }
        | SwarmEvent::AgentComplete { .. }
        | SwarmEvent::AgentOutput { .. }
        | SwarmEvent::AgentError { .. }
        | SwarmEvent::StageComplete { .. }
        | SwarmEvent::Complete { .. }
        | SwarmEvent::Error(_) => {}
    }
}

fn category(name: &str) -> ToolKind {
    match name {
        "read" | "image" | "webfetch" => ToolKind::Read,
        "rg" | "grep" | "glob" | "codesearch" | "websearch" => ToolKind::Search,
        "list" | "lsp" => ToolKind::Inspect,
        // Shell/browser tools may do many things; never infer a test from a command.
        _ => ToolKind::Other,
    }
}
