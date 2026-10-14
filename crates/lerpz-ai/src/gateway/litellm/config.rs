use secrecy::SecretString;

/// Connection settings for an OpenAI-compatible LiteLLM proxy.
#[derive(Debug, Clone)]
pub struct LiteLLMConfig {
    /// Proxy API base URL, including any API path such as `/v1`.
    pub base_url: String,
    /// Key used to authenticate requests to the proxy.
    pub api_key: SecretString,
}

impl LiteLLMConfig {
    /// Creates proxy settings, removing trailing slashes from the base URL.
    pub fn new(base_url: impl Into<String>, api_key: SecretString) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key,
        }
    }
}
