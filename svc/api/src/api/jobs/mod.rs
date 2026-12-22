use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

mod r#await;
mod list;
mod status;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(r#await::handler))
        .routes(routes!(list::handler))
        .routes(routes!(status::handler))
}
