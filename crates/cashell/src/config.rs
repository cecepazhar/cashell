//! Configuration management for cashell.
//!
//! Config file: ~/.config/cashell/config.toml
//!
//! ```toml
//! [auth]
//! token = ""
//! api_base = "https://api.fathforce.com"
//!
//! [output]
//! theme = "auto"
//!
//! [products]
//! default_catalog = "fathstore"
//!
//! [deploy.coolify]
//! base_url = "https://coolify.example.com/api/v1"
//! api_token = "env:COOLIFY_API_TOKEN"
//! timeout_seconds = 60
//!
//! [deploy.apps]
//! caterm = { uuid = "caterm-app-uuid", type = "application" }
//!
//! [workspace]
//! scan_dirs = ["~/Product", "~/Project"]
//! ```

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub output: OutputConfig,
    #[serde(default)]
    pub products: ProductsConfig,
    #[serde(default)]
    pub deploy: DeployConfig,
    #[serde(default)]
    pub workspace: WorkspaceConfig,
    #[serde(default)]
    pub ai: AiConfig,
    #[serde(default)]
    pub doctor: DoctorConfig,
    #[serde(default)]
    pub persona: PersonaConfig,
    #[serde(default)]
    pub database: DatabaseConfig,
    #[serde(default)]
    pub daemon: DaemonConfig,
    #[serde(default)]
    pub uptime: UptimeConfig,
    #[serde(default)]
    pub docker: DockerConfig,
    #[serde(default)]
    pub security: SecurityConfig,
    #[serde(default)]
    pub pro: ProConfig,
    #[serde(default)]
    pub mascot: MascotConfig,
    #[serde(default)]
    pub license: LicenseConfig,
    #[serde(default)]
    pub apps: Vec<AppConfig>,
}

/// Daemon & multi-node orchestration configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonConfig {
    #[serde(default = "default_daemon_port")]
    pub port: u16,
    #[serde(default = "default_daemon_token")]
    pub token: String,
    /// Address to bind the HTTP API listener to (default: 127.0.0.1).
    /// A non-loopback bind requires a non-empty token.
    #[serde(default = "default_daemon_bind")]
    pub bind: String,
    #[serde(default = "default_daemon_interval")]
    pub interval_secs: u64,
    #[serde(default = "default_daemon_retry_threshold")]
    pub retry_threshold: u32,
    #[serde(default = "default_ssh_key_path")]
    pub ssh_key_path: String,
    #[serde(default)]
    pub telegram_bot_token: String,
    #[serde(default)]
    pub telegram_chat_id: String,
    #[serde(default = "default_nodes")]
    pub nodes: std::collections::HashMap<String, NodeConfig>,
    /// Send a Telegram alert when the CPU reaches this temperature (°C).
    /// 0 = off. Checked by the daemon every `interval_secs`.
    #[serde(default)]
    pub cpu_temp_alert_c: u32,
    #[serde(default = "default_remediation")]
    pub remediation: std::collections::HashMap<String, String>,
    /// H-10: peer addresses trusted to supply `X-Forwarded-For` /
    /// `CF-Connecting-IP` client-IP headers. Only honored when the TCP peer
    /// matches this list; otherwise the peer address is used.
    /// H-05: per-node heartbeat secrets keyed by node name (matches `daemon.nodes`
    /// keys). Stored in the user's config file; keep the config file itself at 0600.
    /// TODO(F-02): dedicated per-node secret storage/rotation.
    #[serde(default)]
    pub node_secrets: std::collections::HashMap<String, String>,
    /// H-10: peer addresses trusted to supply `X-Forwarded-For` /
    /// `CF-Connecting-IP` client-IP headers. Only honored when the TCP peer
    /// matches this list; otherwise the peer address is used.
    #[serde(default = "default_trusted_proxies")]
    pub trusted_proxies: Vec<String>,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            port: default_daemon_port(),
            token: default_daemon_token(),
            bind: default_daemon_bind(),
            interval_secs: default_daemon_interval(),
            retry_threshold: default_daemon_retry_threshold(),
            ssh_key_path: default_ssh_key_path(),
            telegram_bot_token: String::new(),
            telegram_chat_id: String::new(),
            nodes: default_nodes(),
            cpu_temp_alert_c: 0,
            remediation: default_remediation(),
            node_secrets: std::collections::HashMap::new(),
            trusted_proxies: default_trusted_proxies(),
        }
    }
}

