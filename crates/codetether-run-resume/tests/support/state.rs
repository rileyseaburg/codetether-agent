use super::*;
pub struct Session {
    pub(super) id: String,
    pub window: Vec<Message>,
    pub full: Vec<Message>,
    pub checkpoint: Option<RunCheckpoint>,
    pub attempts: Vec<String>,
    pub cleared: bool,
    pub exhausted: bool,
}
impl Session {
    pub fn new(id: &str) -> Self {
        let source = Message {
            role: Role::User,
            content: vec![ContentPart::Text {
                text: "Do not deploy".into(),
            }],
        };
        Self {
            id: id.into(),
            window: vec![source.clone(); 2],
            full: vec![source; 20],
            checkpoint: None,
            attempts: vec![],
            cleared: false,
            exhausted: true,
        }
    }
}
