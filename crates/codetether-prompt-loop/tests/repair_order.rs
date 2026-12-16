//! Mixed tool batches retain every result after context pairing.
use codetether_prompt_loop::repair;
use codetether_provider_core::{ContentPart, Message, Role};
use codetether_session_events::SessionEvent;
use tokio::sync::mpsc::Sender;

#[derive(Default)]
struct Host(Vec<Message>);
impl repair::Host for Host {
    type Snapshot = ();
    fn events(&self) -> Option<&Sender<SessionEvent<()>>> {
        None
    }
    fn add_message(&mut self, message: Message) {
        self.0.push(message);
    }
    fn clear_output(&mut self) {}
}

fn call(id: &str, args: &str) -> ContentPart {
    ContentPart::ToolCall {
        id: id.into(),
        name: "rg".into(),
        arguments: args.into(),
        thought_signature: None,
    }
}

#[tokio::test]
async fn mixed_results_remain_paired() {
    let mut host = Host::default();
    let message = Message {
        role: Role::Assistant,
        content: vec![call("bad", "{"), call("good", "{}")],
    };
    let broken = [("bad".into(), "rg".into())];
    assert!(!repair::record(&mut host, &message, false, &broken).await);
    host.0.push(Message {
        role: Role::Tool,
        content: vec![ContentPart::ToolResult {
            tool_call_id: "good".into(),
            content: "ok".into(),
        }],
    });
    let stats = codetether_context_policy::transforms::pairing::repair_orphans(&mut host.0);
    assert_eq!(stats.snippet_hits, 0);
    assert_eq!(host.0.len(), 3);
    assert_eq!(host.0[0].role, Role::Assistant);
    assert!(
        matches!(&host.0[1].content[0], ContentPart::ToolResult { tool_call_id, .. } if tool_call_id == "bad")
    );
}
