use super::*;
impl Session {
    pub(super) fn attempt(&mut self, prompt: &str) -> SessionResult {
        self.attempts.push(prompt.into());
        self.full.push(Message {
            role: Role::Assistant,
            content: vec![ContentPart::Text {
                text: "investigating".into(),
            }],
        });
        self.window = self.full[self.full.len() - 2..].to_vec();
        SessionResult {
            text: "budget exhausted".into(),
            budget_exhausted: self.exhausted,
            session_id: self.id.clone(),
        }
    }
}
