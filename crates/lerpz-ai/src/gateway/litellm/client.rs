use std::time::Duration;

use async_openai::config::OpenAIConfig;
use litellm_rust::{LiteLLM, ProviderConfig, ProviderKind};
use secrecy::ExposeSecret as _;

use super::{LiteLLMConfig, Result};

/// A LiteLLM proxy client for chat, images and video jobs.
///
/// Chat and images use the LiteLLM SDK. Video uses the OpenAI-compatible API
/// because the LiteLLM SDK does not expose the submitted video job identifier.
#[derive(Clone)]
pub struct Client {
    pub(super) sdk: LiteLLM,
    pub(super) media: async_openai::Client<OpenAIConfig>,
}

impl Client {
    /// Accesses the OpenAI-compatible API for operations outside the shared traits,
    /// such as non-streamed or multimodal chat completions.
    pub fn openai(&self) -> &async_openai::Client<OpenAIConfig> {
        &self.media
    }

    /// Creates both SDK clients with the same proxy URL and key.
    ///
    /// # Errors
    ///
    /// Returns an error if an HTTP client or the LiteLLM registry cannot be initialised.
    pub fn with_config(config: LiteLLMConfig) -> Result<Self> {
        let config = LiteLLMConfig::new(config.base_url, config.api_key);
        let provider = ProviderConfig::default()
            .with_kind(ProviderKind::OpenAICompatible)
            .with_base_url(&config.base_url)
            .with_api_key(config.api_key.expose_secret());
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(600))
            .build()?;
        let sdk = LiteLLM::new()?
            .with_client(http.clone())
            .with_provider("gateway", provider)
            .with_default_provider("gateway");
        let media = async_openai::Client::with_config(
            OpenAIConfig::new()
                .with_api_base(config.base_url)
                .with_api_key(config.api_key.expose_secret()),
        )
        .with_http_client(http);

        Ok(Self { sdk, media })
    }
}
