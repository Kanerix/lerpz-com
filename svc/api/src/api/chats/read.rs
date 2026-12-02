use lerpz_axum::{
    middleware::azure::AzureAccessToken,
    problem::{HandlerResult, Problem, ProblemSchema},
};

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::Utc;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    oapi::CHATS_TAG,
    state::{AppState, DatabasePool},
};

/// A single message within a conversation.
#[derive(Debug, Serialize, ToSchema)]
pub struct ConversationMessage {
    /// Unique message identifier.
    id: Uuid,
    /// Message author: `"user"` or `"assistant"`.
    role: String,
    /// Raw message text.
    content: String,
    /// Reasoning / chain-of-thought trace, when the model produced one.
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning: Option<String>,
    /// Hosting provider of the model that generated the message (assistant messages only).
    #[serde(skip_serializing_if = "Option::is_none")]
    provider: Option<String>,
    /// Timestamp when the message was created.
    created_at: chrono::DateTime<Utc>,
}

/// A conversation together with all its messages.
#[derive(Debug, Serialize, ToSchema)]
pub struct ConversationDetailResponse {
    /// Unique conversation identifier.
    id: Uuid,
    /// Conversation title.
    title: Option<String>,
    /// AI model used for this conversation.
    model: String,
    /// Whether the conversation has been archived by the user.
    archived: bool,
    /// All messages in chronological order.
    messages: Vec<ConversationMessage>,
    /// Timestamp when the conversation was created.
    created_at: chrono::DateTime<Utc>,
    /// Timestamp of the last update.
    updated_at: chrono::DateTime<Utc>,
}

#[utoipa::path(
    method(get),
    path = "/{id}",
    operation_id = "get_chat",
    tag = CHATS_TAG,
    summary = "Get a specific chat",
    description = "Returns a conversation and all its messages for the authenticated user.",
    params(
        ("id" = Uuid, Path, description = "Conversation ID"),
    ),
    responses(
        (
            status = OK,
            description = "Conversation detail with messages",
            body = ConversationDetailResponse
        ),
        (
            status = UNAUTHORIZED,
            description = "Missing or invalid authentication token",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
        (
            status = NOT_FOUND,
            description = "Conversation not found or does not belong to the authenticated user",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            description = "Unexpected server error",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
    ),
)]
#[axum::debug_handler(state = AppState)]
pub async fn handler(
    token: AzureAccessToken,
    Path(conv_id): Path<Uuid>,
    State(database): State<DatabasePool>,
) -> HandlerResult<Json<ConversationDetailResponse>> {
    let user_id = token.sub.as_str();

    let conversation = sqlx::query!(
        "SELECT id, title, model, archived, created_at, updated_at
        FROM conversations
        WHERE id = $1 AND user_id = $2",
        &conv_id,
        &user_id,
    )
    .fetch_optional(&database)
    .await?;

    let conversation = match conversation {
        Some(c) => c,
        None => {
            return Err(Problem::new(
                StatusCode::NOT_FOUND,
                "Not Found",
                "The requested conversation was not found.",
            ));
        }
    };

    let message_rows = sqlx::query!(
        "SELECT id, role AS \"role: String\", content, reasoning, provider, created_at
        FROM messages
        WHERE conversation_id = $1
        ORDER BY created_at ASC",
        &conv_id,
    )
    .fetch_all(&database)
    .await?;

    let messages = message_rows
        .into_iter()
        .map(|r| ConversationMessage {
            id: r.id,
            role: r.role,
            content: r.content,
            reasoning: r.reasoning,
            provider: r.provider,
            created_at: r.created_at.unwrap_or_default(),
        })
        .collect();

    Ok(Json(ConversationDetailResponse {
        id: conversation.id,
        title: conversation.title,
        model: conversation.model,
        archived: conversation.archived,
        messages,
        created_at: conversation.created_at.unwrap_or_default(),
        updated_at: conversation.updated_at.unwrap_or_default(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(provider: Option<&str>) -> ConversationMessage {
        ConversationMessage {
            id: Uuid::now_v7(),
            role: "assistant".to_string(),
            content: "hello".to_string(),
            reasoning: None,
            provider: provider.map(str::to_string),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn serialises_message_provider() {
        let message = message(Some("azure_ai"));
        let value = serde_json::to_value(&message).expect("message serialises");

        assert_eq!(
            value,
            serde_json::json!({
                "id": message.id,
                "role": "assistant",
                "content": "hello",
                "provider": "azure_ai",
                "created_at": message.created_at,
            }),
        );
    }

    #[test]
    fn omits_missing_message_provider() {
        let value = serde_json::to_value(message(None)).expect("message serialises");

        assert!(value.get("provider").is_none());
    }
}
