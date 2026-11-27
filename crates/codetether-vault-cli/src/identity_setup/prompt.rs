//! Bounded line-oriented questions, injectable for offline tests.
use anyhow::{Result, ensure};
use std::io::{BufRead, Read, Write};

pub(crate) struct Prompt<R, W> {
    pub input: R,
    pub output: W,
}
impl<R: BufRead, W: Write> Prompt<R, W> {
    pub(crate) fn say(&mut self, text: &str) -> Result<()> {
        // Do not let discovered strings emit terminal control sequences.
        writeln!(
            self.output,
            "{}",
            text.chars()
                .filter(|c| !c.is_control() || *c == '\n')
                .collect::<String>()
        )?;
        Ok(())
    }
    pub fn ask(&mut self, label: &str, default: &str) -> Result<String> {
        loop {
            self.say(&format!("{label} [{default}]:"))?;
            self.output.flush()?;
            let mut line = String::new();
            let count = self.input.by_ref().take(4097).read_line(&mut line)?;
            ensure!(count > 0, "Setup cancelled: end of input");
            ensure!(count <= 4096, "Setup answer exceeds 4096 bytes");
            let value = if line.trim().is_empty() {
                default
            } else {
                line.trim()
            };
            ensure!(
                !value.chars().any(char::is_control),
                "Control characters are not allowed"
            );
            if !value.is_empty() {
                return Ok(value.to_owned());
            }
            self.say("A value is required.")?;
        }
    }
    pub fn confirm(&mut self, label: &str) -> Result<bool> {
        loop {
            match self
                .ask(&format!("{label} (yes/no)"), "no")?
                .to_ascii_lowercase()
                .as_str()
            {
                "yes" | "y" => return Ok(true),
                "no" | "n" => return Ok(false),
                _ => self.say("Please answer yes or no.")?,
            }
        }
    }
}
