//! Shared AI helpers for Lerpz services.
//!
//! Gateway support is optional. Enable `gateway` for shared contracts, or a
//! gateway implementation, which enables those contracts automatically:

//! - `litellm`: LiteLLM proxy for model listing, chat, image and video.
//!
//! `gateway::ModelListing` returns routing aliases and optional metadata through
//! `gateway::Model`, without exposing gateway configuration or credentials.
//! Callers own catalogue persistence and deduplication.
//!
//! The `rig` feature enables LiteLLM and adds its `rig-core` client integration.

#[cfg(feature = "gateway")]
pub mod gateway;
