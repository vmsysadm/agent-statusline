use std::ops::Deref;

use statusline_core::theme::{FontMode, IconLookup, Palette};

use crate::config::Config;
use crate::data::InputData;

/// Resolved theme holding the shared ANSI palette and Antigravity CLI icons.
#[allow(dead_code)]
pub(crate) struct Theme {
    pub(crate) palette: Palette,
    pub(crate) use_ascii: bool,
    pub(crate) use_nerd_fonts: bool,

    // Icons — state
    pub(crate) icon_ready: String,
    pub(crate) icon_waiting: String,
    pub(crate) icon_thinking: String,
    pub(crate) icon_working: String,
    pub(crate) icon_tool: String,
    pub(crate) icon_unknown: String,

    // Icons — components
    pub(crate) icon_folder: String,
    pub(crate) icon_model: String,
    pub(crate) icon_branch: String,
    pub(crate) icon_conv: String,
    pub(crate) icon_ctx: String,
    pub(crate) icon_tok: String,
    pub(crate) icon_art: String,
    pub(crate) icon_sub: String,
    pub(crate) icon_bg: String,
    pub(crate) icon_cost: String,

    // Icons — sandbox
    pub(crate) icon_sb_net: String,
    pub(crate) icon_sb_nonet: String,
    pub(crate) icon_sb_off: String,

    // Icons — cycle
    pub(crate) icon_cycle_accept: String,
    pub(crate) icon_cycle_plan: String,

    // Icons — other
    pub(crate) icon_yolo: String,
}

impl Deref for Theme {
    type Target = Palette;

    fn deref(&self) -> &Self::Target {
        &self.palette
    }
}

impl Theme {
    /// Build a fully resolved theme from input data and config.
    pub(crate) fn new(data: &InputData, cfg: &Config) -> Self {
        let palette = Palette::from_colors(cfg.colors.as_ref());
        let mode = FontMode::resolve(
            data.use_ascii,
            data.nerd_fonts_supported,
            cfg.use_ascii,
            cfg.use_nerd_fonts,
        );
        let icons = IconLookup::new(cfg.icons.as_ref(), mode);

        let cat_state = "state";
        let cat_comp = "components";
        let cat_sb = "sandbox";
        let cat_cyc = "cycle";
        let cat_oth = "other";

        Theme {
            palette,
            use_ascii: mode.is_ascii(),
            use_nerd_fonts: mode.is_nerd_fonts(),

            icon_ready: icons.get(cat_state, "ready", "*", "\u{f192}", "🟢"),
            icon_waiting: icons.get(cat_state, "waiting", "~", "\u{f116b}", "⏳"),
            icon_thinking: icons.get(cat_state, "thinking", "?", "\u{f09d1}", "💭"),
            icon_working: icons.get(cat_state, "working", ">", "\u{f046e}", "⚙"),
            icon_tool: icons.get(cat_state, "tool", "=", "\u{f00ec}", "⚒"),
            icon_unknown: icons.get(cat_state, "unknown", "~", "\u{f252}", "⏳"),

            icon_folder: icons.get(cat_comp, "folder", "DIR:", "\u{ea83}", "📁"),
            icon_model: icons.get(cat_comp, "model", "", "\u{f400}", "💡"),
            icon_branch: icons.get(cat_comp, "branch", "GIT:", "\u{f418}", "⎇"),
            icon_conv: icons.get(cat_comp, "conversation", "ID:", "\u{f036a}", "💬"),
            icon_ctx: icons.get(cat_comp, "context", "CTX:", "\u{f134f}", "📊"),
            icon_tok: icons.get(cat_comp, "token", "TOK:", "\u{e26b}", "🪙"),
            icon_art: icons.get(cat_comp, "artifact", "ART:", "\u{f0f6}", "📄"),
            icon_sub: icons.get(cat_comp, "subagent", "SUB:", "\u{f167a}", "🤖"),
            icon_bg: icons.get(cat_comp, "background_task", "TASK:", "\u{f0ae}", "📋"),
            icon_cost: icons.get(cat_comp, "cost", "", "", ""),

            icon_sb_net: icons.get(cat_sb, "net", "", "\u{f0499}", "📦"),
            icon_sb_nonet: icons.get(cat_sb, "no_net", "[LOCKED]", "\u{f0d34}", "📦🔒"),
            icon_sb_off: icons.get(cat_sb, "off", "", "\u{f099c}", "🚫"),

            icon_cycle_accept: icons.get(cat_cyc, "accept", "[OK]", "\u{f012c}", "✅"),
            icon_cycle_plan: icons.get(cat_cyc, "plan", "[PLAN]", "\u{f0349}", "🔍"),

            icon_yolo: icons.get(cat_oth, "yolo", "!", "\u{f06d}", "⚠"),
        }
    }
}