fn default_daemon_bind() -> String {
    "127.0.0.1".to_string()
}

fn default_trusted_proxies() -> Vec<String> {
    vec!["127.0.0.1".to_string(), "::1".to_string()]
}

/// Remote node configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeConfig {
    pub ip: String,
    pub user: String,
    #[serde(default)]
    pub services: Vec<ServiceConfig>,
    /// If false, this node is marked as disabled/non-active and is skipped
    /// during probes, latencies, and fleet management.
    #[serde(default = "default_node_active")]
    pub active: bool,
    /// How CAShell logs in to this server. Old configs without this field
    /// behave as `key`.
    #[serde(default)]
    pub auth: NodeAuth,
    /// Private key path for `auth = "key"`; empty = ssh-agent / default keys.
    /// Passwords are never stored here (see `secrets.enc`).
    #[serde(default)]
    pub key_path: String,
}

/// Login method for a manually registered fleet server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeAuth {
    #[default]
    Key,
    Password,
    Tailscale,
}

impl NodeAuth {
    pub fn label(self) -> &'static str {
        match self {
            NodeAuth::Key => "key",
            NodeAuth::Password => "password",
            NodeAuth::Tailscale => "tailscale",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "key" | "k" => Some(NodeAuth::Key),
            "password" | "pass" | "p" => Some(NodeAuth::Password),
            "tailscale" | "ts" | "t" => Some(NodeAuth::Tailscale),
            _ => None,
        }
    }

    /// Next method in the cycle key → password → tailscale.
    pub fn next(self) -> Self {
        match self {
            NodeAuth::Key => NodeAuth::Password,
            NodeAuth::Password => NodeAuth::Tailscale,
            NodeAuth::Tailscale => NodeAuth::Key,
        }
    }
}

impl NodeConfig {
    /// Reject a login or host that `ssh` could read as an option (leading `-`)
    /// or that is not a plausible name. Used wherever a server is added.
    pub fn validate(&self) -> Result<(), String> {
        let word = |s: &str, extra: &[char]| {
            s.chars()
                .all(|c| c.is_ascii_alphanumeric() || extra.contains(&c))
        };
        let user_ok = !self.user.is_empty()
            && self.user.len() <= 64
            && !self.user.starts_with('-')
            && word(&self.user, &['_', '.', '-']);
        if !user_ok {
            return Err(format!(
                "invalid SSH user '{}': use letters, digits, _ . - (not starting with -)",
                self.user
            ));
        }
        let host_ok = !self.ip.is_empty()
            && self.ip.len() <= 253
            && !self.ip.starts_with('-')
            && word(&self.ip, &['.', ':', '-', '_']);
        if !host_ok {
            return Err(format!(
                "invalid host '{}': use an IP address or hostname (not starting with -)",
                self.ip
            ));
        }
        Ok(())
    }

    /// SSH port: the service named `ssh` if present, otherwise 22.
    pub fn ssh_port(&self) -> u16 {
        self.services
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case("ssh"))
            .map(|s| s.port)
            .unwrap_or(22)
    }
}

fn default_node_active() -> bool {
    true
}

/// Service configuration on a node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub name: String,
    pub port: u16,
    #[serde(default = "default_protocol")]
    pub protocol: String,
}

fn default_daemon_port() -> u16 {
    8090
}

fn default_daemon_token() -> String {
    String::new()
}

fn default_daemon_interval() -> u64 {
    60
}

fn default_daemon_retry_threshold() -> u32 {
    3
}

fn default_ssh_key_path() -> String {
    "~/.ssh/id_ed25519".to_string()
}

fn default_protocol() -> String {
    "tcp".to_string()
}

fn default_nodes() -> std::collections::HashMap<String, NodeConfig> {
    // R-05: empty default — no nodes/IPs baked into default config.
    std::collections::HashMap::new()
}

fn default_remediation() -> std::collections::HashMap<String, String> {
    std::collections::HashMap::new()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthConfig {
    pub token: Option<String>,
    pub api_base: Option<String>,
}

pub const PRESET_THEMES: &[&str] = &[
    "ca-classic",
    "tokyo-night",
    "monokai",
    "nord",
    "high-contrast",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_matrix_rain")]
    pub matrix_rain: bool,
    /// Pro: mask IPs, domains, host/user names on every tab (screen sharing).
    #[serde(default)]
    pub privacy_mode: bool,
    /// "Standard" (IP, domain, host, user) or "Strict" (+ server, container,
    /// app, monitor, site and pet names).
    #[serde(default = "default_privacy_level")]
    pub privacy_level: String,
}

pub fn default_privacy_level() -> String {
    "Standard".to_string()
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            matrix_rain: default_matrix_rain(),
            privacy_mode: false,
            privacy_level: default_privacy_level(),
        }
    }
}

