//! Queue mutations occur only under the short scheduler mutex.
use super::{Session, State};
impl State {
    pub(super) fn register(&mut self, name: &str) -> anyhow::Result<u64> {
        let id = self.next;
        self.next = id
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("REVIEW_TICKET_EXHAUSTED"))?;
        if let Some(session) = self
            .sessions
            .iter_mut()
            .find(|session| session.name == name)
        {
            session.tickets.push_back(id);
        } else {
            self.sessions.push_back(Session {
                name: name.into(),
                tickets: [id].into(),
            });
        }
        Ok(id)
    }

    pub(super) fn grant(&mut self, id: u64) -> bool {
        if self.available == 0
            || self
                .sessions
                .front()
                .and_then(|session| session.tickets.front())
                != Some(&id)
        {
            return false;
        }
        let mut session = self.sessions.pop_front().expect("checked front session");
        session.tickets.pop_front();
        if !session.tickets.is_empty() {
            self.sessions.push_back(session);
        }
        self.available -= 1;
        true
    }

    pub(super) fn remove(&mut self, id: u64) {
        let Some(index) = self
            .sessions
            .iter()
            .position(|session| session.tickets.contains(&id))
        else {
            return;
        };
        self.sessions[index].tickets.retain(|ticket| *ticket != id);
        if self.sessions[index].tickets.is_empty() {
            self.sessions.remove(index);
        }
    }
}
