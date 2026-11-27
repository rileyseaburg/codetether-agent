//! Fixed-size, versioned private helper frames; no model or session identity.
//!
//! [`encode`] and [`decode`] transport finite operations only. The receiving
//! owner independently enforces strict sequence ordering and assigns identity.
use crate::execution_proxy::ProxyOperation;
use anyhow::{Result, ensure};
#[path = "proxy_wire_ack.rs"]
mod ack;
pub use ack::{acknowledge, check_acknowledgment};

/// Length in bytes of every request; no variable-size allocation is necessary.
pub const REQUEST_BYTES: usize = 21;
/// Length in bytes of every acknowledgment.
pub const ACK_BYTES: usize = 13;

/// Encode one operation for the private inherited channel.
/// # Arguments
/// `sequence` is the transport counter; `operation` has no identity fields.
/// # Returns
/// A fixed-size version-1 frame in network byte order.
/// # Errors
/// Rejects zero sequence or a token count wider than the wire representation.
/// # Examples
/// Forward `encode(sequence, request.operation)?` to the parent socket.
pub fn encode(sequence: u64, operation: ProxyOperation) -> Result<[u8; REQUEST_BYTES]> {
    ensure!(sequence > 0, "REVIEW_CONTROL_SEQUENCE_INVALID");
    let (kind, tokens) = match operation {
        ProxyOperation::Ready => (1, 0),
        ProxyOperation::Usage(tokens) => (2, u64::try_from(tokens)?),
    };
    let mut bytes = [0; REQUEST_BYTES];
    bytes[..4].copy_from_slice(b"CTR1");
    bytes[4] = kind;
    bytes[5..13].copy_from_slice(&sequence.to_be_bytes());
    bytes[13..].copy_from_slice(&tokens.to_be_bytes());
    Ok(bytes)
}

/// Decode a complete bounded request, rejecting unknown versions and kinds.
/// # Arguments
/// `bytes` must have been read completely from the private channel.
/// # Returns
/// The claimed sequence and finite operation; the owner must check ordering.
/// # Errors
/// Rejects malformed version, sequence, reserved fields, or token overflow.
/// # Examples
/// Match `decode(&frame)?.1` only after comparing its sequence to the next one.
pub fn decode(bytes: &[u8; REQUEST_BYTES]) -> Result<(u64, ProxyOperation)> {
    ensure!(&bytes[..4] == b"CTR1", "REVIEW_CONTROL_VERSION_INVALID");
    let sequence = u64::from_be_bytes(bytes[5..13].try_into()?);
    let tokens = u64::from_be_bytes(bytes[13..].try_into()?);
    ensure!(sequence > 0, "REVIEW_CONTROL_SEQUENCE_INVALID");
    let operation = match bytes[4] {
        1 => {
            ensure!(tokens == 0, "REVIEW_CONTROL_RESERVED_FIELD");
            ProxyOperation::Ready
        }
        2 => ProxyOperation::Usage(usize::try_from(tokens)?),
        _ => anyhow::bail!("REVIEW_CONTROL_KIND_INVALID"),
    };
    Ok((sequence, operation))
}