pub fn default_matrix_rain() -> bool {
    true
}

fn default_theme() -> String {
    "ca-classic".to_string()
}

/// Cyberpunk Companion Mascot & Emoticon Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MascotConfig {
    #[serde(default = "default_mascot_speed")]
    pub speed: String, // "Fast", "Normal", "Slow", "Zen"
    #[serde(default = "default_mascot_sensitivity")]
    pub sensitivity: String, // "High", "Balanced", "Calm"
    #[serde(default = "default_mascot_tracking")]
    pub condition_tracking: bool,
    #[serde(default = "default_mascot_color")]
    pub color_scheme: String, // "Dynamic Reactive", "Phosphor Green", "Cyan Cyber", "Amber Retro", "Crimson Red", "Neon Violet"
    #[serde(default = "default_mascot_animation")]
    pub animation_style: String, // "Hover Bobbing", "Continuous 3D Spin", "Pulse Breathing", "Stationary"
    #[serde(default = "default_mascot_scale")]
    pub render_scale: String, // "Auto-Fit", "Large", "Standard", "Compact"
    #[serde(default = "default_matrix_speed")]
    pub matrix_speed: String, // "Fast", "Normal", "Slow"
    #[serde(default = "default_mascot_chat")]
    pub chat_avatar_enabled: bool,
}

impl Default for MascotConfig {
    fn default() -> Self {
        Self {
            speed: default_mascot_speed(),
            sensitivity: default_mascot_sensitivity(),
            condition_tracking: default_mascot_tracking(),
            color_scheme: default_mascot_color(),
            animation_style: default_mascot_animation(),
            render_scale: default_mascot_scale(),
            matrix_speed: default_matrix_speed(),
            chat_avatar_enabled: default_mascot_chat(),
        }
    }
}

