//! Source identity covers transcript edits, eviction, pins and their corrections.
use crate::session::Session;
use sha2::{Digest, Sha256};
use std::io::{self, Write};

#[derive(Default)]
struct Sink(Sha256);
impl Write for Sink {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.update(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn key(session: &Session, len: usize) -> Option<[u8; 32]> {
    let mut header = Vec::new();
    codetether_context_dispatch::prepend_state_header(session, &mut header);
    let mut sink = io::BufWriter::new(Sink::default());
    serde_json::to_writer(
        &mut sink,
        &(
            session.message_offset(),
            session.messages.get(..len)?,
            session.pages.get(..len)?,
            header,
            &session.metadata.constraint_corrections,
        ),
    )
    .ok()?;
    Some(sink.into_inner().ok()?.0.finalize().into())
}
