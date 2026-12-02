//! HTTP API router for the AI agent service.

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

mod chat;

pub fn router(state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(chat::handler))
        .with_state(state)
}