pub fn default_mascot_speed() -> String {
    "Normal".to_string()
}
pub fn default_mascot_sensitivity() -> String {
    "Balanced".to_string()
}
pub fn default_mascot_tracking() -> bool {
    true
}
pub fn default_mascot_color() -> String {
    "Dynamic Reactive".to_string()
}
pub fn default_mascot_animation() -> String {
    "Hover Bobbing".to_string()
}
pub fn default_mascot_scale() -> String {
    "Auto-Fit".to_string()
}
pub fn default_matrix_speed() -> String {
    "Normal".to_string()
}
pub fn default_mascot_chat() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductsConfig {
    pub default_catalog: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeployConfig {
    pub coolify: Option<CoolifyConfig>,
    #[serde(default = "default_deploy_apps")]
    pub apps: std::collections::HashMap<String, AppDeployConfig>,
}

fn default_deploy_apps() -> std::collections::HashMap<String, AppDeployConfig> {
    // R-05: empty default — UUIDs are per-instance, never baked in.
    std::collections::HashMap::new()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoolifyConfig {
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub api_token: String,
    #[serde(default = "default_coolify_timeout")]
    pub timeout_seconds: u64,
}

fn default_coolify_timeout() -> u64 {
    120
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppDeployConfig {
    #[serde(default)]
    pub uuid: String,
    #[serde(rename = "type", default = "default_app_type")]
    pub app_type: String,
}

fn default_app_type() -> String {
    "application".to_string()
}

/// Configuration for an application managed directly by CAShell deploy engine (D-02).
/// Configured via `[[apps]]` in config.toml.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AppConfig {
    pub name: String,
    #[serde(default)]
    pub repo: String,
    #[serde(default = "default_app_branch")]
    pub branch: String,
    #[serde(default = "default_compose_path")]
    pub compose_path: String,
    /// List of secret names resolved from `SecretStore` (F-02)
    #[serde(default)]
    pub secrets: Vec<String>,
    /// Additional static environment variables
    #[serde(default)]
    pub env: std::collections::HashMap<String, String>,
}

fn default_app_branch() -> String {
    "main".to_string()
}

fn default_compose_path() -> String {
    "docker-compose.yml".to_string()
}

impl AppConfig {
    /// Resolve environment variables by reading static `env` and overlaying secrets from `SecretStore`.
    pub fn resolve_env(
        &self,
        store: Option<&crate::secrets::SecretStore>,
    ) -> std::collections::HashMap<String, String> {
        let mut resolved = self.env.clone();
        if let Some(store) = store {
            for secret_key in &self.secrets {
                if let Some(val) = store.get_secret(secret_key) {
                    resolved.insert(secret_key.clone(), val.to_string());
                }
            }
        }
        resolved
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceConfig {
    #[serde(default = "default_scan_dirs")]
    pub scan_dirs: Vec<String>,
    #[serde(default = "default_ignore_patterns")]
    pub ignore_patterns: Vec<String>,
    #[serde(default)]
    pub custom_projects: Vec<String>,
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            scan_dirs: default_scan_dirs(),
            ignore_patterns: default_ignore_patterns(),
            custom_projects: Vec::new(),
        }
    }
}

fn default_scan_dirs() -> Vec<String> {
    Vec::new()
}

fn default_ignore_patterns() -> Vec<String> {
    vec![
        "target".to_string(),
        "node_modules".to_string(),
        ".git".to_string(),
        "_archive".to_string(),
        "tmp".to_string(),
    ]
}

/// Uptime Kuma endpoint monitor configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UptimeConfig {
    /// Custom Uptime Kuma endpoint monitors added via the cockpit wizard.
    #[serde(default)]
    pub custom_monitors: Vec<UptimeMonitorConfig>,
    /// List of monitor names that have been deleted or disabled by the user.
    #[serde(default)]
    pub disabled_monitors: Vec<String>,
    /// Telegram bot token for uptime state-change alerts.
    #[serde(default)]
    pub telegram_bot_token: String,
    /// Telegram chat ID for uptime state-change alerts.
    #[serde(default)]
    pub telegram_chat_id: String,
    /// Whether Telegram notifications are enabled on status change.
    #[serde(default = "default_telegram_alerts_enabled")]
    pub telegram_alerts_enabled: bool,
    /// Outgoing heartbeat / dead-man switch configuration (U-06).
    #[serde(default)]
    pub heartbeat: HeartbeatConfig,
}

impl Default for UptimeConfig {
    fn default() -> Self {
        Self {
            custom_monitors: Vec::new(),
            disabled_monitors: Vec::new(),
            telegram_bot_token: String::new(),
            telegram_chat_id: String::new(),
            telegram_alerts_enabled: default_telegram_alerts_enabled(),
            heartbeat: HeartbeatConfig::default(),
        }
    }
}

fn default_telegram_alerts_enabled() -> bool {
    false
}

/// Outgoing heartbeat / dead-man switch configuration (U-06).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HeartbeatConfig {
    #[serde(default)]
    pub url: String,
    #[serde(default = "default_heartbeat_interval_mins")]
    pub interval_mins: u64,
}

fn default_heartbeat_interval_mins() -> u64 {
    5
}

/// A custom Uptime Kuma style endpoint monitor definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UptimeMonitorConfig {
    pub name: String,
    pub target: String,
    #[serde(default = "default_monitor_group")]
    pub group: String,
    #[serde(default = "default_monitor_type_str")]
    pub monitor_type: String,
    #[serde(default = "default_monitor_interval_secs")]
    pub interval_secs: u64,
    #[serde(default)]
    pub expected_status: Option<u16>,
    #[serde(default)]
    pub expected_keyword: Option<String>,
    #[serde(default)]
    pub public: bool,
}

pub fn default_monitor_group() -> String {
    "Custom".to_string()
}

pub fn default_monitor_type_str() -> String {
    "http".to_string()
}

pub fn default_monitor_interval_secs() -> u64 {
    60
}

impl Default for UptimeMonitorConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            target: String::new(),
            group: default_monitor_group(),
            monitor_type: default_monitor_type_str(),
            interval_secs: default_monitor_interval_secs(),
            expected_status: None,
            expected_keyword: None,
            public: false,
        }
    }
}

/// Docker container runtime configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DockerConfig {
    /// Containers started via the cockpit "Add Docker Container" wizard.
    #[serde(default)]
    pub containers: Vec<DockerContainerConfig>,
}

