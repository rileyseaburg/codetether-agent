use async_trait::async_trait;
use codetether_provider_core::Message;
use codetether_tool_parallel::{Host, Output};
use serde_json::Value;
use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};
#[derive(Default)]
pub struct Session {
    pub messages: Vec<Message>,
    pub persisted: Mutex<Vec<Message>>,
    pub saves: AtomicUsize,
    pub fail_at: Option<usize>,
}
#[async_trait]
impl Host for Session {
    fn id(&self) -> &str {
        "test-session"
    }
    fn enrich(&self, input: &Value) -> Value {
        input.clone()
    }
    async fn save(&self) -> anyhow::Result<()> {
        let save = self.saves.fetch_add(1, Ordering::SeqCst) + 1;
        anyhow::ensure!(self.fail_at != Some(save), "checkpoint failed");
        *self.persisted.lock().unwrap() = self.messages.clone();
        Ok(())
    }
    fn route(&self, output: &Output) -> String {
        output.content.clone()
    }
    fn record(&mut self, message: Message) {
        self.messages.push(message);
    }
}
