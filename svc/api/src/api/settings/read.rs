use lerpz_axum::{
    middleware::azure::AzureAccessToken,
    problem::{HandlerResult, ProblemSchema},
};

use axum::{Json, extract::State};

use crate::{
    api::settings::UserSettingsResponse,
    oapi::SETTINGS_TAG,
    state::{AppState, DatabasePool},
};

#[utoipa::path(
    method(get),
    path = "/",
    operation_id = "get_settings",
    tag = SETTINGS_TAG,
    summary = "Get account settings",
    description = "Returns the authenticated user's account settings. When the \
        user has never saved any settings, the server-side defaults are \
        returned instead.",
    responses(
        (
            status = OK,
            description = "The user's account settings",
            body = UserSettingsResponse
        ),
        (
            status = UNAUTHORIZED,
            description = "Missing or invalid authentication token",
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
    State(database): State<DatabasePool>,
) -> HandlerResult<Json<UserSettingsResponse>> {
    let user_id = token.sub.as_str();

    let settings = sqlx::query_as!(
        UserSettingsResponse,
        r#"SELECT
            theme AS "theme: _",
            notify_product_updates,
            notify_activity_digest,
            notify_security_alerts
        FROM user_settings
        WHERE user_id = $1"#,
        &user_id,
    )
    .fetch_optional(&database)
    .await?;

    Ok(Json(settings.unwrap_or_default()))
}
