//! Code Assist account discovery (`loadCodeAssist`) and onboarding (`onboardUser`).
use crate::GeminiCliProvider;
use anyhow::Result;

mod load_assist;
mod onboard;
pub mod types;

pub use types::UserData;

impl GeminiCliProvider {
    pub(crate) async fn ensure_user_data(&self, token: &str, model: &str) -> Result<UserData> {
        {
            let guard = self.user_data.lock().await;
            if let Some(data) = guard.as_ref() {
                return Ok(data.clone());
            }
        }
        let configured_project = {
            let creds = self.credentials.lock().await;
            creds.project_id.clone()
        };
        let project_id = load_assist::resolve_project_id(configured_project)?;
        let load_res =
            load_assist::load_code_assist(self, token, model, project_id.as_deref()).await?;
        let data =
            if let Some(data) = load_assist::extract_existing(&load_res, project_id.as_deref()) {
                data
            } else {
                onboard::onboard_user(self, token, model, &load_res, project_id.as_deref()).await?
            };
        let mut guard = self.user_data.lock().await;
        *guard = Some(data.clone());
        Ok(data)
    }
}
