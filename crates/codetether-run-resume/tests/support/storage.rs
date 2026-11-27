use super::*;
#[async_trait]
impl Storage for Session {
    fn checkpoint_cleared(&self) -> bool {
        self.cleared
    }
    fn set_checkpoint_cleared(&mut self, cleared: bool) {
        self.cleared = cleared;
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn checkpoint(&self) -> Option<&RunCheckpoint> {
        self.checkpoint.as_ref()
    }
    fn set_checkpoint(&mut self, cp: Option<RunCheckpoint>) {
        self.checkpoint = cp;
    }
    fn sessions_dir() -> Result<PathBuf> {
        static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
        Ok(DIR
            .get_or_init(|| tempfile::tempdir().unwrap())
            .path()
            .into())
    }
    async fn save_session(&self) -> Result<()> {
        Ok(())
    }
}
