use std::future::Future;

use super::UpstreamError;

/// A routable model and the metadata exposed by its gateway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// Routing alias, preserved exactly as returned by the gateway.
    pub name: String,
    /// Human-readable label, when supplied by the gateway.
    pub display_name: Option<String>,
    /// Description, when supplied by the gateway.
    pub description: Option<String>,
    /// Upstream provider, when known.
    pub provider: Option<String>,
    /// Raw operation category, when supplied by the gateway.
    /// Distinguishes chat from operations such as audio transcription, even when
    /// both produce text. Output types alone do not imply suitability for chat.
    pub mode: Option<String>,
    /// Generated output types, not supported input types.
    /// `None` means unknown; an empty list is an explicitly empty capability set.
    pub output_modalities: Option<Vec<String>>,
    /// Whether reasoning is supported. `None` means unknown.
    pub supports_reasoning: Option<bool>,
}

/// Lists the models visible to a gateway client.
pub trait ModelListing {
    /// The client used to send requests to this provider.
    type Client;

    /// Returns the visible catalogue without deduplicating routing aliases.
    ///
    /// Transport failures and invalid catalogues are classified upstream errors.
    fn list_models(
        &self,
        client: &Self::Client,
    ) -> impl Future<Output = Result<Vec<Model>, UpstreamError>> + Send;
}
