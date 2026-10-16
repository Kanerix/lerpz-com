use std::collections::{BTreeMap, btree_map};

use axum::{Json, extract::State, http::StatusCode};
use lerpz_ai::gateway::{Model, ModelListing as _, UpstreamError, litellm::Provider};
use lerpz_axum::{
    middleware::azure::AzureAccessToken,
    problem::{HandlerResult, Problem, ProblemSchema},
};
use serde_json::json;

use crate::{
    oapi::MODELS_TAG,
    state::{AppState, DatabasePool, OpenAI},
};

use super::ModelResponse;

#[utoipa::path(
    method(post),
    path = "/provision",
    operation_id = "provision_models",
    tag = MODELS_TAG,
    summary = "Provision models from LiteLLM",
    description = "Adds missing models and refreshes known metadata for matching provider and \
        deployment names. Preserves model IDs, unrelated settings and database-only models. \
        Requires the admin role. Only models visible to the API's LiteLLM key are provisioned. \
        No models are deleted. \
        Returns the provisioned models, ordered by provider and deployment name.",
    responses(
        (
            status = OK,
            description = "The provisioned models",
            body = Vec<ModelResponse>
        ),
        (
            status = UNAUTHORIZED,
            description = "Missing or invalid authentication token",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
        (
            status = FORBIDDEN,
            description = "The authenticated user does not have the admin role",
            body = ProblemSchema,
            content_type = "application/problem+json"
        ),
        (
            status = BAD_GATEWAY,
            description = "LiteLLM model discovery failed or returned invalid metadata",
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
    State(client): State<OpenAI>,
) -> HandlerResult<Json<Vec<ModelResponse>>> {
    if !token.has_role("Lerpz.Admin") {
        return Err(Problem::forbidden());
    }

    let models = Provider
        .list_models(&client)
        .await
        .map_err(discovery_problem)?;

    tracing::info!(models = models.len(), "provisioning model catalogue");
    let models = provision(&database, models).await?;

    Ok(Json(models))
}

fn discovery_problem(error: UpstreamError) -> Problem {
    Problem::new(
        StatusCode::BAD_GATEWAY,
        "Bad Gateway",
        "The LiteLLM model catalogue could not be provisioned.",
    )
    .with_error(error)
}

fn catalogue_models(models: Vec<Model>) -> Result<Vec<Model>, UpstreamError> {
    let mut catalogue = BTreeMap::<(String, String), Model>::new();
    for mut model in models {
        model.output_modalities = match model.mode.as_deref() {
            Some("chat" | "completion" | "responses" | "image_generation" | "video_generation") => {
                model.output_modalities
            }
            Some(_) => Some(Vec::new()),
            None => None,
        };
        let provider = model.provider.get_or_insert_with(|| "unknown".to_string());
        for value in [
            Some(model.name.as_str()),
            Some(provider.as_str()),
            model.display_name.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            if value.trim().is_empty() || value.chars().count() > 255 {
                return Err(UpstreamError::provider(
                    "LiteLLM model names and providers must contain 1 to 255 characters.",
                ));
            }
        }
        let key = (provider.clone(), model.name.clone());
        match catalogue.entry(key) {
            btree_map::Entry::Vacant(entry) => {
                entry.insert(model);
            }
            btree_map::Entry::Occupied(mut entry) => {
                let existing = entry.get_mut();
                existing.display_name = match (existing.display_name.take(), model.display_name) {
                    (Some(existing_name), Some(name)) if existing_name != name => {
                        Some(existing.name.clone())
                    }
                    (existing_name, name) => existing_name.or(name),
                };
                existing.description = match (existing.description.take(), model.description) {
                    (Some(existing_description), Some(description))
                        if existing_description != description =>
                    {
                        Some(String::new())
                    }
                    (existing_description, description) => existing_description.or(description),
                };
                existing.supports_reasoning =
                    match (existing.supports_reasoning, model.supports_reasoning) {
                        (Some(false), _) | (_, Some(false)) => Some(false),
                        (Some(true), Some(true)) => Some(true),
                        _ => None,
                    };
                existing.output_modalities =
                    match (existing.output_modalities.take(), model.output_modalities) {
                        (Some(mut existing), Some(modalities)) => {
                            existing.retain(|modality| modalities.contains(modality));
                            Some(existing)
                        }
                        _ => None,
                    };
            }
        }
    }
    // Provider rows describe deployments, but the proxy routes by alias alone.
    let mut aliases = BTreeMap::<String, (bool, Vec<String>)>::new();
    for model in catalogue.values() {
        let reasoning = model.supports_reasoning == Some(true);
        let modalities = model.output_modalities.as_deref().unwrap_or_default();
        match aliases.entry(model.name.clone()) {
            btree_map::Entry::Vacant(entry) => {
                entry.insert((reasoning, modalities.to_vec()));
            }
            btree_map::Entry::Occupied(mut entry) => {
                let (common_reasoning, common_modalities) = entry.get_mut();
                *common_reasoning &= reasoning;
                common_modalities.retain(|modality| modalities.contains(modality));
            }
        }
    }
    for (_, modalities) in aliases.values_mut() {
        modalities.sort();
        modalities.dedup();
    }
    for model in catalogue.values_mut() {
        let (reasoning, modalities) = aliases.get(&model.name).expect("alias has capabilities");
        model.supports_reasoning = Some(*reasoning);
        model.output_modalities = Some(modalities.clone());
    }
    Ok(catalogue.into_values().collect())
}

async fn provision(
    database: &DatabasePool,
    models: Vec<Model>,
) -> HandlerResult<Vec<ModelResponse>> {
    let models = catalogue_models(models).map_err(discovery_problem)?;

    let mut transaction = database.begin().await?;

    let mut provisioned = Vec::with_capacity(models.len());

    for model in models {
        let settings = model
            .supports_reasoning
            .map(|reasoning| json!({ "reasoning": reasoning }))
            .unwrap_or_else(|| json!({}));
        let row = sqlx::query_as!(
            ModelResponse,
            r#"INSERT INTO models
                (display_name, description, deployment_name, provider, modalities, settings)
            VALUES (COALESCE($1, $3), $2, $3, $4, COALESCE($5, '{}'::TEXT[]), $6)
            ON CONFLICT (provider, deployment_name) DO UPDATE SET
                display_name = COALESCE($1, models.display_name),
                description = COALESCE($2, models.description),
                modalities = COALESCE($5, models.modalities),
                settings = models.settings || EXCLUDED.settings
            RETURNING
                id,
                display_name,
                description,
                deployment_name,
                provider,
                modalities,
                settings,
                created_at,
                updated_at"#,
            model.display_name.as_deref(),
            model.description.as_deref(),
            &model.name,
            model.provider.as_deref(),
            model.output_modalities.as_deref(),
            settings,
        )
        .fetch_one(&mut *transaction)
        .await?;
        provisioned.push(row);
    }

    transaction.commit().await?;

    Ok(provisioned)
}
