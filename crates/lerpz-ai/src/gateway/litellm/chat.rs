use async_openai::error::OpenAIError;
use serde::Serialize;
use serde_json::Value;
use tokio_stream::{Stream, StreamExt as _};

use crate::gateway::{
    ChatEvent, ChatGeneration, ChatMessage, ChatRequest, ChatStream, ErrorKind, UpstreamError,
    classify_error, error::classify_openai_error,
};

use super::{Client, Provider};

#[derive(Serialize)]
struct CompletionRequest {
    model: String,
    messages: Vec<CompletionMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_effort: Option<&'static str>,
    stream: bool,
}

#[derive(Serialize)]
struct CompletionMessage {
    role: &'static str,
    content: String,
}

impl ChatGeneration for Provider {
    type Client = Client;

    async fn generate_chat(
        &self,
        client: &Self::Client,
        request: ChatRequest,
    ) -> Result<ChatStream, UpstreamError> {
        // Typed SDK chunks omit provider-specific reasoning fields.
        let stream = client
            .openai()
            .chat()
            .create_stream_byot::<_, Value>(create_request(request))
            .await
            .map_err(classify_openai_error)?;

        Ok(chat_events(stream))
    }
}

fn create_request(request: ChatRequest) -> CompletionRequest {
    CompletionRequest {
        model: request.model,
        messages: request
            .messages
            .into_iter()
            .map(|message| match message {
                ChatMessage::User(content) => CompletionMessage {
                    role: "user",
                    content,
                },
                ChatMessage::Assistant(content) => CompletionMessage {
                    role: "assistant",
                    content,
                },
            })
            .collect(),
        user: request.user,
        reasoning_effort: request.reasoning.as_deref().map(reasoning_effort),
        stream: true,
    }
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

fn chat_events(
    mut stream: impl Stream<Item = Result<Value, OpenAIError>> + Send + Unpin + 'static,
) -> ChatStream {
    Box::pin(async_stream::stream! {
        let mut refusal = String::new();
        while let Some(chunk) = stream.next().await {
            let chunk = match chunk {
                Ok(chunk) => chunk,
                Err(error) => {
                    yield Err(classify_openai_error(error));
                    return;
                }
            };

            if chunk.get("error").is_some_and(|error| !error.is_null()) {
                yield Err(classify_error(&chunk.to_string()));
                return;
            }

            if prompt_is_filtered(&chunk) {
                yield Ok(ChatEvent::Filtered);
                return;
            }

            let Some(choice) = chunk.get("choices")
                .and_then(Value::as_array)
                .and_then(|choices| choices.first())
            else {
                continue;
            };

            let delta = &choice["delta"];
            if let Some(fragment) = delta.get("refusal").and_then(Value::as_str) {
                refusal.push_str(fragment);
            }

            if refusal.is_empty() {
                if let Some(reasoning) = reasoning_text(delta) {
                    yield Ok(ChatEvent::Reasoning(reasoning));
                }

                if let Some(content) = delta.get("content")
                    .and_then(Value::as_str)
                    .filter(|content| !content.is_empty())
                {
                    yield Ok(ChatEvent::Message(content.to_string()));
                }
            }

            let finish_reason = choice.get("finish_reason").and_then(Value::as_str);
            if finish_reason == Some("content_filter") {
                yield Ok(ChatEvent::Filtered);
                return;
            }
            if !refusal.is_empty() && finish_reason.is_some() {
                break;
            }
        }

        if !refusal.is_empty() {
            yield Err(UpstreamError {
                kind: ErrorKind::User,
                message: refusal,
            });
        }
    })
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

fn reasoning_text(delta: &Value) -> Option<String> {
    let mut text = String::new();
    if let Some(details) = delta
        .get("reasoning_details")
        .and_then(Value::as_array)
        .filter(|details| !details.is_empty())
    {
        for detail in details {
            append_reasoning_text(detail, &mut text);
        }
    } else if let Some(reasoning) = delta
        .get("reasoning_content")
        .and_then(Value::as_str)
        .or_else(|| delta.get("reasoning").and_then(Value::as_str))
    {
        text.push_str(reasoning);
    }
    (!text.is_empty()).then_some(text)
}

fn append_reasoning_text(value: &Value, text: &mut String) {
    match value {
        Value::String(part) => text.push_str(part),
        Value::Array(parts) => {
            for part in parts {
                append_reasoning_text(part, text);
            }
        }
        Value::Object(detail) => {
            if let Some(part) = detail.get("text").or_else(|| detail.get("summary")) {
                append_reasoning_text(part, text);
            }
        }
        _ => {}
    }
}
