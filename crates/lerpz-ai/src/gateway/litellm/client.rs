use std::time::Duration;

use async_openai::config::OpenAIConfig;
use secrecy::ExposeSecret as _;

use super::{LiteLLMConfig, Result};

/// A LiteLLM proxy client for model listing, chat, images and video jobs.
#[derive(Clone)]
pub struct Client {
    pub(super) media: async_openai::Client<OpenAIConfig>,
    pub(super) http: reqwest::Client,
}

impl Client {
    /// Creates an OpenAI-compatible client with the proxy URL and key.
    ///
    /// # Errors
    ///
    /// Returns an error if the HTTP client cannot be constructed.
    pub fn with_config(config: LiteLLMConfig) -> Result<Self> {
        let config = LiteLLMConfig::new(config.base_url, config.api_key);
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(600))
            .build()?;
        let media = async_openai::Client::with_config(
            OpenAIConfig::new()
                .with_api_base(config.base_url)
                .with_api_key(config.api_key.expose_secret()),
        )
        .with_http_client(http.clone());

        Ok(Self { media, http })
    }

    /// Accesses the OpenAI-compatible API for operations outside the shared traits,
    /// such as non-streamed or multimodal chat completions.
    pub fn openai(&self) -> &async_openai::Client<OpenAIConfig> {
        &self.media
    }
}
