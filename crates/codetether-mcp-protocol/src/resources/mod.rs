//! Resource discovery, reads, and stored metadata.
//! [`ResourceContents`] flattens either text or blob content into each reply.

mod contents;
mod definition;
mod metadata;
mod read;

pub use contents::{ResourceContent, ResourceContents};
pub use definition::{ListResourcesResult, McpResource};
pub use metadata::ResourceMetadata;
pub use read::{ReadResourceParams, ReadResourceResult};
