use litellm_rust::ChatRequest as LiteLLMChatRequest;
use serde_json::Value;
use tokio_stream::StreamExt as _;

use crate::gateway::{
    ChatEvent, ChatGeneration, ChatMessage, ChatRequest, ChatStream, UpstreamError, classify_error,
};

use super::{Client, Provider, error::upstream_error};

impl ChatGeneration for Provider {
    type Client = Client;

    async fn generate_chat(
        &self,
        client: &Self::Client,
        request: ChatRequest,
    ) -> Result<ChatStream, UpstreamError> {
        let stream = client
            .sdk
            .stream_completion(create_request(request))
            .await
            .map_err(upstream_error)?;

        Ok(chat_events(stream))
    }
}

fn create_request(request: ChatRequest) -> LiteLLMChatRequest {
    let mut upstream = LiteLLMChatRequest::new(format!("gateway/{}", request.model));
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

fn prompt_is_filtered(raw: &Value) -> bool {
    raw.get("prompt_filter_results")
        .and_then(Value::as_array)
        .is_some_and(|results| {
            results.iter().any(|result| {
                result
                    .get("content_filter_results")
                    .and_then(Value::as_object)
                    .is_some_and(|filters| {
                        filters.values().any(|filter| {
                            filter.get("filtered").and_then(Value::as_bool) == Some(true)
                        })
                    })
            })
        })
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

            if let Some(raw) = &chunk.raw {
                if raw.get("error").is_some_and(|error| !error.is_null()) {
                    yield Err(classify_error(&raw.to_string()));
                    break;
                }
                if prompt_is_filtered(raw) {
                    yield Ok(ChatEvent::Filtered);
                    break;
                }
            }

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
