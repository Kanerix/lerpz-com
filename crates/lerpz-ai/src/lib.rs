//! Shared AI helpers for Lerpz services.
//!
//! Gateway support is optional. Enable `gateway` for shared contracts, or a
//! gateway implementation, which enables those contracts automatically:

//! - `litellm`: LiteLLM proxy for chat, image and video.
//!
//! The `rig` feature enables LiteLLM and adds its `rig-core` client integration.

#[cfg(feature = "gateway")]
pub mod gateway;
