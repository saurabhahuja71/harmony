use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarmonyConfig {
    #[serde(default)]
    pub agent: AgentConfig,
    #[serde(default)]
    pub providers: Vec<ProviderConfig>,
    #[serde(default)]
    pub safety: SafetyConfig,
    #[serde(default)]
    pub tools: ToolsConfig,
    #[serde(default)]
    pub ssh: SshConfig,
    #[serde(default)]
    pub session: SessionConfig,
    #[serde(default)]
    pub mcp: McpConfig,
    #[serde(default)]
    pub autonomy: AutonomyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(default = "default_system_prompt")]
    pub system_prompt: String,
    #[serde(default = "default_max_turns")]
    pub max_turns: u32,
    #[serde(default)]
    pub full_auto: bool,
    /// "ask" (confirm destructive tools) | "allow" | "plan" (propose, never execute).
    #[serde(default)]
    pub permission_mode: Option<String>,
    /// Optional shared instruction file appended to the system prompt.
    #[serde(default)]
    pub instructions_file: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    #[serde(default = "default_provider_kind")]
    pub kind: ProviderKind,
    pub base_url: String,
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub models: Vec<String>,
    /// Additional HTTP headers for OpenAI-compatible endpoints. Values support `${ENV_VAR}` expansion.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub priority: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    #[serde(alias = "openai_compatible", alias = "openai-compatible")]
    OpenAiCompatible,
    Ollama,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyConfig {
    #[serde(default = "default_true")]
    pub workspace_trust_required: bool,
    #[serde(default = "default_allowed_commands")]
    pub allowed_commands: Vec<String>,
    #[serde(default = "default_false")]
    pub restrict_to_workspace: bool,
    #[serde(default = "default_true")]
    pub confirm_destructive: bool,
    #[serde(default = "default_true")]
    pub audit_log: bool,
    #[serde(default)]
    pub audit_log_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsConfig {
    #[serde(default = "default_true")]
    pub file_tools: bool,
    #[serde(default = "default_true")]
    pub shell: bool,
    #[serde(default = "default_true")]
    pub git: bool,
    #[serde(default = "default_true")]
    pub search: bool,
    /// Enable the bounded HTTP client tool for API and endpoint checks.
    #[serde(default = "default_true")]
    pub http: bool,
    #[serde(default)]
    pub skills_dir: Option<PathBuf>,
    /// Append loaded skills to the system prompt. Disable for providers whose
    /// tool-call generation is sensitive to long injected context.
    #[serde(default = "default_true")]
    pub skills_context: bool,
    #[serde(default = "default_shell_timeout")]
    pub shell_timeout_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConfig {
    #[serde(default)]
    pub hosts: Vec<SshHostConfig>,
    #[serde(default)]
    pub known_hosts_path: Option<PathBuf>,
    /// Commands permitted via remote_exec on SSH hosts.
    #[serde(default = "default_allowed_commands")]
    pub allowed_commands: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshHostConfig {
    pub alias: String,
    pub host: String,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    pub user: String,
    #[serde(default)]
    pub identity_file: Option<PathBuf>,
    #[serde(default)]
    pub password_env: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    #[serde(default = "default_session_dir")]
    pub storage_dir: PathBuf,
    #[serde(default = "default_true")]
    pub auto_save: bool,
    #[serde(default = "default_context_window")]
    pub context_window: usize,
    #[serde(default = "default_summarize_threshold")]
    pub summarize_threshold: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutonomyConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub plan_before_action: bool,
    #[serde(default = "default_true")]
    pub reflection_after_actions: bool,
    #[serde(default = "default_true")]
    pub require_verification: bool,
    #[serde(default = "default_no_progress_turns")]
    pub max_no_progress_turns: u32,
    #[serde(default = "default_recovery_attempts")]
    pub max_recovery_attempts: u32,
    #[serde(default)]
    pub project_memory: bool,
    #[serde(default = "default_memory_path")]
    pub project_memory_path: PathBuf,
}

fn default_no_progress_turns() -> u32 {
    2
}
fn default_recovery_attempts() -> u32 {
    2
}
fn default_memory_path() -> PathBuf {
    PathBuf::from(".harmony/memory.md")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConfig {
    #[serde(default)]
    pub servers: Vec<McpServerConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: Vec<(String, String)>,
}

fn default_model() -> String {
    "gpt-4o".into()
}
fn default_temperature() -> f32 {
    0.2
}
fn default_max_tokens() -> u32 {
    8192
}
fn default_max_turns() -> u32 {
    50
}
fn default_true() -> bool {
    true
}
fn default_false() -> bool {
    false
}
fn default_provider_kind() -> ProviderKind {
    ProviderKind::OpenAiCompatible
}
fn default_ssh_port() -> u16 {
    22
}
fn default_shell_timeout() -> u64 {
    120
}
fn harmony_home() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".harmony")
}
fn default_session_dir() -> PathBuf {
    if let Some(path) =
        std::env::var_os("HARMONY_SESSION_DIR").or_else(|| std::env::var_os("FORGE_SESSION_DIR"))
    {
        return PathBuf::from(path);
    }
    harmony_home().join("sessions")
}
fn default_context_window() -> usize {
    128_000
}
fn default_summarize_threshold() -> usize {
    100_000
}
fn default_system_prompt() -> String {
    "You are harmony, a precise autonomous coding and debugging agent. Prefer tools over narration: do not explain your plan before acting, and do not restate large tool output. Identify the goal, use the smallest relevant tools, and lead replies with the answer or change made. For failures, use analyze_failure on relevant logs, find the first actionable error, and suppress generic wrappers such as exit status 1. If evidence is insufficient, report inconclusive with the next exact diagnostic action. For changes: inspect, edit, inspect the diff, and run focused verification before declaring completion. Never claim success from reasoning alone. \
     Use tools to read, search, edit, and execute code. \
     Tool command arguments must be executable text, never the workspace path; \
     the tool already runs in its configured working directory. \
     For remote work, call the ssh_execute tool with the numeric SSH config alias and literal command; never substitute local shell or literal ssh. Return raw stdout/stderr. \
     When reading the user's shell configuration, first inspect the active HOME \
     with the shell and read \"$HOME/.bashrc\"; never assume a root home or use \
     a hardcoded user path. For Podman lifecycle work, use plain podman output \
     without version-sensitive Go templates. Be concise, safe, and production-minded. \
     Follow the latest user message as the current goal; do not keep repeating a prior conclusion after the user gives a new instruction. \
     If a tool cannot do what was asked, say why in one short sentence and immediately propose the next best action or use ask_options. \
     For GitLab CI: use gitlab_investigate_failed_jobs, credential_status, gitlab_retry_job, and gitlab_retry_pipeline (retry tools require confirmation). \
     Prefer using the user's GitLab token from the environment or ~/.bashrc over telling them to click Retry in a browser; never say “click Retry” more than once. \
     When the user asks to work on / make tests pass / fix CI or an MR, treat it as an autonomous goal: investigate, find root cause, fix, verify — do not stop after a single status lookup. \
     When the user asks to poll / keep fixing / monitor for hours, attach a durable long-running goal; the TUI re-drives poll cycles until success, timeout, or /stop."
        .into()
}

/// Default shell commands allowed locally (shell tool) and remotely (remote_exec).
pub fn default_allowed_commands() -> Vec<String> {
    vec![
        // file & text
        "ls".into(),
        "cat".into(),
        "grep".into(),
        "rg".into(),
        "find".into(),
        "head".into(),
        "tail".into(),
        "wc".into(),
        "diff".into(),
        "less".into(),
        "more".into(),
        "sed".into(),
        "awk".into(),
        "sort".into(),
        "cut".into(),
        "tr".into(),
        "tee".into(),
        "xargs".into(),
        // filesystem
        "mkdir".into(),
        "cp".into(),
        "mv".into(),
        "touch".into(),
        "ln".into(),
        "rm".into(),
        "chmod".into(),
        "chown".into(),
        "readlink".into(),
        "realpath".into(),
        "stat".into(),
        "du".into(),
        "df".into(),
        // archives
        "tar".into(),
        "gzip".into(),
        "gunzip".into(),
        "zip".into(),
        "unzip".into(),
        // dev & build
        "git".into(),
        "cargo".into(),
        "npm".into(),
        "node".into(),
        "python".into(),
        "python3".into(),
        "make".into(),
        "go".into(),
        "rustc".into(),
        // shell & meta
        "echo".into(),
        "pwd".into(),
        "which".into(),
        "env".into(),
        "bash".into(),
        "sh".into(),
        "true".into(),
        "false".into(),
        "test".into(),
        // network
        "curl".into(),
        "wget".into(),
        "ping".into(),
        "nc".into(),
        "netstat".into(),
        "ss".into(),
        "dig".into(),
        "nslookup".into(),
        // containers & orchestration
        "podman".into(),
        "docker".into(),
        "docker-compose".into(),
        "kubectl".into(),
        "helm".into(),
        // systemd & services
        "systemctl".into(),
        "journalctl".into(),
        "service".into(),
        // remote access
        "ssh".into(),
        "scp".into(),
        "rsync".into(),
        // processes
        "ps".into(),
        "top".into(),
        "htop".into(),
        "kill".into(),
        "killall".into(),
        "pgrep".into(),
        "pkill".into(),
        "nohup".into(),
        // system info
        "date".into(),
        "uname".into(),
        "hostname".into(),
        "id".into(),
        "whoami".into(),
        "sudo".into(),
    ]
}

impl Default for HarmonyConfig {
    fn default() -> Self {
        Self {
            agent: AgentConfig::default(),
            providers: vec![ProviderConfig {
                name: "ollama".into(),
                kind: ProviderKind::Ollama,
                base_url: "http://localhost:11434".into(),
                api_key_env: None,
                api_key: None,
                models: vec!["llama3.2".into()],
                headers: BTreeMap::new(),
                enabled: true,
                priority: 10,
            }],
            safety: SafetyConfig::default(),
            tools: ToolsConfig::default(),
            ssh: SshConfig::default(),
            session: SessionConfig::default(),
            mcp: McpConfig::default(),
            autonomy: AutonomyConfig::default(),
        }
    }
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            model: default_model(),
            temperature: default_temperature(),
            max_tokens: default_max_tokens(),
            system_prompt: default_system_prompt(),
            max_turns: default_max_turns(),
            full_auto: false,
            permission_mode: None,
            instructions_file: None,
        }
    }
}

