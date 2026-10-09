//! Streamed chat generation with the `litellm-rust` SDK.
//!
//! Build a [`LiteLLM`] client with the providers and credentials you need, then
//! pass it to [`Provider`] via [`ChatGeneration::generate_chat`]. The SDK uses
//! `provider/model` names and currently streams OpenAI-compatible and Anthropic
//! chat models.
//!
//! Set `OPENAI_API_KEY` for the SDK's built-in OpenAI configuration:
//!
//! ```no_run
//! use lerpz_ai::{
//!     generation::{ChatGeneration, ChatMessage, ChatRequest},
//!     litellm::{LiteLLM, Provider},
//! };
//! use tokio_stream::StreamExt as _;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let client = LiteLLM::new()?;
//! let request = ChatRequest {
//!     model: "openai/gpt-4o".to_string(),
//!     messages: vec![ChatMessage::User("Hello".to_string())],
//!     reasoning: None,
//!     user: None,
//! };
//! let mut events = Provider.generate_chat(&client, request).await?;
//! while let Some(event) = events.next().await {
//!     println!("{:?}", event?);
//! }
//! # Ok(())
//! # }
//! ```

use litellm_rust::{ChatRequest as LiteLLMChatRequest, LiteLLMError};
use serde_json::Value;
use tokio_stream::StreamExt as _;

use crate::generation::{
    ChatEvent, ChatGeneration, ChatMessage, ChatRequest, ChatStream, ErrorKind, UpstreamError,
    classify_error,
};

pub use litellm_rust::LiteLLM;

/// Streams chat completions using a configured LiteLLM client.
pub struct Provider;

impl ChatGeneration for Provider {
    type Client = LiteLLM;

    async fn generate_chat(
        &self,
        client: &Self::Client,
        request: ChatRequest,
    ) -> Result<ChatStream, UpstreamError> {
        let stream = client
            .stream_completion(create_request(request))
            .await
            .map_err(upstream_error)?;

        Ok(chat_events(stream))
    }
}

fn create_request(request: ChatRequest) -> LiteLLMChatRequest {
    let mut upstream = LiteLLMChatRequest::new(request.model);
    for message in request.messages {
        upstream = match message {
            ChatMessage::User(content) => upstream.message("user", content),
            ChatMessage::Assistant(content) => upstream.message("assistant", content),
        };
    }
    upstream.user = request.user;
    upstream.reasoning_effort = request
        .reasoning
        .as_deref()
        .map(|level| Value::String(reasoning_effort(level).to_string()));
    upstream
}

fn reasoning_effort(value: &str) -> &'static str {
    match value.trim().to_ascii_lowercase().as_str() {
        "none" => "none",
        "minimal" => "minimal",
        "low" => "low",
        "medium" => "medium",
        "high" => "high",
        "xhigh" => "xhigh",
        _ => "low",
    }
}

fn upstream_error(error: LiteLLMError) -> UpstreamError {
    match error {
        LiteLLMError::Refusal { text, .. } => UpstreamError {
            kind: ErrorKind::User,
            message: text,
        },
        other => classify_error(&other.to_string()),
    }
}

fn chat_events(mut stream: litellm_rust::ChatStream) -> ChatStream {
    Box::pin(async_stream::stream! {
        while let Some(chunk) = stream.next().await {
            let chunk = match chunk {
                Ok(chunk) => chunk,
                Err(error) => {
                    yield Err(upstream_error(error));
                    break;
                }
            };

            if let Some(reasoning) = chunk.reasoning.and_then(|reasoning| reasoning.text()) {
                yield Ok(ChatEvent::Reasoning(reasoning));
            }
            if !chunk.content.is_empty() {
                yield Ok(ChatEvent::Message(chunk.content));
            }
            if chunk.raw.as_ref()
                .and_then(|raw| raw.pointer("/choices/0/finish_reason"))
                .and_then(Value::as_str) == Some("content_filter")
            {
                yield Ok(ChatEvent::Filtered);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn converts_chat_history_and_options() {
        let request = create_request(ChatRequest {
            model: "openai/gpt-4o".to_string(),
            messages: vec![
                ChatMessage::User("hello".to_string()),
                ChatMessage::Assistant("hi".to_string()),
                ChatMessage::User("how are you?".to_string()),
            ],
            reasoning: Some(" HIGH ".to_string()),
            user: Some("user-123".to_string()),
        });
        let value = serde_json::to_value(request).expect("serializable LiteLLM request");

        assert_eq!(value["model"], "openai/gpt-4o");
        assert_eq!(value["reasoning_effort"], "high");
        assert_eq!(value["user"], "user-123");
        assert_eq!(value["messages"][0]["role"], "user");
        assert_eq!(value["messages"][1]["role"], "assistant");
        assert_eq!(value["messages"][2]["content"], json!("how are you?"));
    }

    #[test]
    fn omits_optional_fields_and_defaults_unknown_reasoning() {
        let request = create_request(ChatRequest {
            model: "anthropic/claude-sonnet-4-5".to_string(),
            messages: vec![ChatMessage::User("hello".to_string())],
            reasoning: None,
            user: None,
        });
        assert!(request.reasoning_effort.is_none());
        assert!(request.user.is_none());
        assert_eq!(reasoning_effort("unknown"), "low");
    }

    #[test]
    fn treats_refusals_as_user_errors() {
        let error = upstream_error(LiteLLMError::Refusal {
            text: "content blocked".to_string(),
            usage: Default::default(),
        });
        assert!(error.is_user());
        assert_eq!(error.message, "content blocked");
    }
}
