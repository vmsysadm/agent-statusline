use serde::Deserialize;
use std::collections::HashMap;
use std::env;

use crate::ansi::convert_color_value;

/// Color overrides loaded from `statusline_config.json`.
#[derive(Deserialize, Debug, Default, Clone)]
pub struct ConfigColors {
    pub reset: Option<String>,
    pub bold: Option<String>,
    pub italic: Option<String>,
    pub foreground: Option<HashMap<String, String>>,
    pub ui: Option<HashMap<String, String>>,
}

/// Active glyph family for status line icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontMode {
    Ascii,
    NerdFonts,
    EmojiFallback,
}

impl FontMode {
    /// Resolve the font mode from optional payload hints, config keys, and environment variables.
    pub fn resolve(
        payload_use_ascii: Option<bool>,
        payload_nerd_fonts: Option<bool>,
        cfg_use_ascii: Option<bool>,
        cfg_use_nerd_fonts: Option<bool>,
    ) -> Self {
        let use_ascii = payload_use_ascii.or(cfg_use_ascii).unwrap_or_else(|| {
            if let Ok(v) = env::var("USE_ASCII") {
                v == "true" || v == "1"
            } else if let Ok(v) = env::var("USE_NERD_FONTS") {
                v == "false" || v == "0"
            } else {
                // No explicit signal: ASCII unless nerd fonts were opted into.
                !cfg_use_nerd_fonts.unwrap_or(false)
            }
        });

        if use_ascii {
            return FontMode::Ascii;
        }

        let use_nerd_fonts = payload_nerd_fonts.unwrap_or_else(|| {
            cfg_use_nerd_fonts.unwrap_or_else(|| {
                env::var("USE_NERD_FONTS")
                    .map(|v| v != "false" && v != "0")
                    .unwrap_or(true)
            })
        });

        if use_nerd_fonts {
            FontMode::NerdFonts
        } else {
            FontMode::EmojiFallback
        }
    }

    pub fn is_ascii(self) -> bool {
        matches!(self, FontMode::Ascii)
    }

    pub fn is_nerd_fonts(self) -> bool {
        matches!(self, FontMode::NerdFonts)
    }

    pub fn config_section(self) -> &'static str {
        match self {
            FontMode::Ascii => "ascii",
            FontMode::NerdFonts => "nerd_fonts",
            FontMode::EmojiFallback => "emoji_fallback",
        }
    }
}

/// Resolved ANSI color palette shared by all status line binaries.
#[derive(Debug, Clone)]
pub struct Palette {
    pub reset: String,
    pub bold: String,
    pub italic: String,

    pub fg_red: String,
    pub fg_green: String,
    pub fg_yellow: String,
    pub fg_blue: String,
    pub fg_magenta: String,
    pub fg_cyan: String,
    pub fg_white: String,
    pub fg_gray: String,

    pub fg_bright_red: String,
    pub fg_bright_green: String,
    pub fg_bright_yellow: String,
    pub fg_bright_blue: String,
    pub fg_bright_cyan: String,
    pub fg_bright_magenta: String,
    pub fg_bright_white: String,

    pub num_color: String,
    pub dot: String,
}

impl Palette {
    /// Resolve all ANSI color sequences from optional config overrides.
    pub fn from_colors(colors: Option<&ConfigColors>) -> Self {
        let reset = colors
            .and_then(|c| c.reset.as_deref())
            .map(convert_color_value)
            .unwrap_or_else(|| "\x1b[0m".to_string());
        let bold = colors
            .and_then(|c| c.bold.as_deref())
            .map(convert_color_value)
            .unwrap_or_else(|| "\x1b[1m".to_string());
        let italic = colors
            .and_then(|c| c.italic.as_deref())
            .map(convert_color_value)
            .unwrap_or_else(|| "\x1b[3m".to_string());

        let get_fg = |key: &str, default_val: &str| -> String {
            colors
                .and_then(|c| c.foreground.as_ref())
                .and_then(|fg| fg.get(key))
                .map(|v| convert_color_value(v))
                .unwrap_or_else(|| default_val.to_string())
        };

        let fg_red = get_fg("red", "\x1b[31m");
        let fg_green = get_fg("green", "\x1b[32m");
        let fg_yellow = get_fg("yellow", "\x1b[33m");
        let fg_blue = get_fg("blue", "\x1b[34m");
        let fg_magenta = get_fg("magenta", "\x1b[35m");
        let fg_cyan = get_fg("cyan", "\x1b[36m");
        let fg_white = get_fg("white", "\x1b[37m");
        let fg_gray = get_fg("gray", "\x1b[90m");

        let fg_bright_red = get_fg("bright_red", "\x1b[91m");
        let fg_bright_green = get_fg("bright_green", "\x1b[92m");
        let fg_bright_yellow = get_fg("bright_yellow", "\x1b[93m");
        let fg_bright_blue = get_fg("bright_blue", "\x1b[94m");
        let fg_bright_cyan = get_fg("bright_cyan", "\x1b[96m");
        let fg_bright_magenta = get_fg("bright_magenta", "\x1b[95m");
        let fg_bright_white = get_fg("bright_white", "\x1b[97m");

        let num_color = format!("{}{}", fg_bright_white, bold);
        let dot = colors
            .and_then(|c| c.ui.as_ref())
            .and_then(|ui| ui.get("separator"))
            .map(|v| convert_color_value(v))
            .unwrap_or_else(|| format!("{} | {}", fg_gray, reset));

        Self {
            reset,
            bold,
            italic,
            fg_red,
            fg_green,
            fg_yellow,
            fg_blue,
            fg_magenta,
            fg_cyan,
            fg_white,
            fg_gray,
            fg_bright_red,
            fg_bright_green,
            fg_bright_yellow,
            fg_bright_blue,
            fg_bright_cyan,
            fg_bright_magenta,
            fg_bright_white,
            num_color,
            dot,
        }
    }
}

