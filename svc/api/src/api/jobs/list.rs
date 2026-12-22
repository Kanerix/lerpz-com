use axum::{Json, extract::State, http::StatusCode};
use lerpz_axum::{
    middleware::azure::AzureAccessToken,
    problem::{HandlerResult, Problem, ProblemSchema},
};

use crate::{
    jobs::{self, JobSummary},
    oapi::JOBS_TAG,
    state::{AppState, RedisConnection},
};

#[utoipa::path(
    method(get),
    path = "/",
    operation_id = "list_jobs",
    tag = JOBS_TAG,
    summary = "List your active and recently finished jobs, newest first",
    responses(
        (
            status = OK,
            description = "Your jobs",
            body = Vec<JobSummary>
        ),
        (
            status = UNAUTHORIZED,
            description = "Missing or invalid authentication token",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            description = "Could not list jobs",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
    ),
)]
#[axum::debug_handler(state = AppState)]
pub async fn handler(
    token: AzureAccessToken,
    State(redis): State<RedisConnection>,
) -> HandlerResult<Json<Vec<JobSummary>>> {
    let oid = token.oid.as_deref().ok_or_else(Problem::forbidden)?;
    jobs::list(&redis, oid).await.map(Json).map_err(|err| {
        Problem::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to list jobs",
            "Your jobs could not be retrieved.",
        )
        .with_error(err)
    })
}
