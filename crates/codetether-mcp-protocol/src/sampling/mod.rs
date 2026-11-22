//! Server-to-client model sampling messages and preferences.
//! [`CreateMessageParams`] requests a sample; [`CreateMessageResult`] carries the reply.

mod content;
mod message;
mod preferences;
mod request;

pub use content::SamplingContent;
pub use message::{CreateMessageResult, SamplingMessage};
pub use preferences::{ModelHint, ModelPreferences};
pub use request::CreateMessageParams;
