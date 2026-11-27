//! Tool transport completion with optional, separate task-review interpretation.
use super::mapper::ThreadEventMapper;
use codetether_task_store_client::ReviewNotice;
use codetether_thread_store::ThreadEvent;
use serde_json::json;

impl ThreadEventMapper {
    pub(super) fn tool_completed(
        &mut self,
        tool_call_id: &str,
        name: &str,
        output: &str,
        success: bool,
        duration_ms: u64,
    ) -> ThreadEvent {
        let item_id = self.open_tool_item(tool_call_id);
        let mut payload = json!({
            "item_id": item_id,
            "tool_call_id": tool_call_id,
            "name": name,
            "output": output,
            "success": success,
            "duration_ms": duration_ms,
        });
        if let Some(notice) = ReviewNotice::from_tool_output(name, output, success) {
            payload["task_review"] = json!(notice);
        }
        self.event("tool.completed", payload)
    }
}
