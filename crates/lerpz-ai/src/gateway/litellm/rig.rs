use rig_core::providers::openai;
use secrecy::{ExposeSecret as _, SecretString};

use super::{Error, Result};

/// Builds a Rig client using the LiteLLM proxy URL and key.
///
/// # Errors
///
/// Returns [`Error::ClientBuild`] if the HTTP client cannot be constructed.
pub fn build_client(base_url: &str, api_key: &SecretString) -> Result<openai::Client> {
    openai::Client::builder()
        .api_key(api_key.expose_secret())
        .base_url(base_url.trim_end_matches('/'))
        .build()
        .map_err(|error| Error::ClientBuild(error.to_string()))
}
