//! Validate structure and correspondence before signing or accepting observations.
use crate::{Error, ExecutionExit, ExecutionObservation, ReceiptClaims, Result, Verdict};
impl ExecutionObservation {
    pub(crate) fn check(&self, claims: &ReceiptClaims) -> Result<()> {
        if self.execution_id != claims.execution_id
            || self.observed_level != claims.proof_level
            || self.commands.is_empty()
            || self.commands.len() > 256
            || claims.artifacts.len() > 1024
            || serde_json::to_vec(self)?.len() > 262_144
        {
            return Err(Error::InvalidInput);
        }
        for command in &self.commands {
            let program_invalid = command
                .program
                .as_ref()
                .is_some_and(|value| value.trim().is_empty() || value.len() > 4096);
            if command.tool.trim().is_empty()
                || command.tool.len() > 128
                || program_invalid
                || command.arguments.len() > 256
                || command.arguments.iter().any(|value| value.len() > 8192)
                || command.started_at_ms < 0
                || command.finished_at_ms < command.started_at_ms
                || command.finished_at_ms as u64 / 1000 > claims.issued_at
                || command.arguments.iter().any(|value| value.contains('\0'))
            {
                return Err(Error::InvalidInput);
            }
            if matches!(command.exit, ExecutionExit::Code(_)) && command.program.is_none() {
                return Err(Error::InvalidInput);
            }
            if claims.verdict == Verdict::Pass
                && !matches!(
                    command.exit,
                    ExecutionExit::ToolSuccess | ExecutionExit::Code(0)
                )
            {
                return Err(Error::InvalidInput);
            }
        }
        Ok(())
    }
    pub(crate) fn output_ids(&self) -> impl Iterator<Item = crate::Digest> + '_ {
        self.commands
            .iter()
            .flat_map(|command| [command.stdout, command.stderr])
    }
}

// These checks establish representation consistency, not truth of worker text.
// Only the independent runtime may construct observations for signing.
