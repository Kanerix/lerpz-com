use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

mod delete;
mod start;
mod stop;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(start::handler))
        .routes(routes!(stop::handler))
        .routes(routes!(delete::handler))
}