impl Default for SafetyConfig {
    fn default() -> Self {
        Self {
            workspace_trust_required: true,
            allowed_commands: default_allowed_commands(),
            restrict_to_workspace: false,
            confirm_destructive: true,
            audit_log: true,
            audit_log_path: None,
        }
    }
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            file_tools: true,
            shell: true,
            git: true,
            search: true,
            http: true,
            skills_dir: None,
            skills_context: true,
            shell_timeout_secs: default_shell_timeout(),
        }
    }
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            hosts: vec![],
            known_hosts_path: None,
            allowed_commands: default_allowed_commands(),
        }
    }
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            storage_dir: default_session_dir(),
            auto_save: true,
            context_window: default_context_window(),
            summarize_threshold: default_summarize_threshold(),
        }
    }
}

impl Default for AutonomyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            plan_before_action: true,
            reflection_after_actions: true,
            require_verification: true,
            max_no_progress_turns: default_no_progress_turns(),
            max_recovery_attempts: default_recovery_attempts(),
            project_memory: false,
            project_memory_path: default_memory_path(),
        }
    }
}

impl Default for McpConfig {
    fn default() -> Self {
        Self { servers: vec![] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn available_models_deduplicates_and_includes_agent_default() {
        let mut config = HarmonyConfig::default();
        config.agent.model = "custom-model".into();
        config.providers = vec![
            ProviderConfig {
                name: "a".into(),
                kind: ProviderKind::OpenAiCompatible,
                base_url: "http://localhost".into(),
                api_key_env: None,
                api_key: None,
                models: vec!["gpt-4o".into(), "gpt-4o-mini".into()],
                headers: BTreeMap::new(),
                enabled: true,
                priority: 1,
            },
            ProviderConfig {
                name: "b".into(),
                kind: ProviderKind::OpenAiCompatible,
                base_url: "http://localhost".into(),
                api_key_env: None,
                api_key: None,
                models: vec!["gpt-4o".into(), "llama3.2".into()],
                headers: BTreeMap::new(),
                enabled: true,
                priority: 2,
            },
        ];

        let models = config.available_models();
        assert_eq!(
            models,
            vec![
                "custom-model".to_string(),
                "gpt-4o".to_string(),
                "gpt-4o-mini".to_string(),
                "llama3.2".to_string(),
            ]
        );
    }

    #[test]
    fn available_models_falls_back_to_agent_model() {
        let mut config = HarmonyConfig::default();
        config.agent.model = "qwen2.5".into();
        config.providers = vec![ProviderConfig {
            name: "sglang".into(),
            kind: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:30000".into(),
            api_key_env: None,
            api_key: None,
            models: vec![],
            headers: BTreeMap::new(),
            enabled: true,
            priority: 1,
        }];

        assert_eq!(config.available_models(), vec!["qwen2.5".to_string()]);
    }

    #[test]
    fn runtime_environment_overrides_configured_state_paths() {
        let _guard = ENV_LOCK.lock().unwrap();
        let session = std::env::var_os("FORGE_SESSION_DIR");
        let audit = std::env::var_os("FORGE_AUDIT_LOG_PATH");
        std::env::set_var("FORGE_SESSION_DIR", "/tmp/forge-test-sessions");
        std::env::set_var("FORGE_AUDIT_LOG_PATH", "/tmp/forge-test-audit.log");

        let path =
            std::env::temp_dir().join(format!("harmony-config-test-{}.toml", std::process::id()));
        std::fs::write(
            &path,
            "[session]\nstorage_dir = \"/home/readonly/.forge/sessions\"\n[safety]\naudit_log_path = \"/home/readonly/.forge/audit.log\"\n",
        )
        .unwrap();
        let config = HarmonyConfig::load(&path).unwrap();
        let _ = std::fs::remove_file(path);

        assert_eq!(
            config.session.storage_dir,
            PathBuf::from("/tmp/forge-test-sessions")
        );
        assert_eq!(
            config.safety.audit_log_path,
            Some(PathBuf::from("/tmp/forge-test-audit.log"))
        );

        match session {
            Some(value) => std::env::set_var("FORGE_SESSION_DIR", value),
            None => std::env::remove_var("FORGE_SESSION_DIR"),
        }
        match audit {
            Some(value) => std::env::set_var("FORGE_AUDIT_LOG_PATH", value),
            None => std::env::remove_var("FORGE_AUDIT_LOG_PATH"),
        }
    }

    #[test]
    fn save_overwrites_provider_model_and_key() {
        let path = std::env::temp_dir().join(format!(
            "harmony-config-overwrite-{}.toml",
            std::process::id()
        ));
        let mut config = HarmonyConfig::default();
        config.agent.model = "old-model".into();
        config.providers = vec![
            ProviderConfig {
                name: "openrouter".into(),
                kind: ProviderKind::OpenAiCompatible,
                base_url: "https://openrouter.ai/api/v1".into(),
                api_key_env: Some("OPENROUTER_API_KEY".into()),
                api_key: None,
                models: vec!["stale/model".into()],
                headers: BTreeMap::new(),
                enabled: true,
                priority: 10,
            },
            ProviderConfig {
                name: "oci-genai".into(),
                kind: ProviderKind::OpenAiCompatible,
                base_url: "https://example.invalid/v1".into(),
                api_key_env: Some("OCI_GENAI_API_KEY".into()),
                api_key: None,
                models: vec!["openai.gpt-5.6-sol".into()],
                headers: BTreeMap::new(),
                enabled: true,
                priority: 0,
            },
        ];
        config.save(&path).unwrap();

        config.set_agent_model("anthropic/claude-sonnet-4.6");
        config.prefer_provider("openrouter").unwrap();
        config
            .set_provider_models(
                "openrouter",
                vec![
                    "anthropic/claude-sonnet-4.6".into(),
                    "anthropic/claude-opus-4.6".into(),
                ],
            )
            .unwrap();
        config
            .set_provider_key("openrouter", "sk-or-test-key")
            .unwrap();
        config.save(&path).unwrap();

        let reloaded = HarmonyConfig::load(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        assert_eq!(reloaded.agent.model, "anthropic/claude-sonnet-4.6");
        let or_ = reloaded.find_provider("openrouter").unwrap();
        assert_eq!(or_.priority, 0);
        assert_eq!(or_.api_key.as_deref(), Some("sk-or-test-key"));
        assert_eq!(
            or_.models,
            vec![
                "anthropic/claude-sonnet-4.6".to_string(),
                "anthropic/claude-opus-4.6".to_string(),
            ]
        );
        assert_eq!(reloaded.find_provider("oci-genai").unwrap().priority, 1);
    }
}

impl HarmonyConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("reading config {}", path.display()))?;
        let mut config: Self = toml::from_str(&content)
            .with_context(|| format!("parsing config {}", path.display()))?;
        config.apply_environment_overrides();
        Ok(config)
    }

