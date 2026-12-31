use crate::{
    ollama::OllamaProvider, openai::OpenAiCompatibleProvider, BoxStream, ChatRequest, ChatResponse,
    LlmProvider, ProviderError, StreamEvent,
};
use async_trait::async_trait;
use harmony_config::{HarmonyConfig, ProviderConfig, ProviderKind};
use std::sync::{Arc, RwLock};
use tracing::{info, warn};

pub struct ProviderRouter {
    providers: RwLock<Vec<Arc<dyn LlmProvider>>>,
    /// When set, chat/stream prefer this provider and skip model-name allowlists.
    preferred: RwLock<Option<String>>,
}

impl ProviderRouter {
    pub fn from_config(config: &HarmonyConfig) -> Self {
        Self {
            providers: RwLock::new(build_providers(config)),
            preferred: RwLock::new(None),
        }
    }

    /// Rebuild provider clients after keys/config change.
    pub fn reload(&self, config: &HarmonyConfig) {
        *self.providers.write().expect("providers lock") = build_providers(config);
    }

    pub fn set_preferred_provider(&self, name: Option<&str>) {
        *self.preferred.write().expect("preferred lock") = name.map(|s| s.to_string());
    }

    pub fn preferred_provider(&self) -> Option<String> {
        self.preferred.read().expect("preferred lock").clone()
    }

    fn providers_snapshot(&self) -> Vec<Arc<dyn LlmProvider>> {
        self.providers.read().expect("providers lock").clone()
    }

    fn candidates(&self, model: &str) -> Vec<Arc<dyn LlmProvider>> {
        let providers = self.providers_snapshot();
        let preferred = self.preferred_provider();
        let mut out: Vec<Arc<dyn LlmProvider>> = Vec::new();

        if let Some(name) = preferred {
            if let Some(p) = providers
                .iter()
                .find(|p| p.name().eq_ignore_ascii_case(&name))
            {
                out.push(p.clone());
            }
        }

        for p in &providers {
            if p.supports_model(model) && !out.iter().any(|x| x.name() == p.name()) {
                out.push(p.clone());
            }
        }

        // Last resort: try every ready provider (live model IDs may not be in allowlists).
        if out.is_empty() {
            out = providers;
        }
        out
    }

    pub fn list_providers(&self) -> Vec<String> {
        self.providers_snapshot()
            .iter()
            .map(|p| p.name().to_string())
            .collect()
    }

    /// Name of the provider configured to serve `model`, or preferred / "unknown".
    pub fn provider_for_model(&self, model: &str) -> String {
        if let Some(name) = self.preferred_provider() {
            return name;
        }
        self.candidates(model)
            .into_iter()
            .next()
            .map(|p| p.name().to_string())
            .unwrap_or_else(|| "unknown".into())
    }

    /// Live model IDs from one provider (`GET /v1/models` or Ollama tags).
    /// Caps the list so the TUI picker stays navigable.
    pub async fn list_models_for(&self, name: &str) -> Result<Vec<String>, ProviderError> {
        let providers = self.providers_snapshot();
        let Some(p) = providers
            .iter()
            .find(|p| p.name().eq_ignore_ascii_case(name))
        else {
            return Err(ProviderError::Http(format!(
                "provider '{name}' is not loaded (set its API key first)"
            )));
        };
        let models = p.list_models().await?;
        Ok(truncate_models_for_picker(models))
    }

    /// Probe every loaded provider for live models.
    pub async fn probe_all_models(&self) -> Vec<(String, Result<Vec<String>, String>)> {
        let providers = self.providers_snapshot();
        let mut out = Vec::with_capacity(providers.len());
        for p in providers {
            let name = p.name().to_string();
            let result = p
                .list_models()
                .await
                .map_err(|e| e.to_string())
                .map(truncate_models_for_picker);
            out.push((name, result));
        }
        out
    }
}

/// Keep the TUI model picker responsive (OpenRouter can return 1000+ IDs).
fn truncate_models_for_picker(mut models: Vec<String>) -> Vec<String> {
    models.sort();
    models.dedup();
    const MAX: usize = 120;
    if models.len() > MAX {
        models.truncate(MAX);
    }
    models
}

