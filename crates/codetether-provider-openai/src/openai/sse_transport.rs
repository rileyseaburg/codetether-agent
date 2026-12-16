//! Keep transport disconnects distinct from malformed model output.
use std::error::Error;
use std::io::{self, ErrorKind};

pub(super) fn message(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        return "Timed out while reading the model response".into();
    }
    if disconnected(error) {
        return "Connection closed while reading the model response. Check the inference server logs for a restart or memory pressure.".into();
    }
    error.to_string()
}

fn disconnected(mut error: &(dyn Error + 'static)) -> bool {
    loop {
        if let Some(io) = error.downcast_ref::<io::Error>()
            && matches!(
                io.kind(),
                ErrorKind::UnexpectedEof
                    | ErrorKind::ConnectionReset
                    | ErrorKind::ConnectionAborted
                    | ErrorKind::BrokenPipe
            )
        {
            return true;
        }
        let Some(source) = error.source() else {
            return false;
        };
        error = source;
    }
}

#[test]
fn only_disconnects_are_retryable() {
    for kind in [ErrorKind::UnexpectedEof, ErrorKind::ConnectionReset] {
        assert!(disconnected(&io::Error::from(kind)));
    }
    assert!(!disconnected(&io::Error::from(ErrorKind::InvalidData)));
}
