#[derive(Default)]
pub struct Input {
    pub text: String,
    pub cancelled: bool,
    pub restarted: bool,
}
impl codetether_goal_answer::InputView for Input {
    fn input(&self) -> &str {
        &self.text
    }
    fn rewrite(&mut self, text: String) {
        self.text = text;
    }
    fn status(&mut self, _: String) {}
    fn history(&mut self, _: String) {}
    fn clear(&mut self) {
        self.text.clear();
    }
    fn answer_no(&mut self) {}
    fn redraw(&mut self) {}
}
impl codetether_goal_answer::InputActions for Input {
    type Journal = super::Journal;
    fn session_id(&self) -> String {
        "session".into()
    }
    fn cancel(&mut self) {
        self.cancelled = true;
    }
    fn restart(&mut self, _: &str) {
        self.restarted = true;
    }
}
