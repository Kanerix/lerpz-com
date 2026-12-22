use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use lerpz_axum::{
    middleware::azure::AzureAccessToken,
    problem::{HandlerResult, Problem, ProblemSchema},
};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    jobs::{self, Error, Wait},
    oapi::JOBS_TAG,
    state::{AppState, RedisConnection},
};

#[utoipa::path(
    method(get),
    path = "/{id}/await",
    operation_id = "await_job",
    tag = JOBS_TAG,
    summary = "Wait up to 30 seconds for your job to finish",
    description = "Returns the job result directly. On 202, repeat this request \
        after the Retry-After delay. Ending the request does not cancel the job.",
    params(
        ("id" = Uuid, Path, description = "The job ID returned at creation")
    ),
    responses(
        (
            status = OK,
            description = "The job's JSON result",
            body = Value,
            content_type = "application/json"
        ),
        (
            status = ACCEPTED,
            description = "The job is still running",
            headers(
                ("Retry-After" = u32, description = "Seconds before retrying")
            )
        ),
        (
            status = NO_CONTENT,
            description = "The job completed without a result"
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
            status = GONE,
            description = "The job context expired",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            description = "The job failed or could not be read",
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
) -> HandlerResult<Response> {
    let oid = token.oid.as_deref().ok_or_else(Problem::forbidden)?;
    match jobs::wait::<Value>(&redis, id, oid).await {
        Ok(Wait::Completed(Some(result))) => Ok(Json(result).into_response()),
        Ok(Wait::Completed(None)) => Ok(StatusCode::NO_CONTENT.into_response()),
        Ok(Wait::Pending) => {
            Ok((StatusCode::ACCEPTED, [(header::RETRY_AFTER, "1")]).into_response())
        }
        Err(Error::NotFound) => Err(Problem::new(
            StatusCode::NOT_FOUND,
            "Job not found",
            "No job exists with that ID for this user.",
        )),
        Err(Error::Expired) => Err(Problem::new(
            StatusCode::GONE,
            "Job expired",
            Error::Expired.to_string(),
        )),
        Err(Error::Failed(message)) => Err(Problem::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Job failed",
            message,
        )),
        Err(err) => Err(Problem::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to read job",
            "The job result could not be retrieved.",
        )
        .with_error(err)),
    }
}