/// A Docker container launched through the cockpit wizard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerContainerConfig {
    pub name: String,
    pub image: String,
    #[serde(default)]
    pub ports: Vec<String>,
    #[serde(default)]
    pub env: Vec<String>,
    #[serde(default)]
    pub started_at: String,
}

/// AI layer config (REQ-P2-02). All fields serde-defaulted so old configs load.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    #[serde(default = "default_ai_provider")]
    pub default_provider: String,
    #[serde(default = "default_ai_timeout")]
    pub timeout_seconds: u64,
    #[serde(default = "default_ai_max_retries")]
    pub max_retries: u32,
    #[serde(default = "default_fallback_chain")]
    pub fallback_chain: Vec<String>,
    #[serde(default = "default_providers")]
    pub providers: std::collections::HashMap<String, AiProviderConfig>,
    #[serde(default = "default_audit_max_context_kb")]
    pub audit_max_context_kb: usize,
    #[serde(default = "default_audit_context_limit_tokens")]
    pub audit_context_limit_tokens: usize,
    #[serde(default = "default_daily_token_limit")]
    pub daily_token_limit: u64,
    #[serde(default = "default_requests_per_minute_limit")]
    pub requests_per_minute_limit: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AiProviderConfig {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub default_model: String,
}

fn default_ai_provider() -> String {
    // H-09: no default provider — users must configure [ai] explicitly.
    String::new()
}
fn default_ai_timeout() -> u64 {
    30
}
fn default_ai_max_retries() -> u32 {
    1
}
fn default_fallback_chain() -> Vec<String> {
    // H-09: empty — no hardcoded fallback providers.
    Vec::new()
}
pub fn default_audit_max_context_kb() -> usize {
    32
}
pub fn default_audit_context_limit_tokens() -> usize {
    8000
}
pub fn default_daily_token_limit() -> u64 {
    0
}
pub fn default_requests_per_minute_limit() -> u32 {
    0
}
fn default_providers() -> std::collections::HashMap<String, AiProviderConfig> {
    // H-09: no default providers or URLs. All [ai] provider entries must come
    // from user config; no private hosts are ever baked in.
    std::collections::HashMap::new()
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            default_provider: default_ai_provider(),
            timeout_seconds: default_ai_timeout(),
            max_retries: default_ai_max_retries(),
            fallback_chain: default_fallback_chain(),
            providers: default_providers(),
            audit_max_context_kb: default_audit_max_context_kb(),
            audit_context_limit_tokens: default_audit_context_limit_tokens(),
            daily_token_limit: default_daily_token_limit(),
            requests_per_minute_limit: default_requests_per_minute_limit(),
        }
    }
}

/// Diagnostics configuration for `cashell doctor` (REQ-P2-01).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorConfig {
    #[serde(default = "default_doctor_target")]
    pub target_addr: String,
    #[serde(default = "default_doctor_target_port")]
    pub target_port: u16,
    #[serde(default = "default_doctor_ports")]
    pub ports: Vec<u16>,
    #[serde(default = "default_storage_mounts")]
    pub storage_mounts: Vec<String>,
    #[serde(default = "default_toolchain")]
    pub toolchain: Vec<String>,
}

impl Default for DoctorConfig {
    fn default() -> Self {
        Self {
            target_addr: default_doctor_target(),
            target_port: default_doctor_target_port(),
            ports: default_doctor_ports(),
            storage_mounts: default_storage_mounts(),
            toolchain: default_toolchain(),
        }
    }
}

fn default_doctor_target() -> String {
    // H-09: no hardcoded doctor target — must come from user config.
    String::new()
}

fn default_doctor_target_port() -> u16 {
    443
}

fn default_doctor_ports() -> Vec<u16> {
    vec![8081, 8082, 8083, 8084, 8085, 8086, 8087, 8088]
}

fn default_storage_mounts() -> Vec<String> {
    vec!["/".to_string()]
}

fn default_toolchain() -> Vec<String> {
    vec![
        "cargo".to_string(),
        "rustc".to_string(),
        "go".to_string(),
        "git".to_string(),
    ]
}

/// AI assistant persona and user identity configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaConfig {
    #[serde(default = "default_user_name")]
    pub user_name: String,
    #[serde(default = "default_assistant_role")]
    pub assistant_role: String,
}

impl Default for PersonaConfig {
    fn default() -> Self {
        Self {
            user_name: default_user_name(),
            assistant_role: default_assistant_role(),
        }
    }
}

fn default_user_name() -> String {
    String::new()
}

