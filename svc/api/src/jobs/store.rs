use chrono::Utc;
use serde::Serialize;
use uuid::Uuid;

use super::{Error, JobRecord, JobStatus, JobSummary, RETENTION, Result, TIMEOUT};
use crate::state::RedisConnection;

fn key(id: Uuid) -> String {
    format!("job:{id}")
}

fn owner_key(oid: &str) -> String {
    format!("jobs:owner:{oid}")
}

pub(super) async fn register(
    redis: &RedisConnection,
    record: &JobRecord<serde_json::Value>,
) -> Result<String> {
    let payload = serde_json::to_string(record)?;
    let owner = owner_key(&record.oid);
    let ttl = (TIMEOUT + RETENTION).as_secs();
    let created = record.summary.created_at.timestamp_millis();
    let id = record.summary.id;
    redis::pipe()
        .atomic()
        .cmd("SET")
        .arg(key(id))
        .arg(&payload)
        .arg("EX")
        .arg(ttl)
        .ignore()
        .cmd("ZREMRANGEBYSCORE")
        .arg(&owner)
        .arg("-inf")
        .arg(created - (TIMEOUT + RETENTION).as_millis() as i64)
        .ignore()
        .cmd("ZADD")
        .arg(&owner)
        .arg(created)
        .arg(id.to_string())
        .ignore()
        .cmd("EXPIRE")
        .arg(&owner)
        .arg(ttl)
        .ignore()
        .query_async::<()>(&mut redis.clone())
        .await?;
    Ok(payload)
}

pub(super) async fn finish<T: Serialize>(
    redis: &RedisConnection,
    initial: &str,
    record: &JobRecord<T>,
) -> Result<bool> {
    // A reader expiring an abandoned job must not overwrite a concurrent
    // success or recreate a record that Redis has already removed.
    Ok(redis::cmd("EVAL")
        .arg(
            "if redis.call('GET', KEYS[1]) ~= ARGV[1] then return 0 end
              redis.call('SET', KEYS[1], ARGV[2], 'PXAT', ARGV[3])
              return 1",
        )
        .arg(1)
        .arg(key(record.summary.id))
        .arg(initial)
        .arg(serde_json::to_string(record)?)
        .arg(
            (record
                .summary
                .finished_at
                .unwrap_or(record.summary.expires_at)
                + RETENTION)
                .timestamp_millis(),
        )
        .query_async(&mut redis.clone())
        .await?)
}

async fn decode(
    redis: &RedisConnection,
    payload: &str,
) -> Result<Option<JobRecord<serde_json::Value>>> {
    let mut record: JobRecord<serde_json::Value> = serde_json::from_str(payload)?;
    if record.summary.status == JobStatus::InProgress && record.summary.expires_at <= Utc::now() {
        let id = record.summary.id;
        record.fail(Error::Expired);
        if !finish(redis, payload, &record).await? {
            let current: Option<String> = redis::cmd("GET")
                .arg(key(id))
                .query_async(&mut redis.clone())
                .await?;
            return Ok(current.as_deref().map(serde_json::from_str).transpose()?);
        }
        tracing::error!(%id, oid = %record.oid, "job context expired");
    }
    Ok(Some(record))
}

pub async fn get(
    redis: &RedisConnection,
    id: Uuid,
    oid: &str,
) -> Result<Option<JobRecord<serde_json::Value>>> {
    let payload: Option<String> = redis::cmd("GET")
        .arg(key(id))
        .query_async(&mut redis.clone())
        .await?;
    let Some(payload) = payload else {
        return Ok(None);
    };
    Ok(decode(redis, &payload)
        .await?
        .filter(|record| record.oid == oid))
}

pub async fn list(redis: &RedisConnection, oid: &str) -> Result<Vec<JobSummary>> {
    let owner = owner_key(oid);
    let mut conn = redis.clone();
    let ids: Vec<String> = redis::cmd("ZREVRANGE")
        .arg(&owner)
        .arg(0)
        .arg(-1)
        .query_async(&mut conn)
        .await?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let keys: Vec<_> = ids.iter().map(|id| format!("job:{id}")).collect();
    let payloads: Vec<Option<String>> = redis::cmd("MGET").arg(keys).query_async(&mut conn).await?;
    let mut jobs = Vec::new();
    let mut stale = Vec::new();
    for (id, payload) in ids.into_iter().zip(payloads) {
        let Some(payload) = payload else {
            stale.push(id);
            continue;
        };
        if let Some(record) = decode(redis, &payload).await?
            && record.oid == oid
        {
            jobs.push(record.summary);
        }
    }
    if !stale.is_empty() {
        redis::cmd("ZREM")
            .arg(owner)
            .arg(stale)
            .query_async::<()>(&mut conn)
            .await?;
    }
    Ok(jobs)
}
