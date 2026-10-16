use std::time::Duration;

use async_openai::{config::OpenAIConfig, error::OpenAIError, traits::AsyncTryFrom};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::gateway::{
    ErrorKind, UpstreamError, VideoEvent, VideoGeneration, VideoJob, VideoRequest, VideoStream,
    classify_error, error::classify_openai_error,
};

use super::{Client, Provider};

const POLL_INTERVAL: Duration = Duration::from_secs(20);
const MAX_POLL_ATTEMPTS: usize = 90;

#[derive(Debug, Clone)]
struct CreateVideoRequest {
    model: String,
    prompt: String,
    size: String,
    seconds: u16,
}

#[derive(Debug, Deserialize)]
struct VideoResource {
    id: String,
    status: VideoStatus,
    error: Option<Value>,
    size: Option<String>,
    seconds: Option<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum VideoStatus {
    Queued,
    // OpenAI/Sora returns `in_progress`; LiteLLM's Vertex/Veo integration
    // returns `processing`.
    #[serde(alias = "processing")]
    InProgress,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Copy)]
struct VideoMetadata {
    width: u32,
    height: u32,
    duration: u32,
}

impl VideoGeneration for Provider {
    type Client = Client;

    async fn generate_video(
        &self,
        client: &Self::Client,
        request: VideoRequest,
    ) -> Result<VideoJob, UpstreamError> {
        let request = create_request(request)?;
        let (width, height) = parse_size(&request.size)?;
        let requested = VideoMetadata {
            width,
            height,
            duration: u32::from(request.seconds),
        };

        let video = client
            .media
            .videos()
            .create_byot::<_, VideoResource>(request)
            .await
            .map_err(classify_openai_error)?;

        if video.id.trim().is_empty() {
            return Err(UpstreamError::provider(
                "The video provider returned no job identifier.",
            ));
        }

        video_metadata(&video, requested)?;

        Ok(VideoJob::new(
            video.id.clone(),
            poll_video(client.media.clone(), video, requested),
        ))
    }
}

impl AsyncTryFrom<CreateVideoRequest> for reqwest::multipart::Form {
    type Error = OpenAIError;

    async fn try_from(request: CreateVideoRequest) -> Result<Self, Self::Error> {
        Ok(Self::new()
            .text("model", request.model)
            .text("prompt", request.prompt)
            .text("size", request.size)
            .text("seconds", request.seconds.to_string()))
    }
}

fn create_request(request: VideoRequest) -> Result<CreateVideoRequest, UpstreamError> {
    let size = match request.aspect_ratio.as_deref().map(str::trim) {
        None | Some("9:16" | "portrait") => "720x1280",
        Some("16:9" | "landscape") => "1280x720",
        Some(_) => {
            return Err(UpstreamError {
                kind: ErrorKind::User,
                message: "Video aspect ratio must be 9:16 or 16:9.".to_string(),
            });
        }
    };
    let seconds = request.duration.unwrap_or(8);
    if seconds == 0 {
        return Err(UpstreamError {
            kind: ErrorKind::User,
            message: "Video duration must be greater than zero.".to_string(),
        });
    }
    Ok(CreateVideoRequest {
        model: request.model,
        prompt: request.prompt,
        size: size.to_string(),
        seconds,
    })
}

fn poll_video(
    client: async_openai::Client<OpenAIConfig>,
    mut video: VideoResource,
    requested: VideoMetadata,
) -> VideoStream {
    Box::pin(async_stream::stream! {
        let operation_name = video.id.clone();
        let mut attempts = 0;
        loop {
            let metadata = match video_metadata(&video, requested) {
                Ok(metadata) => metadata,
                Err(error) => {
                    yield Err(error);
                    break;
                }
            };

            match video.status {
                VideoStatus::Completed => {
                    yield completed_video(&client, &video, metadata).await;
                    break;
                }
                VideoStatus::Failed => {
                    yield Err(match &video.error {
                        Some(Value::String(message)) => classify_error(message),
                        Some(error) => classify_error(&json!({"error": error}).to_string()),
                        None => UpstreamError::provider("Video generation failed without an error message."),
                    });
                    break;
                }
                VideoStatus::Queued | VideoStatus::InProgress => {}
            }

            if attempts >= MAX_POLL_ATTEMPTS {
                yield Err(UpstreamError::provider("Video generation timed out."));
                break;
            }

            tokio::time::sleep(POLL_INTERVAL).await;
            attempts += 1;

            video = match client.videos().retrieve_byot::<_, VideoResource>(&operation_name).await {
                Ok(video) => video,
                Err(error) => {
                    yield Err(classify_openai_error(error));
                    break;
                }
            };

            if video.id != operation_name {
                yield Err(UpstreamError::provider("The video provider returned a different job identifier."));
                break;
            }
        }
    })
}

async fn completed_video(
    client: &async_openai::Client<OpenAIConfig>,
    video: &VideoResource,
    metadata: VideoMetadata,
) -> Result<VideoEvent, UpstreamError> {
    let bytes = client
        .videos()
        .download_content(&video.id)
        .await
        .map_err(classify_openai_error)?;
    if bytes.is_empty() {
        return Err(UpstreamError::provider(
            "The video provider returned empty video content.",
        ));
    }
    Ok(VideoEvent::Completed {
        bytes: bytes.to_vec(),
        format: "mp4".to_string(),
        width: metadata.width,
        height: metadata.height,
        duration: metadata.duration,
    })
}

/// Vertex can omit output metadata, so only absent or null fields use the request values.
fn video_metadata(
    video: &VideoResource,
    requested: VideoMetadata,
) -> Result<VideoMetadata, UpstreamError> {
    let (width, height) = match &video.size {
        Some(size) => parse_size(size)?,
        None => (requested.width, requested.height),
    };

    let duration = match &video.seconds {
        Some(seconds) => parse_duration(seconds)?,
        None => requested.duration,
    };

    Ok(VideoMetadata {
        width,
        height,
        duration,
    })
}

fn parse_size(size: &str) -> Result<(u32, u32), UpstreamError> {
    size.split_once('x')
        .and_then(|(width, height)| Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?)))
        .filter(|(width, height)| *width > 0 && *height > 0)
        .ok_or_else(|| {
            UpstreamError::provider("The video provider returned an invalid video size.")
        })
}

fn parse_duration(seconds: &Value) -> Result<u32, UpstreamError> {
    let duration = match seconds {
        Value::String(seconds) => seconds.parse::<u32>().ok(),
        Value::Number(seconds) => seconds
            .as_u64()
            .and_then(|seconds| u32::try_from(seconds).ok()),
        _ => None,
    };

    duration.filter(|duration| *duration > 0).ok_or_else(|| {
        UpstreamError::provider("The video provider returned an invalid video duration.")
    })
}
