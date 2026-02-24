use crate::extractor::MessageExtractor;
use crate::providers::*;
use crate::types::Provider;
use std::collections::HashMap;
use std::sync::Arc;

pub struct ExtractorRegistry {
    extractors: HashMap<Provider, Arc<dyn MessageExtractor>>,
}

impl ExtractorRegistry {
    pub fn new() -> Self {
        let mut extractors: HashMap<Provider, Arc<dyn MessageExtractor>> = HashMap::new();

        extractors.insert(Provider::Claude, Arc::new(ClaudeExtractor));
        extractors.insert(Provider::Codex, Arc::new(CodexExtractor));
        extractors.insert(Provider::Copilot, Arc::new(CopilotExtractor));
        extractors.insert(Provider::Gemini, Arc::new(GeminiExtractor));
        extractors.insert(Provider::OpenCode, Arc::new(OpenCodeExtractor));
        extractors.insert(Provider::Droid, Arc::new(DroidExtractor));
        extractors.insert(Provider::Cursor, Arc::new(CursorExtractor));

        Self { extractors }
    }

    pub fn get(&self, provider: Provider) -> Option<Arc<dyn MessageExtractor>> {
        self.extractors.get(&provider).cloned()
    }
}

impl Default for ExtractorRegistry {
    fn default() -> Self {
        Self::new()
    }
}
