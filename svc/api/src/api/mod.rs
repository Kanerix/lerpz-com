use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

mod agents;
mod chats;
mod enhance;
mod groups;
mod health;
mod images;
mod jobs;
mod models;
mod sessions;
mod settings;
mod videos;

#[cfg(debug_assertions)]
mod failure;

pub fn router() -> OpenApiRouter<AppState> {
    let router = OpenApiRouter::new()
        .nest("/groups", groups::router())
        .nest("/chats", chats::router())
        .nest("/images", images::router())
        .nest("/jobs", jobs::router())
        .nest("/videos", videos::router())
        .nest("/enhance", enhance::router())
        .nest("/models", models::router())
        .nest("/agents", agents::router())
        .nest("/agent-memory", agents::memory::router())
        .nest("/sessions", sessions::router())
        .nest("/settings", settings::router())
        .routes(routes!(health::handler));

    #[cfg(debug_assertions)]
    let router = OpenApiRouter::new()
        .routes(routes!(failure::handler))
        .merge(router);

    router
}
