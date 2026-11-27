//! Redacted acknowledgment framing; parent diagnostics never cross this pipe.
use super::ACK_BYTES;
use anyhow::{Result, ensure};

/// Encode the owner's decision without copying its private error message.
/// # Arguments
/// `sequence` identifies the received operation; `accepted` follows its result.
/// # Returns
/// A fixed-size version-1 acknowledgment.
/// # Examples
/// Send `acknowledge(sequence, result.is_ok())` before handling a local error.
pub fn acknowledge(sequence: u64, accepted: bool) -> [u8; ACK_BYTES] {
    let mut bytes = [0; ACK_BYTES];
    bytes[..4].copy_from_slice(b"CTA1");
    bytes[4..12].copy_from_slice(&sequence.to_be_bytes());
    bytes[12] = u8::from(accepted);
    bytes
}

/// Require the exact successful acknowledgment for an outstanding request.
/// # Arguments
/// `bytes` is one complete response; `expected` is the sender's sequence.
/// # Returns
/// Unit only for the matching accepted operation.
/// # Errors
/// Rejects malformed, denied, mismatched, or unsupported acknowledgments.
/// # Examples
/// Do not advance a helper step until `check_acknowledgment(&bytes, seq)?`.
pub fn check_acknowledgment(bytes: &[u8; ACK_BYTES], expected: u64) -> Result<()> {
    ensure!(&bytes[..4] == b"CTA1", "REVIEW_CONTROL_VERSION_INVALID");
    ensure!(
        u64::from_be_bytes(bytes[4..12].try_into()?) == expected,
        "REVIEW_CONTROL_ACK_SEQUENCE"
    );
    ensure!(bytes[12] <= 1, "REVIEW_CONTROL_ACK_INVALID");
    ensure!(bytes[12] == 1, "REVIEW_PARENT_REFUSED");
    Ok(())
}
