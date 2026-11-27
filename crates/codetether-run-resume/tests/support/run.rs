use super::*;
#[async_trait]
impl RunSession for Session {
    type Registry = ();
    fn messages(&self) -> &[Message] {
        &self.window
    }
    fn message_count(&self) -> usize {
        self.full.len()
    }
    async fn build_checkpoint(
        &self,
        objective: &str,
        steps: usize,
        workspace: &Path,
    ) -> Result<RunCheckpoint> {
        Ok(RunCheckpoint::from_session_messages(
            objective,
            steps,
            &self.id,
            Some(workspace.into()),
            self.full.len(),
            &self.full,
        ))
    }
    fn set_max_steps(&mut self, _: Option<usize>) {}
    fn default_max_steps() -> usize {
        1
    }
    async fn load_registry() -> Result<Arc<()>> {
        Ok(Arc::new(()))
    }
    async fn prompt(&mut self, prompt: &str) -> Result<SessionResult> {
        let result = self.attempt(prompt);
        tokio::task::yield_now().await;
        Ok(result)
    }
    async fn prompt_with_events(
        &mut self,
        prompt: &str,
        _: tokio::sync::mpsc::Sender<SessionEvent<Self>>,
        _: Arc<()>,
    ) -> Result<SessionResult> {
        let result = self.attempt(prompt);
        tokio::task::yield_now().await;
        Ok(result)
    }
}
