//! Native session preparation for shared request construction.
use super::super::super::{Runner, inference};
use super::super::context::Attempt;
use crate::provider::Message;
use codetether_context_request::attempt::{Host, Target};

pub(super) struct Native<'a, 'session> {
    pub runner: &'a mut Runner<'session>,
    pub attempt: &'a mut Attempt,
}
impl Host for Native<'_, '_> {
    fn target(&self) -> Target<'_> {
        Target {
            system_prompt: &self.runner.inner.model.system_prompt,
            provider: &self.runner.inner.model.provider_name,
            model: &self.runner.inner.model.model_id,
            tools: &self.runner.inner.model.advertised,
            temperature: self.runner.inner.model.temperature,
        }
    }
    fn thinking_length_retries(&self) -> u8 {
        let target = self.target();
        let progress = &self.runner.inner.progress;
        progress.thinking_length_retries(target.provider, target.model)
    }
    fn proactive(&self) -> Option<&Message> {
        self.attempt.proactive.as_ref()
    }
    async fn prepare(&mut self, extras: &mut Vec<Message>) {
        let runner = &mut *self.runner;
        if runner.greeting {
            return;
        }
        if runner.inner.session.agent != "chat" {
            super::super::super::super::step_model_restore::step_prepare::prepare_messages(
                extras,
                runner.inner.session,
                inference::prefetch(runner),
                &mut self.attempt.derived.messages,
            )
            .await;
        }
        if inference::enabled(runner) {
            inference::fit_extras(runner, &self.attempt.derived.messages, extras);
        } else {
            super::local::prepare(runner);
        }
    }
    fn history(&self) -> &[Message] {
        &self.attempt.derived.messages
    }
}
