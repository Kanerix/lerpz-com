use litellm_rust::LiteLLMError;

use crate::gateway::{ErrorKind, UpstreamError, classify_error};

/// The result of constructing a LiteLLM gateway client.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors encountered while constructing a LiteLLM gateway client.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An HTTP client could not be constructed.
    #[error("failed to build gateway HTTP client: {0}")]
    HttpClient(#[from] reqwest::Error),
    /// The SDK could not initialise its HTTP client or model registry.
    #[error("failed to initialise LiteLLM client: {0}")]
    Sdk(#[from] LiteLLMError),
    /// The Rig client could not be constructed.
    #[cfg(feature = "rig")]
    #[error("failed to build gateway client: {0}")]
    ClientBuild(String),
}

pub(super) fn upstream_error(error: LiteLLMError) -> UpstreamError {
    match error {
        LiteLLMError::Refusal { text, .. } => UpstreamError {
            kind: ErrorKind::User,
            message: text,
        },
        other => classify_error(&other.to_string()),
    }
}
