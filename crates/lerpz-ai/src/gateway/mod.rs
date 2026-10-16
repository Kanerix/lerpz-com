//! Shared gateway contracts and optional gateway implementations.
//!
//! Gateway capabilities belong here, including generation, model catalogues,
//! request logs and costs. Gateway-specific APIs live in their implementation
//! modules. Callers own persistence and transport formatting.

mod chat;
mod error;
mod image;
mod models;
mod video;

#[cfg(feature = "litellm")]
pub mod litellm;

pub use error::{ErrorKind, UpstreamError, classify_error, humanize_error};

pub use chat::{ChatEvent, ChatGeneration, ChatMessage, ChatRequest, ChatStream};
pub use image::{ImageEvent, ImageGeneration, ImageRequest, ImageStream};
pub use models::{Model, ModelListing};
pub use video::{VideoEvent, VideoGeneration, VideoJob, VideoRequest, VideoStream};