fn default_assistant_role() -> String {
    String::new()
}

/// SQLite database persistence & retention policy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "default_retention_days")]
    pub retention_days: u32,
    #[serde(default = "default_auto_prune")]
    pub auto_prune: bool,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            retention_days: default_retention_days(),
            auto_prune: default_auto_prune(),
        }
    }
}

fn default_retention_days() -> u32 {
    7
}

fn default_auto_prune() -> bool {
    false
}

impl Config {
    /// Returns the default config file path.
    pub fn default_path() -> PathBuf {
        crate::paths::config_path()
    }

    /// Load config from file (or create default).
    pub fn load(path: Option<&Path>) -> Result<Config> {
        let path: PathBuf = match path {
            Some(p) => p.to_path_buf(),
            None => Self::default_path(),
        };
        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            let cfg: Config = toml::from_str(&content)?;
            Ok(cfg)
        } else {
            let cfg = Config::default();
            Self::save(&cfg, &path)?;
            Ok(cfg)
        }
    }

    /// Save config to file.
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

/// Security and master password configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecurityConfig {
    #[serde(default)]
    pub require_password: bool,
    #[serde(default)]
    pub master_password_hash: String,
    #[serde(default)]
    pub hint: String,
}

use sha2::{Digest, Sha256};

/// Hash master password using SHA-256 with sovereign domain salt.
pub fn hash_master_password(password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"cashell_master_salt_sovereign_2026_");
    hasher.update(password.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// Verify an input password against stored hash.
pub fn verify_master_password(password: &str, stored_hash: &str) -> bool {
    if stored_hash.is_empty() {
        return true;
    }
    hash_master_password(password) == stored_hash
}

/// Pro subscription and multi-device zero-knowledge sync configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProConfig {
    #[serde(default = "default_pro_api_base")]
    pub api_base: String,
    #[serde(default)]
    pub account_email: String,
    #[serde(default = "default_pro_auto_sync")]
    pub auto_sync: bool,
    #[serde(default = "default_pro_sync_interval_mins")]
    pub sync_interval_mins: u32,
    #[serde(default = "default_pro_sync_on_startup")]
    pub sync_on_startup: bool,
}

impl Default for ProConfig {
    fn default() -> Self {
        Self {
            api_base: default_pro_api_base(),
            account_email: String::new(),
            auto_sync: default_pro_auto_sync(),
            sync_interval_mins: default_pro_sync_interval_mins(),
            sync_on_startup: default_pro_sync_on_startup(),
        }
    }
}

fn default_pro_api_base() -> String {
    String::new()
}

/// License / GCC activation endpoint configuration.
///
/// Single source of truth for the GCC base URL used by the license client
/// (L-01). The GCC license API lives under `{gcc_base_url}/api/v1/licenses/*`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseConfig {
    #[serde(default = "default_license_gcc_base_url")]
    pub gcc_base_url: String,
}

impl Default for LicenseConfig {
    fn default() -> Self {
        Self {
            gcc_base_url: default_license_gcc_base_url(),
        }
    }
}

fn default_license_gcc_base_url() -> String {
    String::new()
}

fn default_pro_auto_sync() -> bool {
    true
}

fn default_pro_sync_interval_mins() -> u32 {
    15
}

