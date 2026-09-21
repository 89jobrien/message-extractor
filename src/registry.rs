//! Registers and resolves message extractors by provider.

use crate::extractor::MessageExtractor;
use crate::providers::{
    ClaudeExtractor, CodexExtractor, CopilotExtractor, CursorExtractor, DroidExtractor,
    GeminiExtractor, OpenCodeExtractor,
};
use crate::types::Provider;
use std::collections::HashMap;
use std::sync::Arc;

/// Registry for message extractors
///
/// Provides a centralized registry for looking up extractors by provider.
/// Use [`ExtractorRegistry::builder()`] for custom configurations or
/// [`ExtractorRegistry::new()`] for the default registry with all providers.
pub struct ExtractorRegistry {
    extractors: HashMap<Provider, Arc<dyn MessageExtractor>>,
}

impl ExtractorRegistry {
    /// Create a new registry builder
    ///
    /// # Examples
    ///
    /// ```
    /// use message_extractor::{ExtractorRegistry, Provider};
    /// use message_extractor::providers::ClaudeExtractor;
    ///
    /// let registry = ExtractorRegistry::builder()
    ///     .register(Provider::Claude, ClaudeExtractor)
    ///     .build();
    ///
    /// assert!(registry.get(Provider::Claude).is_some());
    /// ```
    pub fn builder() -> RegistryBuilder {
        RegistryBuilder::new()
    }

    /// Create a registry with all default providers registered
    ///
    /// This is the standard way to create a fully-populated registry.
    /// For custom configurations, use [`ExtractorRegistry::builder()`].
    pub fn new() -> Self {
        Self::builder()
            .register(Provider::Claude, ClaudeExtractor)
            .register(Provider::Codex, CodexExtractor)
            .register(Provider::Copilot, CopilotExtractor)
            .register(Provider::Gemini, GeminiExtractor)
            .register(Provider::OpenCode, OpenCodeExtractor)
            .register(Provider::Droid, DroidExtractor)
            .register(Provider::Cursor, CursorExtractor)
            .build()
    }

    /// Get an extractor for a specific provider
    ///
    /// Returns `None` if the provider is not registered.
    pub fn get(&self, provider: Provider) -> Option<Arc<dyn MessageExtractor>> {
        self.extractors.get(&provider).cloned()
    }

    /// Check if a provider is registered
    #[allow(dead_code)] // Used in tests and by downstream crates
    pub fn has(&self, provider: Provider) -> bool {
        self.extractors.contains_key(&provider)
    }

    /// Get the number of registered providers
    pub fn len(&self) -> usize {
        self.extractors.len()
    }

    /// Check if the registry is empty
    pub fn is_empty(&self) -> bool {
        self.extractors.is_empty()
    }
}

impl Default for ExtractorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder for creating custom extractor registries
///
/// Allows flexible registration of extractors for testing or
/// custom configurations.
///
/// # Examples
///
/// ```
/// use message_extractor::{ExtractorRegistry, Provider};
/// use message_extractor::providers::{ClaudeExtractor, CodexExtractor};
///
/// // Custom registry with only specific providers
/// let registry = ExtractorRegistry::builder()
///     .register(Provider::Claude, ClaudeExtractor)
///     .register(Provider::Codex, CodexExtractor)
///     .build();
///
/// assert_eq!(registry.len(), 2);
/// ```
pub struct RegistryBuilder {
    extractors: HashMap<Provider, Arc<dyn MessageExtractor>>,
}

impl RegistryBuilder {
    /// Create a new empty registry builder
    fn new() -> Self {
        Self {
            extractors: HashMap::new(),
        }
    }

    /// Register an extractor for a provider
    ///
    /// If an extractor for this provider already exists, it will be replaced.
    ///
    /// # Examples
    ///
    /// ```
    /// use message_extractor::{ExtractorRegistry, Provider};
    /// use message_extractor::providers::ClaudeExtractor;
    ///
    /// let registry = ExtractorRegistry::builder()
    ///     .register(Provider::Claude, ClaudeExtractor)
    ///     .build();
    /// ```
    #[must_use]
    pub fn register<E>(mut self, provider: Provider, extractor: E) -> Self
    where
        E: MessageExtractor + 'static,
    {
        self.extractors.insert(provider, Arc::new(extractor));
        self
    }

    /// Register an already Arc-wrapped extractor
    ///
    /// Useful when you have a shared extractor instance.
    #[must_use]
    #[allow(dead_code)] // Public API — available for callers with pre-wrapped extractors
    pub fn register_arc(
        mut self,
        provider: Provider,
        extractor: Arc<dyn MessageExtractor>,
    ) -> Self {
        self.extractors.insert(provider, extractor);
        self
    }

    /// Build the registry
    ///
    /// Consumes the builder and returns the configured registry.
    pub fn build(self) -> ExtractorRegistry {
        ExtractorRegistry {
            extractors: self.extractors,
        }
    }
}

impl Default for RegistryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_pattern() {
        let registry = ExtractorRegistry::builder()
            .register(Provider::Claude, ClaudeExtractor)
            .build();

        assert!(registry.has(Provider::Claude));
        assert!(!registry.has(Provider::Codex));
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn test_default_registry_has_all_providers() {
        let registry = ExtractorRegistry::new();

        assert_eq!(registry.len(), 7);
        assert!(registry.has(Provider::Claude));
        assert!(registry.has(Provider::Codex));
        assert!(registry.has(Provider::Copilot));
        assert!(registry.has(Provider::Gemini));
        assert!(registry.has(Provider::OpenCode));
        assert!(registry.has(Provider::Droid));
        assert!(registry.has(Provider::Cursor));
    }

    #[test]
    fn test_empty_registry() {
        let registry = ExtractorRegistry::builder().build();

        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
    }
}