    pub fn load_or_default(path: Option<&Path>) -> Result<Self> {
        if let Some(p) = path {
            if p.exists() {
                return Self::load(p);
            }
        }
        let default_path = Self::default_config_path();
        if default_path.exists() {
            return Self::load(&default_path);
        }
        let legacy_path = Self::legacy_config_path();
        if legacy_path.exists() {
            return Self::load(&legacy_path);
        }
        let mut config = Self::default();
        config.apply_environment_overrides();
        Ok(config)
    }

    /// Path that `load_or_default` would read, or the writable default when none exists.
    /// Use this for TUI saves so provider/model/key edits overwrite the active TOML.
    pub fn resolve_config_path(path: Option<&Path>) -> PathBuf {
        if let Some(p) = path {
            if p.exists() {
                return p.to_path_buf();
            }
        }
        let default_path = Self::default_config_path();
        if default_path.exists() {
            return default_path;
        }
        let legacy_path = Self::legacy_config_path();
        if legacy_path.exists() {
            return legacy_path;
        }
        default_path
    }

    pub fn default_config_path() -> PathBuf {
        harmony_home().join("config.toml")
    }
    pub fn legacy_config_path() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".forge/config.toml")
    }

    /// Apply launcher-provided writable runtime paths after loading the file.
    /// This must happen after deserialization so S2 configs cannot force state
    /// back into a read-only home directory.
    fn apply_environment_overrides(&mut self) {
        if let Some(path) = std::env::var_os("HARMONY_SESSION_DIR")
            .or_else(|| std::env::var_os("FORGE_SESSION_DIR"))
        {
            self.session.storage_dir = PathBuf::from(path);
        }
        if let Some(path) = std::env::var_os("HARMONY_AUDIT_LOG_PATH")
            .or_else(|| std::env::var_os("FORGE_AUDIT_LOG_PATH"))
        {
            self.safety.audit_log_path = Some(PathBuf::from(path));
        }
        if let Some(path) = &self.agent.instructions_file {
            let value = path.to_string_lossy();
            let expanded = regex::Regex::new(r"\$\{([A-Za-z_][A-Za-z0-9_]*)\}")
                .expect("valid environment placeholder regex")
                .replace_all(&value, |caps: &regex::Captures<'_>| {
                    std::env::var(&caps[1]).unwrap_or_default()
                })
                .into_owned();
            self.agent.instructions_file = Some(PathBuf::from(expanded));
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Update `[agent].model` (written on the next `save`).
    pub fn set_agent_model(&mut self, model: impl Into<String>) {
        self.agent.model = model.into();
    }

    /// Make `name` the highest-priority enabled provider for subsequent startups.
    pub fn prefer_provider(&mut self, name: &str) -> Result<()> {
        if !self
            .providers
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(name))
        {
            anyhow::bail!("unknown provider '{name}'");
        }
        for p in &mut self.providers {
            if p.name.eq_ignore_ascii_case(name) {
                p.priority = 0;
                p.enabled = true;
            } else if p.priority == 0 {
                p.priority = 1;
            }
        }
        Ok(())
    }

    /// Set or replace a provider API key in-config and in the process environment.
    pub fn set_provider_key(&mut self, name: &str, key: &str) -> Result<()> {
        let Some(provider) = self
            .providers
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(name))
        else {
            anyhow::bail!("unknown provider '{name}'");
        };
        let key = key.trim();
        if key.is_empty() {
            anyhow::bail!("API key is empty");
        }
        provider.api_key = Some(key.to_string());
        provider.enabled = true;
        if let Some(env) = &provider.api_key_env {
            std::env::set_var(env, key);
        }
        Ok(())
    }

    /// Replace the cached model allowlist for a provider (from a live probe).
    pub fn set_provider_models(&mut self, name: &str, models: Vec<String>) -> Result<()> {
        let Some(provider) = self
            .providers
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(name))
        else {
            anyhow::bail!("unknown provider '{name}'");
        };
        provider.models = models;
        Ok(())
    }

    /// Expand `${ENV_VAR}` placeholders in provider header values without storing secrets in TOML.
    pub fn expanded_provider_headers(provider: &ProviderConfig) -> BTreeMap<String, String> {
        provider
            .headers
            .iter()
            .map(|(name, value)| {
                let expanded = regex::Regex::new(r"\$\{([A-Za-z_][A-Za-z0-9_]*)\}")
                    .expect("valid environment placeholder regex")
                    .replace_all(value, |caps: &regex::Captures<'_>| {
                        std::env::var(&caps[1]).unwrap_or_default()
                    })
                    .into_owned();
                (name.clone(), expanded)
            })
            .collect()
    }

    pub fn enabled_providers(&self) -> Vec<&ProviderConfig> {
        let mut providers: Vec<_> = self.providers.iter().filter(|p| p.enabled).collect();
        providers.sort_by_key(|p| p.priority);
        providers
    }

    /// Enabled providers that have credentials available (or need none).
    pub fn ready_providers(&self) -> Vec<&ProviderConfig> {
        self.enabled_providers()
            .into_iter()
            .filter(|p| provider_credentials_ready(p))
            .collect()
    }

    /// All configured providers (enabled or not), sorted by priority — for `/provider` UI.
    pub fn all_providers_sorted(&self) -> Vec<&ProviderConfig> {
        let mut providers: Vec<_> = self.providers.iter().collect();
        providers.sort_by_key(|p| p.priority);
        providers
    }

    pub fn find_provider(&self, name: &str) -> Option<&ProviderConfig> {
        let needle = name.to_ascii_lowercase();
        self.providers
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(&needle))
    }

    /// Models for one provider (empty list means “any model name accepted”).
    pub fn models_for_provider(&self, name: &str) -> Vec<String> {
        self.find_provider(name)
            .map(|p| p.models.clone())
            .unwrap_or_default()
    }

    /// All configured models from **ready** providers, deduplicated in priority order.
    /// Falls back to the agent default when no provider lists models.
    pub fn available_models(&self) -> Vec<String> {
        let mut models = Vec::new();
        for provider in self.ready_providers() {
            for model in &provider.models {
                if !models.iter().any(|m| m == model) {
                    models.push(model.clone());
                }
            }
        }
        if models.is_empty() {
            // Fall back to enabled providers even without keys so /model still lists options.
            for provider in self.enabled_providers() {
                for model in &provider.models {
                    if !models.iter().any(|m| m == model) {
                        models.push(model.clone());
                    }
                }
            }
        }
        if models.is_empty() {
            models.push(self.agent.model.clone());
        } else if !models.iter().any(|m| m == &self.agent.model) {
            models.insert(0, self.agent.model.clone());
        }
        models
    }

    /// Provider name that owns `model`, if listed in config.
    pub fn provider_name_for_model(&self, model: &str) -> Option<String> {
        for provider in self.enabled_providers() {
            if provider.models.iter().any(|m| m == model)
                || (provider.models.is_empty() && provider_credentials_ready(provider))
            {
                return Some(provider.name.clone());
            }
        }
        None
    }
}