fn build_providers(config: &HarmonyConfig) -> Vec<Arc<dyn LlmProvider>> {
    let mut providers: Vec<Arc<dyn LlmProvider>> = Vec::new();
    let ready = config.ready_providers();
    let list = if ready.is_empty() {
        config.enabled_providers()
    } else {
        ready
    };
    for p in list {
        if let Some(provider) = build_provider(p) {
            providers.push(provider);
        }
    }
    providers
}

fn build_provider(config: &ProviderConfig) -> Option<Arc<dyn LlmProvider>> {
    let api_key = config.api_key.clone().or_else(|| {
        config.api_key_env.as_ref().and_then(|env| {
            std::env::var(env).ok().or_else(|| match env.as_str() {
                "GITHUB_TOKEN" => std::env::var("GH_TOKEN").ok(),
                "OPENCODE_API_KEY" => std::env::var("OPENCODE_GO_API_KEY")
                    .ok()
                    .or_else(|| std::env::var("OPENCODE_ZEN_API_KEY").ok()),
                "OPENROUTER_API_KEY" => std::env::var("OR_API_KEY").ok(),
                "GEMINI_API_KEY" => std::env::var("GOOGLE_API_KEY").ok(),
                "XAI_API_KEY" => std::env::var("GROK_API_KEY").ok(),
                _ => None,
            })
        })
    });

    // Skip cloud providers with no usable key (except Ollama).
    if matches!(config.kind, ProviderKind::OpenAiCompatible)
        && api_key
            .as_ref()
            .map(|k| {
                let t = k.trim().to_ascii_lowercase();
                t.is_empty() || matches!(t.as_str(), "ollama" | "sglang" | "changeme" | "none")
            })
            .unwrap_or(true)
        && config.api_key_env.is_some()
    {
        return None;
    }

    match config.kind {
        ProviderKind::Ollama => Some(Arc::new(OllamaProvider::new(
            &config.base_url,
            config.models.clone(),
        ))),
        ProviderKind::OpenAiCompatible => Some(Arc::new(OpenAiCompatibleProvider::new(
            &config.name,
            &config.base_url,
            api_key,
            config.models.clone(),
            HarmonyConfig::expanded_provider_headers(config),
        ))),
    }
}

#[async_trait]
impl LlmProvider for ProviderRouter {
    fn name(&self) -> &str {
        "router"
    }

    fn supports_model(&self, model: &str) -> bool {
        !self.candidates(model).is_empty()
    }

    fn provider_name_for_model(&self, model: &str) -> String {
        self.provider_for_model(model)
    }

    async fn list_models(&self) -> Result<Vec<String>, ProviderError> {
        if let Some(name) = self.preferred_provider() {
            return self.list_models_for(&name).await;
        }
        let mut all = Vec::new();
        for (name, result) in self.probe_all_models().await {
            if let Ok(models) = result {
                for m in models {
                    if !all.iter().any(|x| x == &m) {
                        all.push(format!("{name}/{m}"));
                    }
                }
            }
        }
        Ok(all)
    }

    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, ProviderError> {
        let candidates = self.candidates(&request.model);
        if candidates.is_empty() {
            return Err(ProviderError::NoProviders);
        }

        let mut last_error = None;
        for provider in candidates {
            info!(provider = provider.name(), model = %request.model, "chat request");
            match provider.chat(request.clone()).await {
                Ok(resp) => return Ok(resp),
                Err(e) => {
                    warn!(provider = provider.name(), error = %e, "provider failed, trying failover");
                    last_error = Some(e);
                }
            }
        }

        Err(last_error.unwrap_or(ProviderError::NoProviders))
    }

    async fn chat_stream(
        &self,
        request: ChatRequest,
    ) -> Result<BoxStream<StreamEvent>, ProviderError> {
        let candidates = self.candidates(&request.model);
        if candidates.is_empty() {
            return Err(ProviderError::NoProviders);
        }

        let mut last_error = None;
        for provider in candidates {
            info!(provider = provider.name(), model = %request.model, "stream request");
            match provider.chat_stream(request.clone()).await {
                Ok(stream) => return Ok(stream),
                Err(e) => {
                    warn!(provider = provider.name(), error = %e, "provider failed, trying failover");
                    last_error = Some(e);
                }
            }
        }

        Err(last_error.unwrap_or(ProviderError::NoProviders))
    }
}
