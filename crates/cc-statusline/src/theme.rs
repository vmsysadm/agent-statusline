use std::ops::Deref;

use statusline_core::theme::{FontMode, IconLookup, Palette};

use crate::config::Config;

/// Resolved theme holding the shared ANSI palette and Claude Code icons.
pub(crate) struct Theme {
    pub(crate) palette: Palette,
    pub(crate) use_ascii: bool,

    // Icons — components
    pub(crate) icon_folder: String,
    pub(crate) icon_model: String,
    pub(crate) icon_branch: String,
    pub(crate) icon_session: String,
    pub(crate) icon_ctx: String,
    pub(crate) icon_tok: String,
    pub(crate) icon_cost: String,
    pub(crate) icon_lines: String,
    pub(crate) icon_duration: String,

    // Icons — permission mode
    pub(crate) icon_yolo: String,
    pub(crate) icon_accept_edits: String,
    pub(crate) icon_plan: String,
    pub(crate) icon_auto: String,
    pub(crate) icon_dont_ask: String,

    // Icons — other
    pub(crate) icon_fast: String,
}

impl Deref for Theme {
    type Target = Palette;

    fn deref(&self) -> &Self::Target {
        &self.palette
    }
}

impl Theme {
    /// Build a fully resolved theme from the config.
    pub(crate) fn new(cfg: &Config) -> Self {
        let palette = Palette::from_colors(cfg.colors.as_ref());
        let mode = FontMode::resolve(None, None, cfg.use_ascii, cfg.use_nerd_fonts);
        let icons = IconLookup::new(cfg.icons.as_ref(), mode);

        let cat_comp = "components";
        let cat_mode = "mode";
        let cat_oth = "other";

        Theme {
            palette,
            use_ascii: mode.is_ascii(),

            icon_folder: icons.get(cat_comp, "folder", "DIR:", "\u{ea83}", "📁"),
            icon_model: icons.get(cat_comp, "model", "", "\u{f0eb}", "💡"),
            icon_branch: icons.get(cat_comp, "branch", "GIT:", "\u{e725}", "⎇"),
            icon_session: icons.get(cat_comp, "session", "ID:", "\u{f036a}", "💬"),
            icon_ctx: icons.get(cat_comp, "context", "CTX:", "\u{f134f}", "📊"),
            icon_tok: icons.get(cat_comp, "token", "TOK:", "\u{e26b}", "🪙"),
            icon_cost: icons.get(cat_comp, "cost", "", "", ""),
            icon_lines: icons.get(cat_comp, "lines", "LOC:", "\u{f044}", "✏"),
            icon_duration: icons.get(cat_comp, "duration", "TIME:", "\u{f017}", "⏱"),

            icon_yolo: icons.get(cat_mode, "yolo", "!", "\u{f071}", "⚠"),
            icon_accept_edits: icons.get(cat_mode, "accept_edits", "[OK]", "\u{f012c}", "✅"),
            icon_plan: icons.get(cat_mode, "plan", "[PLAN]", "\u{f0349}", "🔍"),
            icon_auto: icons.get(cat_mode, "auto", "[AUTO]", "\u{f021}", "🔄"),
            icon_dont_ask: icons.get(cat_mode, "dont_ask", "[NOASK]", "\u{f05e}", "🚫"),

            icon_fast: icons.get(cat_oth, "fast", "FAST", "\u{f0e7}", "⚡"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icon_set_follows_font_mode() {
        let icons = serde_json::json!({
            "ascii": { "mode": { "yolo": "A!" } },
            "nerd_fonts": { "mode": { "yolo": "N!" } }
        });
        let ascii = Theme::new(&Config {
            use_ascii: Some(true),
            icons: Some(icons.clone()),
            ..Default::default()
        });
        assert_eq!(ascii.icon_yolo, "A!");
        let nerd = Theme::new(&Config {
            use_ascii: Some(false),
            use_nerd_fonts: Some(true),
            icons: Some(icons),
            ..Default::default()
        });
        assert_eq!(nerd.icon_yolo, "N!");
    }

    /// The configs the installer ships must parse, and their keys must be the ones looked up
    /// here -- a renamed key would otherwise fall back to the built-in default without a trace.
    #[test]
    fn test_shipped_configs() {
        let nerd: Config =
            serde_json::from_str(include_str!("../statusline_config.json")).unwrap();
        let t = Theme::new(&nerd);
        assert!(!t.use_ascii);
        assert_eq!(t.icon_session, "\u{f036a}");
        assert_eq!(t.icon_dont_ask, "\u{f05e}");
        // The warning triangle agy's shipped config uses, not the flame its code defaults to.
        assert_eq!(t.icon_yolo, "\u{f071}");
        // No icon: the amount's own `$` says what it is.
        assert_eq!(t.icon_cost, "");
        assert_eq!(
            Theme::new(&Config {
                use_ascii: Some(false),
                use_nerd_fonts: Some(true),
                ..Default::default()
            })
            .icon_yolo,
            "\u{f071}"
        );
        assert_eq!(t.fg_gray, "\x1b[38;2;92;99;112m");

        let ascii: Config =
            serde_json::from_str(include_str!("../ascii_statusline_config.json")).unwrap();
        let t = Theme::new(&ascii);
        assert!(t.use_ascii);
        assert_eq!(t.icon_model, "MOD:");
        assert_eq!(t.icon_plan, "[PLAN]");
    }

    /// Private-use codepoints DejaVu Sans fills with glyphs of its own.
    ///
    /// When the terminal font is not a Nerd Font, icons are drawn from a fallback font, and
    /// fontconfig ranks DejaVu (installed nearly everywhere on Linux) ahead of the Nerd Font. An
    /// icon in one of these ranges therefore renders as DejaVu's unrelated mark -- which is how
    /// the Octicons branch (U+F418) and light bulb (U+F400) inherited from agy came out blank.
    const DEJAVU_PUA: [(u32, u32); 4] = [
        (0xEF00, 0xEF19),
        (0xF000, 0xF003),
        (0xF400, 0xF441),
        (0xF6C5, 0xF6C5),
    ];

    #[test]
    fn test_nerd_icons_avoid_dejavu_private_use() {
        let shipped: Config =
            serde_json::from_str(include_str!("../statusline_config.json")).unwrap();
        let builtin = Config {
            use_ascii: Some(false),
            use_nerd_fonts: Some(true),
            ..Default::default()
        };
        for cfg in [shipped, builtin] {
            let t = Theme::new(&cfg);
            let icons = [
                ("folder", &t.icon_folder),
                ("model", &t.icon_model),
                ("branch", &t.icon_branch),
                ("session", &t.icon_session),
                ("context", &t.icon_ctx),
                ("token", &t.icon_tok),
                ("cost", &t.icon_cost),
                ("lines", &t.icon_lines),
                ("duration", &t.icon_duration),
                ("yolo", &t.icon_yolo),
                ("accept_edits", &t.icon_accept_edits),
                ("plan", &t.icon_plan),
                ("auto", &t.icon_auto),
                ("dont_ask", &t.icon_dont_ask),
                ("fast", &t.icon_fast),
            ];
            for (name, icon) in icons {
                for c in icon.chars() {
                    let cp = c as u32;
                    assert!(
                        !DEJAVU_PUA.iter().any(|(lo, hi)| (*lo..=*hi).contains(&cp)),
                        "{} icon U+{:04X} is shadowed by DejaVu Sans",
                        name,
                        cp
                    );
                }
            }
        }
    }
}
