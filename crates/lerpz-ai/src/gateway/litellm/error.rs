/// The result of constructing a LiteLLM gateway client.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors encountered while constructing a LiteLLM gateway client.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An HTTP client could not be constructed.
    #[error("failed to build gateway HTTP client: {0}")]
    HttpClient(#[from] reqwest::Error),
    /// The Rig client could not be constructed.
    #[cfg(feature = "rig")]
    #[error("failed to build gateway client: {0}")]
    ClientBuild(String),
}
