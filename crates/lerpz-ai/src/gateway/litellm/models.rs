use async_openai::config::Config as _;
use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::Value;

use crate::gateway::{Model, ModelListing, UpstreamError, classify_error};

use super::{Client, Provider};

#[derive(Deserialize)]
struct ModelInfoResponse {
    data: Vec<ModelInfoEntry>,
}

#[derive(Deserialize)]
struct ModelInfoEntry {
    model_name: String,
    litellm_params: Option<ModelParams>,
    model_info: Option<ModelInfo>,
}

#[derive(Default, Deserialize)]
struct ModelParams {
    model: Option<String>,
    custom_llm_provider: Option<String>,
}

#[derive(Default, Deserialize)]
struct ModelInfo {
    display_name: Option<String>,
    description: Option<String>,
    litellm_provider: Option<String>,
    mode: Option<String>,
    supports_reasoning: Option<bool>,
    supported_output_modalities: Option<Vec<String>>,
    supports_audio_output: Option<bool>,
}

impl ModelListing for Provider {
    type Client = Client;

    async fn list_models(&self, client: &Self::Client) -> Result<Vec<Model>, UpstreamError> {
        let config = client.openai().config();
        let response = client
            .http
            .get(config.url("/model/info"))
            .headers(config.headers())
            .send()
            .await
            .map_err(|_| UpstreamError::provider("Could not request the model catalogue."))?;

        let status = response.status();
        let body = response
            .bytes()
            .await
            .map_err(|_| UpstreamError::provider("Could not read the model catalogue."))?;

        if !status.is_success() {
            return Err(response_error(&body, status));
        }

        let response: ModelInfoResponse =
            serde_json::from_slice(&body).map_err(|_| response_error(&body, status))?;

        response
            .data
            .into_iter()
            .map(ModelInfoEntry::into_model)
            .collect()
    }
}

impl ModelInfoEntry {
    fn into_model(self) -> Result<Model, UpstreamError> {
        if self.model_name.trim().is_empty() {
            return Err(UpstreamError::provider(
                "The provider returned a model with a blank routing alias.",
            ));
        }

        let info = self.model_info.unwrap_or_default();
        let params = self.litellm_params.unwrap_or_default();
        let output_modalities = info.output_modalities();
        let provider = info
            .litellm_provider
            .filter(|provider| !provider.trim().is_empty())
            .or_else(|| {
                params
                    .custom_llm_provider
                    .filter(|provider| !provider.trim().is_empty())
            })
            .or_else(|| {
                let (provider, model) = params.model.as_deref()?.split_once('/')?;
                (!provider.trim().is_empty() && !model.trim().is_empty())
                    .then(|| provider.to_string())
            });

        Ok(Model {
            name: self.model_name,
            display_name: info.display_name,
            description: info.description,
            provider,
            mode: info.mode,
            output_modalities,
            supports_reasoning: info.supports_reasoning,
        })
    }
}

impl ModelInfo {
    fn output_modalities(&self) -> Option<Vec<String>> {
        if let Some(modalities) = &self.supported_output_modalities {
            return Some(modalities.clone());
        }

        let modality = match self.mode.as_deref()? {
            "chat" | "completion" | "responses" => {
                let mut modalities = vec!["text".to_string()];
                if self.supports_audio_output == Some(true) {
                    modalities.push("audio".to_string());
                }
                return Some(modalities);
            }
            "image_generation" | "image_edit" => "image",
            "video_generation" => "video",
            "audio_speech" => "audio",
            "audio_transcription" => "text",
            _ => return None,
        };

        Some(vec![modality.to_string()])
    }
}

fn response_error(body: &[u8], status: StatusCode) -> UpstreamError {
    if let Ok(value) = serde_json::from_slice::<Value>(body)
        && (value
            .get("message")
            .or_else(|| value.pointer("/error/message"))
            .and_then(Value::as_str)
            .is_some()
            || value.get("html-message").and_then(Value::as_str).is_some())
    {
        return classify_error(&value.to_string());
    }

    if status.is_success() {
        UpstreamError::provider("The provider returned an invalid model catalogue.")
    } else {
        UpstreamError::provider(format!("Model listing returned HTTP {status}."))
    }
}