/// Look up an icon string from the icon config, with fallback chains.
pub fn get_icon_str(
    active_icon_set: Option<&serde_json::Value>,
    raw_icons_cfg: Option<&serde_json::Value>,
    category: &str,
    key: &str,
    default_str: &str,
) -> String {
    // Look in the active icon set (`icons.<variant>.<category>.<key>`), then fall back to a
    // flat `icons.<key>` map, then the built-in default.
    let lookup = |v: &serde_json::Value| -> Option<String> {
        v.get(category)
            .and_then(|cat| cat.get(key))
            .or_else(|| v.get(key))
            .and_then(|s| s.as_str())
            .map(str::to_string)
    };

    active_icon_set
        .and_then(lookup)
        .or_else(|| raw_icons_cfg.and_then(lookup))
        .unwrap_or_else(|| default_str.to_string())
}

/// Helper for resolving multiple icons against one config and [`FontMode`].
pub struct IconLookup<'a> {
    active_set: Option<&'a serde_json::Value>,
    raw_icons: Option<&'a serde_json::Value>,
    mode: FontMode,
}

impl<'a> IconLookup<'a> {
    pub fn new(raw_icons: Option<&'a serde_json::Value>, mode: FontMode) -> Self {
        let active_set = raw_icons.and_then(|i| i.get(mode.config_section()));
        Self {
            active_set,
            raw_icons,
            mode,
        }
    }

    pub fn get(
        &self,
        category: &str,
        key: &str,
        ascii: &str,
        nerd: &str,
        emoji: &str,
    ) -> String {
        let default = match self.mode {
            FontMode::Ascii => ascii,
            FontMode::NerdFonts => nerd,
            FontMode::EmojiFallback => emoji,
        };
        get_icon_str(self.active_set, self.raw_icons, category, key, default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_icon_str_flat_lookup() {
        let flat_icons: Option<serde_json::Value> =
            serde_json::from_str(r#"{"ready": "[READY]"}"#).ok();
        let icon = get_icon_str(None, flat_icons.as_ref(), "state", "ready", "*");
        assert_eq!(icon, "[READY]");
    }

    #[test]
    fn test_icon_lookup_follows_font_mode() {
        let icons = serde_json::json!({
            "ascii": { "mode": { "yolo": "A!" } },
            "nerd_fonts": { "mode": { "yolo": "N!" } }
        });
        let ascii = IconLookup::new(Some(&icons), FontMode::Ascii);
        assert_eq!(ascii.get("mode", "yolo", "!", "\u{f071}", "⚠"), "A!");

        let nerd = IconLookup::new(Some(&icons), FontMode::NerdFonts);
        assert_eq!(nerd.get("mode", "yolo", "!", "\u{f071}", "⚠"), "N!");
    }

    #[test]
    fn test_palette_hex_override() {
        let mut fg = HashMap::new();
        fg.insert("gray".to_string(), "#5c6370".to_string());
        let colors = ConfigColors {
            foreground: Some(fg),
            ..Default::default()
        };
        let p = Palette::from_colors(Some(&colors));
        assert_eq!(p.fg_gray, "\x1b[38;2;92;99;112m");
        assert_eq!(p.reset, "\x1b[0m");
    }
}
