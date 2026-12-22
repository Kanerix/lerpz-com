//! Background jobs run in this process. Redis retains their status and results.

mod error;
mod store;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::time::{Duration, Instant, timeout_at};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::state::RedisConnection;

pub use error::{Error, Result};
pub use store::{get, list};

const TIMEOUT: Duration = Duration::from_secs(3600);
const RETENTION: Duration = Duration::from_secs(3600);
const WAIT_TIMEOUT: Duration = Duration::from_secs(300);
const POLL_INTERVAL: Duration = Duration::from_secs(1);

pub enum Wait<T> {
    Pending,
    Completed(Option<T>),
}

#[must_use = "call execute to register and start the job"]
pub struct Job<F> {
    kind: JobKind,
    oid: String,
    future: F,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    VideoGeneration,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JobRecord<T = ()> {
    #[serde(flatten)]
    pub summary: JobSummary,
    oid: String,
    pub result: Option<T>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct JobSummary {
    pub id: Uuid,
    pub kind: JobKind,
    pub status: JobStatus,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    InProgress,
    Completed,
    Failed,
    Expired,
}

impl<F> Job<F> {
    pub async fn execute<T>(self, redis: &RedisConnection) -> Result<Uuid>
    where
        F: Future<Output = Result<T>> + Send + 'static,
        T: Serialize + Send + 'static,
    {
        let id = Uuid::now_v7();
        let deadline = Instant::now() + TIMEOUT;
        let created_at = Utc::now();
        let mut record = JobRecord::<serde_json::Value> {
            summary: JobSummary {
                id,
                kind: self.kind,
                status: JobStatus::InProgress,
                created_at,
                expires_at: created_at + TIMEOUT,
                finished_at: None,
                error: None,
            },
            oid: self.oid,
            result: None,
        };
        let initial = store::register(redis, &record).await?;
        let redis = redis.clone();
        tokio::spawn(async move {
            // Keep the timeout inside the task so it drops the future rather
            // than detaching a running task when the deadline passes.
            let outcome = tokio::spawn(async move {
                let value = timeout_at(deadline, self.future)
                    .await
                    .map_err(|_| Error::Expired)??;
                Ok(serde_json::to_value(value)?)
            })
            .await
            .unwrap_or_else(|err| Err(Error::Task(err)));
            match outcome {
                Ok(value) => {
                    record.summary.status = JobStatus::Completed;
                    record.summary.finished_at = Some(Utc::now());
                    record.result = Some(value);
                }
                Err(err) => {
                    tracing::error!(
                        %id,
                        oid = %record.oid,
                        kind = ?record.summary.kind,
                        %err,
                        "background job failed"
                    );
                    record.fail(err);
                }
            }
            if let Err(err) = store::finish(&redis, &initial, &record).await {
                tracing::error!(%id, ?err, "failed to persist job outcome");
            }
        });
        Ok(id)
    }
}

impl<T> JobRecord<T> {
    fn fail(&mut self, error: Error) {
        let expired = matches!(error, Error::Expired);

        self.summary.status = if expired {
            JobStatus::Expired
        } else {
            JobStatus::Failed
        };

        self.summary.finished_at = Some(if expired {
            self.summary.expires_at
        } else {
            Utc::now()
        });

        self.summary.error = Some(match error {
            Error::Failed(message) => message,
            Error::Expired => error.to_string(),
            _ => "The job could not be completed.".to_string(),
        });
    }
}

pub fn spawn<F, T>(kind: JobKind, oid: impl Into<String>, future: F) -> Job<F>
where
    F: Future<Output = Result<T>> + Send + 'static,
    T: Serialize + Send + 'static,
{
    Job {
        kind,
        oid: oid.into(),
        future,
    }
}

/// Wait for an owned job without cancelling it when the caller stops waiting.
pub async fn wait<T: DeserializeOwned>(
    redis: &RedisConnection,
    id: Uuid,
    oid: &str,
) -> Result<Wait<T>> {
    let deadline = Instant::now() + WAIT_TIMEOUT;
    loop {
        let record = timeout_at(deadline, get(redis, id, oid))
            .await
            .map_err(|_| Error::ReadTimeout)??
            .ok_or(Error::NotFound)?;
        match record.summary.status {
            JobStatus::Completed => {
                return Ok(Wait::Completed(
                    record.result.map(serde_json::from_value).transpose()?,
                ));
            }
            JobStatus::Failed => {
                return Err(Error::Failed(
                    record
                        .summary
                        .error
                        .unwrap_or_else(|| "The job could not be completed.".to_string()),
                ));
            }
            JobStatus::Expired => return Err(Error::Expired),
            JobStatus::InProgress => {
                tokio::time::sleep_until(deadline.min(Instant::now() + POLL_INTERVAL)).await;
                if Instant::now() >= deadline {
                    return Ok(Wait::Pending);
                }
            }
        }
    }
}
