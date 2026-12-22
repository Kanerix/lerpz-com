use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use lerpz_axum::{
    middleware::azure::AzureAccessToken,
    problem::{HandlerResult, Problem, ProblemSchema},
};
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    jobs::{self, JobSummary},
    oapi::JOBS_TAG,
    state::{AppState, RedisConnection},
};

#[derive(Debug, Serialize, ToSchema)]
pub struct JobResponse {
    #[serde(flatten)]
    summary: JobSummary,
    /// The result at completion, or null if the job returned no value.
    result: Option<Value>,
}

#[utoipa::path(
    method(get),
    path = "/{id}",
    operation_id = "get_job",
    tag = JOBS_TAG,
    summary = "Get your job's status and result",
    description = "Returns immediately. Completed jobs include their result. \
        Failed and expired jobs include an error message.",
    params(
        ("id" = Uuid, Path, description = "The job ID returned at creation")
    ),
    responses(
        (
            status = OK,
            description = "The job's current status and result",
            body = JobResponse,
            content_type = "application/json"
        ),
        (
            status = UNAUTHORIZED,
            description = "Missing or invalid authentication token",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
        (
            status = NOT_FOUND,
            description = "No such job for this user",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            description = "The job could not be read",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
    ),
)]
#[axum::debug_handler(state = AppState)]
pub async fn handler(
    token: AzureAccessToken,
    Path(id): Path<Uuid>,
    State(redis): State<RedisConnection>,
) -> HandlerResult<Json<JobResponse>> {
    let oid = token.oid.as_deref().ok_or_else(Problem::forbidden)?;
    let record = jobs::get(&redis, id, oid)
        .await
        .map_err(|err| {
            Problem::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to read job",
                "The job status could not be retrieved.",
            )
            .with_error(err)
        })?
        .ok_or_else(|| {
            Problem::new(
                StatusCode::NOT_FOUND,
                "Job not found",
                "No job exists with that ID for this user.",
            )
        })?;

    Ok(Json(JobResponse {
        summary: record.summary,
        result: record.result,
    }))
}