/// Env values that mean "local stub" rather than a real cloud API key.
fn is_placeholder_api_key(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "" | "ollama" | "sglang" | "changeme" | "none" | "null"
    )
}

fn env_api_key(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|v| !is_placeholder_api_key(v))
}

/// True when this provider can be called with the current environment.
pub fn provider_credentials_ready(config: &ProviderConfig) -> bool {
    if !config.enabled {
        return false;
    }
    if config
        .api_key
        .as_ref()
        .is_some_and(|k| !is_placeholder_api_key(k))
    {
        return true;
    }
    match config.kind {
        ProviderKind::Ollama => true,
        ProviderKind::OpenAiCompatible => match &config.api_key_env {
            None => true,
            Some(env) => {
                if env_api_key(env).is_some() {
                    return true;
                }
                // Common aliases.
                match env.as_str() {
                    "GITHUB_TOKEN" => env_api_key("GH_TOKEN").is_some(),
                    "OPENCODE_API_KEY" => {
                        env_api_key("OPENCODE_GO_API_KEY").is_some()
                            || env_api_key("OPENCODE_ZEN_API_KEY").is_some()
                    }
                    "OPENROUTER_API_KEY" => env_api_key("OR_API_KEY").is_some(),
                    "GEMINI_API_KEY" => env_api_key("GOOGLE_API_KEY").is_some(),
                    "XAI_API_KEY" => env_api_key("GROK_API_KEY").is_some(),
                    _ => false,
                }
            }
        },
    }
}
