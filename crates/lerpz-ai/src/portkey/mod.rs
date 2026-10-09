//! Helpers for working with the [Portkey](https://portkey.ai) AI gateway.
//!
//! Portkey forwards provider responses (and errors) largely untouched, so
//! upstreams don't share a single error schema. [`humanize_error`] collapses
//! whatever shape an error arrives in into a single human-readable line that is
//! safe to surface to end users, and [`classify_error`] additionally reports
//! whether the error was caused by the user's input (e.g. content moderation)
//! so callers can log it at an appropriate level.
//!
//! [`PortkeyConfig`] routes [`async-openai`](async_openai) requests through
//! Portkey. The optional `rig` feature also provides [`build_client`], which
//! builds a [`rig-core`](rig_core) client pointed at the gateway.
//!
//! Set `PORTKEY_BASE_URL` and `PORTKEY_API_KEY`, and use a model reference
//! whose `@provider` slug matches a saved Portkey integration:
//!
//! ```no_run
//! use async_openai::Client;
//! use lerpz_ai::{
//!     generation::{ChatGeneration, ChatMessage, ChatRequest, Family},
//!     portkey::PortkeyConfig,
//! };
//! use secrecy::SecretString;
//! use tokio_stream::StreamExt as _;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let client = Client::with_config(PortkeyConfig::new(
//!     std::env::var("PORTKEY_BASE_URL")?,
//!     SecretString::from(std::env::var("PORTKEY_API_KEY")?),
//! ));
//! let request = ChatRequest {
//!     model: "@openai/gpt-4o".to_string(),
//!     messages: vec![ChatMessage::User("Hello".to_string())],
//!     reasoning: None,
//!     user: None,
//! };
//! let mut events = Family::Default.generate_chat(&client, request).await?;
//! while let Some(event) = events.next().await {
//!     println!("{:?}", event?);
//! }
//! # Ok(())
//! # }
//! ```

mod chat;
mod config;
mod error;
mod image;
mod video;

use crate::generation::Family;
pub use crate::generation::{ErrorKind, UpstreamError, classify_error, humanize_error};
pub use config::PortkeyConfig;
pub use error::{Error, Result};

#[cfg(feature = "rig")]
mod client;

#[cfg(feature = "rig")]
pub use client::build_client;

impl Family {
    /// Resolves a model family name for Portkey routing.
    ///
    /// Unknown or unspecified families use the default behaviour.
    pub fn from_name(name: Option<&str>) -> Self {
        match name.map(str::trim) {
            Some("google") => Self::Google,
            _ => Self::Default,
        }
    }
}
