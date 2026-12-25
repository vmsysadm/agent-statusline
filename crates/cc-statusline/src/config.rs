use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) use statusline_core::theme::ConfigColors;

#[derive(Deserialize, Debug, Default)]
pub(crate) struct Config {
    pub(crate) colors: Option<ConfigColors>,
    pub(crate) icons: Option<serde_json::Value>,
    /// Force the YOLO badge on regardless of the detected permission mode.
    #[serde(default)]
    pub(crate) yolo: Option<bool>,
    /// Hide the BYPASS/YOLO mode badge (useful when Claude Code already shows bypass permissions).
    #[serde(default)]
    pub(crate) hide_bypass: Option<bool>,
    /// Hide the session cost segment (useful for local backends where cost is always $0.00).
    #[serde(default)]
    pub(crate) hide_cost: Option<bool>,
    /// Query a local Basalt/Strata HTTP backend (`ANTHROPIC_BASE_URL`) for decode/prefill/cache metrics.
    #[serde(default)]
    pub(crate) backend_metrics: Option<bool>,
    #[serde(default)]
    pub(crate) use_ascii: Option<bool>,
    #[serde(default, alias = "nerd_fonts")]
    pub(crate) use_nerd_fonts: Option<bool>,
}

/// Directory, under Claude Code's config dir, that holds the binary and its config.
pub(crate) const INSTALL_DIR_NAME: &str = "cc-statusline";

/// Config file name inside [`INSTALL_DIR_NAME`].
pub(crate) const CONFIG_FILE_NAME: &str = "statusline_config.json";

/// Where the statusline config lives.
///
/// An explicit `CC_STATUSLINE_CONFIG` path wins outright. Otherwise the file sits next to the
/// installed binary inside Claude Code's own config directory, which is `$CLAUDE_CONFIG_DIR`
/// when the user relocated it and `~/.claude` when they did not -- the same rule Claude Code
/// itself follows, so a relocated install keeps finding its config.
pub(crate) fn config_path(
    home_path: &str,
    claude_config_dir: Option<&str>,
    explicit: Option<&str>,
) -> PathBuf {
    if let Some(p) = explicit.filter(|p| !p.is_empty()) {
        return PathBuf::from(p);
    }
    let base = match claude_config_dir.filter(|d| !d.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(home_path).join(".claude"),
    };
    base.join(INSTALL_DIR_NAME).join(CONFIG_FILE_NAME)
}

/// Load the statusline config, falling back to defaults when it is missing or malformed.
pub(crate) fn load_config(path: &Path) -> Config {
    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}
