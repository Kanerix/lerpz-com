use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use image::ImageFormat;
use litellm_rust::{ImageData, ImageRequest as LiteLLMImageRequest};
use serde_json::{Map, Value};

use crate::gateway::{
    ErrorKind, ImageEvent, ImageGeneration, ImageRequest, ImageStream, UpstreamError,
    classify_error,
};

use super::{Client, Provider, error::upstream_error};

impl ImageGeneration for Provider {
    type Client = Client;

    async fn generate_image(
        &self,
        client: &Self::Client,
        request: ImageRequest,
    ) -> Result<ImageStream, UpstreamError> {
        let response = client
            .sdk
            .image_generation(create_request(request)?)
            .await
            .map_err(upstream_error)?;
        if response.images.is_empty() {
            return Err(UpstreamError::provider(
                "The image provider returned no images.",
            ));
        }

        // Asset URLs can point outside the proxy. Never reuse its authenticated clients.
        let downloads = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|error| classify_error(&error.to_string()))?;
        Ok(Box::pin(async_stream::stream! {
            for image in response.images {
                match completed_image(&downloads, image).await {
                    Ok(event) => yield Ok(event),
                    Err(error) => {
                        yield Err(error);
                        break;
                    }
                }
            }
        }))
    }
}

fn create_request(request: ImageRequest) -> Result<LiteLLMImageRequest, UpstreamError> {
    if request.amount == 0 {
        return Err(UpstreamError {
            kind: ErrorKind::User,
            message: "At least one image must be requested.".to_string(),
        });
    }
    let mut extra_body = Map::new();
    extra_body.insert(
        "output_format".to_string(),
        Value::String("png".to_string()),
    );
    if let Some(user) = request.user {
        extra_body.insert("user".to_string(), Value::String(user));
    }
    Ok(LiteLLMImageRequest {
        model: format!("gateway/{}", request.model),
        prompt: request.prompt,
        n: Some(u32::from(request.amount)),
        size: Some("1024x1024".to_string()),
        quality: Some("low".to_string()),
        background: None,
        extra_body: Some(extra_body),
    })
}

async fn completed_image(
    downloads: &reqwest::Client,
    image: ImageData,
) -> Result<ImageEvent, UpstreamError> {
    let bytes = if let Some(b64) = image.b64_json {
        BASE64.decode(b64).map_err(|_| {
            UpstreamError::provider("The image provider returned invalid base64 image data.")
        })?
    } else if let Some(url) = image.url {
        download_image(downloads, &url).await?
    } else {
        return Err(UpstreamError::provider(
            "The image provider returned no image data.",
        ));
    };
    image_event(&bytes)
}

fn image_event(bytes: &[u8]) -> Result<ImageEvent, UpstreamError> {
    let format = image::guess_format(bytes).map_err(|_| {
        UpstreamError::provider("The image provider returned unrecognised image data.")
    })?;
    let name = match format {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpeg",
        ImageFormat::WebP => "webp",
        other => {
            return Err(UpstreamError::provider(format!(
                "The image provider returned an unsupported image format: {other:?}."
            )));
        }
    };
    image::load_from_memory_with_format(bytes, format).map_err(|_| {
        UpstreamError::provider("The image provider returned malformed image data.")
    })?;
    Ok(ImageEvent::Completed {
        b64: BASE64.encode(bytes),
        format: name.to_string(),
    })
}

async fn download_image(downloads: &reqwest::Client, url: &str) -> Result<Vec<u8>, UpstreamError> {
    let response = downloads
        .get(url)
        .send()
        .await
        .map_err(|error| classify_error(&error.to_string()))?;
    let status = response.status();
    if !status.is_success() {
        let body = response
            .text()
            .await
            .map_err(|error| classify_error(&error.to_string()))?;
        return Err(classify_error(&format!(
            "Image download returned HTTP {status}: {body}"
        )));
    }
    Ok(response
        .bytes()
        .await
        .map_err(|error| classify_error(&error.to_string()))?
        .to_vec())
}
