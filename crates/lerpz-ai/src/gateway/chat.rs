use std::future::Future;
use std::pin::Pin;

use tokio_stream::Stream;

use super::UpstreamError;

/// A boxed stream of chat completion events.
pub type ChatStream = Pin<Box<dyn Stream<Item = Result<ChatEvent, UpstreamError>> + Send>>;

/// A text message in a chat completion.
#[derive(Debug, Clone)]
pub enum ChatMessage {
    /// A message from the user.
    User(String),
    /// A previous reply from the assistant.
    Assistant(String),
}

/// Parameters for a streamed chat completion.
#[derive(Debug, Clone)]
pub struct ChatRequest {
    /// Model identifier in the provider's format.
    pub model: String,
    /// Conversation messages in order, including the latest user message.
    pub messages: Vec<ChatMessage>,
    /// Optional reasoning level. Unknown values fall back to `low`.
    pub reasoning: Option<String>,
    /// Optional stable end-user identifier forwarded for abuse monitoring.
    pub user: Option<String>,
}

/// An event emitted while streaming a chat completion.
#[derive(Debug, Clone)]
pub enum ChatEvent {
    /// An incremental chain-of-thought / reasoning chunk.
    Reasoning(String),
    /// An incremental answer chunk.
    Message(String),
    /// The provider's content filter blocked the response.
    Filtered,
}

/// Streams chat completions through a provider.
pub trait ChatGeneration {
    /// The client used to send requests to this provider.
    type Client;

    /// Starts streaming a chat completion for `request`.
    ///
    /// Start-up and stream failures are reported as classified upstream errors.
    fn generate_chat(
        &self,
        client: &Self::Client,
        request: ChatRequest,
    ) -> impl Future<Output = Result<ChatStream, UpstreamError>> + Send;
}