fn default_pro_sync_on_startup() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pro_config_defaults() {
        let pro = ProConfig::default();
        assert_eq!(pro.api_base, "");
        assert_eq!(pro.account_email, "");
        assert!(pro.auto_sync);
        assert_eq!(pro.sync_interval_mins, 15);
        assert!(pro.sync_on_startup);
    }

    #[test]
    fn test_pro_config_deserialize_partial() {
        let toml_str = r#"
            [pro]
            account_email = "dev@fathforce.com"
            sync_interval_mins = 30
        "#;
        let cfg: Config = toml::from_str(toml_str).expect("deserialize failed");
        assert_eq!(cfg.pro.account_email, "dev@fathforce.com");
        assert_eq!(cfg.pro.sync_interval_mins, 30);
        assert_eq!(cfg.pro.api_base, "");
        assert!(cfg.pro.auto_sync);
        assert!(cfg.pro.sync_on_startup);
    }

    #[test]
    fn test_uptime_config_defaults_and_deserialize() {
        let uptime = UptimeConfig::default();
        assert_eq!(uptime.telegram_bot_token, "");
        assert_eq!(uptime.telegram_chat_id, "");
        assert!(!uptime.telegram_alerts_enabled);

        let toml_str = r#"
            [uptime]
            telegram_bot_token = "123456:ABC-DEF"
            telegram_chat_id = "987654321"
        "#;
        let cfg: Config = toml::from_str(toml_str).expect("deserialize failed");
        assert_eq!(cfg.uptime.telegram_bot_token, "123456:ABC-DEF");
        assert_eq!(cfg.uptime.telegram_chat_id, "987654321");
        assert!(!cfg.uptime.telegram_alerts_enabled);

        let toml_empty = r#"
            [uptime]
        "#;
        let cfg_empty: Config = toml::from_str(toml_empty).expect("deserialize failed");
        assert_eq!(cfg_empty.uptime.telegram_bot_token, "");
        assert_eq!(cfg.uptime.telegram_chat_id, "987654321");
    }

    #[test]
    fn test_ai_config_audit_context_limit() {
        let ai = AiConfig::default();
        assert_eq!(ai.audit_max_context_kb, 32);
        assert_eq!(ai.audit_context_limit_tokens, 8000);

        let toml_str = r#"
            [ai]
            audit_max_context_kb = 64
            audit_context_limit_tokens = 16000
        "#;
        let cfg: Config = toml::from_str(toml_str).expect("deserialize failed");
        assert_eq!(cfg.ai.audit_max_context_kb, 64);
        assert_eq!(cfg.ai.audit_context_limit_tokens, 16000);
    }

    #[test]
    fn test_d02_apps_config_deserialization_and_secrets() {
        let toml_str = r#"
            [[apps]]
            name = "api-service"
            repo = "https://github.com/cecepazhar/api.git"
            branch = "develop"
            compose_path = "docker-compose.prod.yml"
            secrets = ["DATABASE_URL", "JWT_SECRET"]
            [apps.env]
            PORT = "8080"
            NODE_ENV = "production"

            [[apps]]
            name = "web-frontend"
            repo = "https://github.com/cecepazhar/web.git"
        "#;
        let cfg: Config = toml::from_str(toml_str).expect("deserialize [[apps]] failed");
        assert_eq!(cfg.apps.len(), 2);

        let api = &cfg.apps[0];
        assert_eq!(api.name, "api-service");
        assert_eq!(api.repo, "https://github.com/cecepazhar/api.git");
        assert_eq!(api.branch, "develop");
        assert_eq!(api.compose_path, "docker-compose.prod.yml");
        assert_eq!(api.secrets, vec!["DATABASE_URL", "JWT_SECRET"]);
        assert_eq!(api.env.get("PORT").map(|s| s.as_str()), Some("8080"));

        let web = &cfg.apps[1];
        assert_eq!(web.name, "web-frontend");
        assert_eq!(web.branch, "main"); // default
        assert_eq!(web.compose_path, "docker-compose.yml"); // default
        assert!(web.secrets.is_empty());

        // Test resolve_env with SecretStore
        let mut store = crate::secrets::SecretStore::new();
        store.set_secret("DATABASE_URL", "postgres://user:pass@localhost/db");
        let resolved = api.resolve_env(Some(&store));
        assert_eq!(
            resolved.get("DATABASE_URL").map(|s| s.as_str()),
            Some("postgres://user:pass@localhost/db")
        );
        assert_eq!(resolved.get("PORT").map(|s| s.as_str()), Some("8080"));
    }
    #[test]
    fn test_node_config_old_format_defaults_to_key_auth() {
        let toml_src = "ip = \"10.0.0.2\"\nuser = \"root\"\n";
        let n: NodeConfig = toml::from_str(toml_src).expect("old config parses");
        assert_eq!(n.auth, NodeAuth::Key);
        assert!(n.key_path.is_empty());
        assert_eq!(n.ssh_port(), 22);

        let new_src = "ip = \"10.0.0.2\"\nuser = \"root\"\nauth = \"password\"\n\n[[services]]\nname = \"ssh\"\nport = 2222\n";
        let n: NodeConfig = toml::from_str(new_src).expect("new config parses");
        assert_eq!(n.auth, NodeAuth::Password);
        assert_eq!(n.ssh_port(), 2222);
        assert_eq!(NodeAuth::parse("TS"), Some(NodeAuth::Tailscale));
        assert_eq!(NodeAuth::Key.next().next().next(), NodeAuth::Key);
    }
}
