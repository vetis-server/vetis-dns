#![doc = include_str!("../README.md")]
#![deny(missing_docs)]
use crate::tokio::DnsHook;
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

/// Builder for creating `HookConfigBuilder` instances.
pub struct HookConfigBuilder {
    matcher: Option<Box<dyn MatcherConfig>>,
    target: Str,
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

    /// Allow set the target of the proxy path.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn target(mut self, target: &str) -> Self {
        self.target = target.into();
        self
    }

    /// Build the `DnsHookConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<DnsHookConfig>` - The `DnsHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<DnsHookConfig> {
        if self.target.is_empty() {
            return Err(VetisError::config(ConfigError::hook(
                "Target cannot be empty",
            )));
        }

        Ok(DnsHookConfig {
            matcher: self.matcher,
            target: self.target,
        })
    }
}

/// Configuration for a dns hook.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct DnsHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    target: Str,
}

#[typetag::serde(name = "dns")]
impl vetis::hook::HookConfig for DnsHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher.as_deref()
    }

    fn boxed_clone(&self) -> Box<dyn vetis::hook::HookConfig> {
        Box::new(self.clone())
    }

    fn boxed_hook(&self) -> Box<dyn VetisHook> {
        Box::new(DnsHook::new(self.clone()))
    }
}

impl DnsHookConfig {
    /// Creates a new `DnsHookConfigBuilder` with default settings.
    ///
    /// # Returns
    ///
    /// * `DnsHookConfigBuilder` - The builder.
    pub fn builder() -> HookConfigBuilder {
        HookConfigBuilder {
            matcher: None,
            target: "http://localhost:8080".into(),
        }
    }

    /// Returns the target of the proxy path.
    ///
    /// # Returns
    ///
    /// * `&str` - The target of the proxy path.
    pub fn target(&self) -> &str {
        &self.target
    }
}
