/// A type alias for [`Result<T, Error>`].
///
/// Used by this module to return the same error for each [`Result`].
pub type Result<T = ()> = std::result::Result<T, Error>;

/// Errors encountered while managing background jobs.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Redis could not read or persist a job.
    #[error("job store command failed: {0}")]
    Redis(#[from] redis::RedisError),
    /// The job record or result could not be encoded or decoded.
    #[error("invalid job data: {0}")]
    Json(#[from] serde_json::Error),
    /// No retained job belongs to this caller under the requested ID.
    #[error("job not found")]
    NotFound,
    /// The store did not respond within the wait deadline.
    #[error("job status read timed out")]
    ReadTimeout,
    /// The task exceeded its execution deadline.
    #[error("The job context has expired. Please try again.")]
    Expired,
    /// The task failed with a message suitable for the user.
    #[error("{0}")]
    Failed(String),
    /// The background task panicked or was cancelled.
    #[error("job task stopped unexpectedly: {0}")]
    Task(#[from] tokio::task::JoinError),
}
