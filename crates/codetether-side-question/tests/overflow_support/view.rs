#[derive(Default)]
pub struct View {
    pub status: String,
    pub answers: Vec<String>,
    pub statuses: Vec<String>,
}
impl codetether_side_question::View for View {
    fn set_status(&mut self, status: String) {
        self.statuses.push(status.clone());
        self.status = status;
    }
    fn push_system_message(&mut self, message: String) {
        self.answers.push(message);
    }
    fn scroll_to_bottom(&mut self) {}
}
