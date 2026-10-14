use std::future::Future;
use std::pin::Pin;

use tokio_stream::Stream;

use super::UpstreamError;

/// A boxed stream of image generation events.
pub type ImageStream = Pin<Box<dyn Stream<Item = Result<ImageEvent, UpstreamError>> + Send>>;

/// Parameters for an image generation request.
#[derive(Debug, Clone)]
pub struct ImageRequest {
    /// Prompt describing the desired image.
    pub prompt: String,
    /// Model (deployment name) to route the request to.
    pub model: String,
    /// Number of images to generate.
    pub amount: u8,
    /// Optional stable end-user identifier forwarded for abuse monitoring.
    pub user: Option<String>,
}

/// An event emitted while streaming image generation.
#[derive(Debug, Clone)]
pub enum ImageEvent {
    /// A partial, in-progress render.
    Partial {
        /// Base64-encoded image data.
        b64: String,
        /// Image format (e.g. `png`, `jpeg`).
        format: String,
    },
    /// The final rendered image.
    Completed {
        /// Base64-encoded image data.
        b64: String,
        /// Image format (e.g. `png`, `jpeg`).
        format: String,
    },
}

/// Streams image generation through a provider.
pub trait ImageGeneration {
    /// The client used to send requests to this provider.
    type Client;

    /// Starts streaming image generation for `request`.
    ///
    /// An error here means the request could not be started at all.
    fn generate_image(
        &self,
        client: &Self::Client,
        request: ImageRequest,
    ) -> impl Future<Output = Result<ImageStream, UpstreamError>> + Send;
}
