use std::future::Future;
use std::pin::Pin;

use tokio_stream::Stream;

use super::UpstreamError;

/// A boxed stream of video generation events.
pub type VideoStream = Pin<Box<dyn Stream<Item = Result<VideoEvent, UpstreamError>> + Send>>;

/// Parameters for a video generation request.
#[derive(Debug, Clone)]
pub struct VideoRequest {
    /// Prompt describing the desired video.
    pub prompt: String,
    /// Model (deployment name) to route the request to.
    pub model: String,
    /// Desired aspect ratio.
    pub aspect_ratio: Option<String>,
    /// Clip length in seconds. Accepted values depend on the provider.
    pub duration: Option<u16>,
}

/// An event emitted while a video generation job completes.
#[derive(Debug, Clone)]
pub enum VideoEvent {
    /// The finished video, ready to persist.
    Completed {
        /// The decoded video bytes.
        bytes: Vec<u8>,
        /// Container format (e.g. `mp4`).
        format: String,
        /// Output width in pixels.
        width: u32,
        /// Output height in pixels.
        height: u32,
        /// Clip length in seconds.
        duration: u32,
    },
    /// The provider only exposed a link and the asset could not be downloaded,
    /// so it cannot be persisted but can still be played by the caller.
    Link {
        /// A URL the finished video can be played from.
        url: String,
    },
}

/// A created, long-running video generation operation awaiting completion.
pub struct VideoJob {
    /// The provider's operation identifier, useful for logging.
    pub operation_name: String,
    stream: VideoStream,
}

impl VideoJob {
    /// Creates a job from the provider's operation identifier and poll stream.
    pub fn new(operation_name: String, stream: VideoStream) -> Self {
        Self {
            operation_name,
            stream,
        }
    }

    /// Polls the operation until the video is ready, then yields it.
    pub fn poll(self) -> VideoStream {
        self.stream
    }
}

/// Starts long-running video generation through a provider.
pub trait VideoGeneration {
    /// The client used to send requests to this provider.
    type Client;

    /// Creates a job for `request`. Call [`VideoJob::poll`] to await its result.
    fn generate_video(
        &self,
        client: &Self::Client,
        request: VideoRequest,
    ) -> impl Future<Output = Result<VideoJob, UpstreamError>> + Send;
}
