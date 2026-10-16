//! Model listing, chat, image generation and video jobs through a LiteLLM proxy.
//!
//! Configure the proxy's API URL and key, then pass the client to [`Provider`].
//! Model aliases, including aliases containing slashes, reach the proxy unchanged.
//! All generation uses the proxy's OpenAI-compatible API through `async-openai`.
//! Video returns the job identifier before polling. Images emit only completed
//! events, not partial previews. The optional `rig` feature provides a
//! `build_client` function for Rig.
//! Model listing uses `/model/info` under the configured API base and returns
//! the full visible catalogue. Deployment settings are not exposed, and aliases
//! shared by load-balanced deployments are not deduplicated.
//!
//! ```no_run
//! use lerpz_ai::gateway::{
//!     ChatGeneration, ChatMessage, ChatRequest,
//!     litellm::{Client, LiteLLMConfig, Provider},
//! };
//! use secrecy::SecretString;
//! use tokio_stream::StreamExt as _;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let api_key = SecretString::from(std::env::var("LITELLM_API_KEY")?);
//! let client = Client::with_config(LiteLLMConfig::new(
//!     "https://litellm.example.com/v1/",
//!     api_key,
//! ))?;
//! let request = ChatRequest {
//!     model: "team/chat-model".to_string(),
//!     messages: vec![ChatMessage::User("Hello".to_string())],
//!     reasoning: None,
//!     user: None,
//! };
//! let mut events = Provider.generate_chat(&client, request).await?;
//! while let Some(event) = events.next().await {
//!     println!("{:?}", event?);
//! }
//! # Ok(())
//! # }
//! ```

mod chat;
mod client;
mod config;
mod error;
mod image;
mod models;
#[cfg(feature = "rig")]
mod rig;
mod video;

pub use client::Client;
pub use config::LiteLLMConfig;
pub use error::{Error, Result};
#[cfg(feature = "rig")]
pub use rig::build_client;

/// Lists models and generates chat, completed images and pollable video jobs through LiteLLM.
#[derive(Debug, Clone, Copy, Default)]
pub struct Provider;
