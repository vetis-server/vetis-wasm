#![doc = include_str!("../README.md")]
#![deny(missing_docs)]
use crate::tokio::WasmHook;
use serde::{Deserialize, Serialize};
use vetis::{
    Str, VetisHook, VetisResult,
    errors::{ConfigError, VetisError},
    matcher::MatcherConfig,
};

#[cfg(feature = "runtime-tokio")]
/// Tokio runtime support module
pub mod tokio;

#[cfg(test)]
mod tests;

/// Builder for creating [`WasmHookConfig`] instances.
pub struct HookConfigBuilder {
    matcher: Option<Box<dyn MatcherConfig>>,
    module: Str,
}

impl HookConfigBuilder {
    /// Allow set a matcher
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn matcher<M>(mut self, matcher: M) -> Self
    where
        M: MatcherConfig + Send + Sync + 'static,
    {
        self.matcher = Some(Box::new(matcher));
        self
    }

    /// Set the path to the WASI 0.3 component to execute for each request.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn module(mut self, module: &str) -> Self {
        self.module = module.into();
        self
    }

    /// Build the [`WasmHookConfig`] with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<WasmHookConfig>` - The `WasmHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<WasmHookConfig> {
        if self.module.is_empty() {
            return Err(VetisError::config(ConfigError::hook(
                "WASM component path cannot be empty",
            )));
        }

        Ok(WasmHookConfig {
            matcher: self.matcher,
            module: self.module,
        })
    }
}

/// Configuration for a WASI 0.3 component hook.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct WasmHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    module: Str,
}

#[typetag::serde(name = "wasm")]
impl vetis::hook::HookConfig for WasmHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher.as_deref()
    }

    fn boxed_clone(&self) -> Box<dyn vetis::hook::HookConfig> {
        Box::new(self.clone())
    }

    fn boxed_hook(&self) -> Box<dyn VetisHook> {
        Box::new(WasmHook::new(self.clone()))
    }
}

impl WasmHookConfig {
    /// Creates a new [`HookConfigBuilder`].
    ///
    /// # Returns
    ///
    /// * `HookConfigBuilder` - The builder.
    pub fn builder() -> HookConfigBuilder {
        HookConfigBuilder {
            matcher: None,
            module: Str::default(),
        }
    }

    /// Returns the configured WASI component path.
    pub fn module(&self) -> &str {
        &self.module
    }
}
