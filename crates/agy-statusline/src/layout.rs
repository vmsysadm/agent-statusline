use statusline_core::layout::{
    align_left_columns, join_non_empty, render_responsive, LayoutSpec,
};

use crate::config::Config;
use crate::data::InputData;
use crate::segments::Segments;
use crate::theme::Theme;
use crate::yolo;

/// Build the final statusline output (1 or 2 lines).
pub(crate) fn render_statusline(
    data: &InputData,
    cfg: &Config,
    t: &Theme,
    yolo_from_json: bool,
    home_path: &str,
) -> Vec<String> {
    let full_yolo = yolo_from_json
        || cfg.yolo.unwrap_or(false)
        || yolo::check_parent_cmdline_for_yolo();

    let s = Segments::new(data, t, home_path, full_yolo);
    let dot = &t.dot;

    let line1_wide = join_non_empty(
        &[
            &s.yolo_seg,
            &s.state_seg,
            &s.cycle_seg,
            &s.m_wide,
            &s.ctx_bar_wide,
            &s.dir_wide,
            &s.v_wide,
            &s.conv_wide,
            &s.tok_details_wide,
        ],
        dot,
    );
    let line2_wide = join_non_empty(
        &[
            &s.cost_seg,
            &s.art_wide,
            &s.sub_wide,
            &s.bg_wide,
            &s.sb_wide,
            &s.quota_wide,
        ],
        dot,
    );

    let spec = LayoutSpec {
        cols: data.terminal_width.unwrap_or(80),
        margin: 2,
        single_line_min_cols: 135,
        single_line_gap: 8,
        drop_blank_lines: false,
        line1_wide: &line1_wide,
        line2_wide: &line2_wide,
    };

    render_responsive(&spec, 9, |idx| {
        let (p1, r1_right, ctx_seg) = match idx {
            0 => (
                join_non_empty(&[&s.yolo_seg, &s.state_seg, &s.cycle_seg, &s.m_wide], dot),
                join_non_empty(
                    &[&s.cost_seg, &s.art_wide, &s.sub_wide, &s.bg_wide, &s.sb_wide],
                    dot,
                ),
                s.ctx_bar_wide.as_str(),
            ),
            1 => (
                join_non_empty(&[&s.yolo_seg, &s.state_seg, &s.cycle_seg, &s.m_wide], dot),
                join_non_empty(
                    &[&s.cost_seg, &s.art_wide, &s.sub_wide, &s.bg_wide, &s.sb_wide],
                    dot,
                ),
                s.ctx_bar_med.as_str(),
            ),
            2 => (
                join_non_empty(&[&s.yolo_seg, &s.state_seg, &s.cycle_seg, &s.m_med], dot),
                join_non_empty(
                    &[&s.cost_seg, &s.art_wide, &s.sub_wide, &s.bg_wide, &s.sb_med],
                    dot,
                ),
                s.ctx_bar_med.as_str(),
            ),
            3 => (
                join_non_empty(&[&s.yolo_seg, &s.state_seg, &s.cycle_seg, &s.m_med], dot),
                join_non_empty(
                    &[
                        &s.cost_seg,
                        &s.art_narrow,
                        &s.sub_narrow,
                        &s.bg_narrow,
                        &s.sb_narrow,
                    ],
                    "  ",
                ),
                s.ctx_bar_narrow.as_str(),
            ),
            4 => (
                join_non_empty(&[&s.yolo_seg, &s.state_seg, &s.cycle_seg, &s.m_narrow], dot),
                join_non_empty(
                    &[&s.cost_seg, &s.art_narrow, &s.sub_narrow, &s.bg_narrow],
                    "  ",
                ),
                s.ctx_bar_narrow.as_str(),
            ),
            5 => (
                join_non_empty(&[&s.yolo_seg, &s.state_seg, &s.cycle_seg, &s.m_narrow], dot),
                s.cost_seg.clone(),
                "",
            ),
            _ => (
                join_non_empty(&[&s.yolo_seg, &s.state_seg, &s.cycle_seg], dot),
                String::new(),
                "",
            ),
        };

        let (p2, r2_right, tok_seg) = match idx {
            0 => (
                join_non_empty(&[&s.dir_wide, &s.v_wide, &s.conv_wide], dot),
                s.quota_wide.as_str(),
                s.tok_details_wide.as_str(),
            ),
            1 => (
                join_non_empty(&[&s.dir_wide, &s.v_wide, &s.conv_wide], dot),
                s.quota_wide.as_str(),
                s.tok_details_med.as_str(),
            ),
            2 => (
                join_non_empty(&[&s.dir_wide, &s.v_wide, &s.conv_wide], dot),
                s.quota_med.as_str(),
                s.tok_details_med.as_str(),
            ),
            3 => (
                join_non_empty(&[&s.dir_med, &s.v_med, &s.conv_med], dot),
                s.quota_med.as_str(),
                s.tok_details_med.as_str(),
            ),
            4 => (
                join_non_empty(&[&s.dir_med, &s.v_med, &s.conv_med], dot),
                s.quota_med.as_str(),
                "",
            ),
            5 => (
                join_non_empty(&[&s.dir_narrow, &s.v_narrow], dot),
                s.quota_med.as_str(),
                "",
            ),
            6 => (
                join_non_empty(&[&s.dir_narrow, &s.v_narrow], dot),
                s.quota_narrow.as_str(),
                "",
            ),
            7 => (
                join_non_empty(&[&s.dir_narrow], dot),
                s.quota_narrow.as_str(),
                "",
            ),
            8 => (join_non_empty(&[&s.dir_narrow], dot), "", ""),
            _ => (String::new(), "", ""),
        };

        let (r1_left, r2_left) = align_left_columns(p1, ctx_seg, p2, tok_seg, dot);
        ((r1_left, r1_right), (r2_left, r2_right.to_string()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yolo::detect_yolo_in_json;
    use statusline_core::ansi::visible_len;

    #[test]
    fn test_dynamic_line_width_truncation_across_widths() {
        let widths = [80, 100, 115, 135, 160];
        let cfg = Config::default();

        let home = std::env::temp_dir().join("agy-home");
        let cwd = home.join("code").join("project");

        let raw_val = serde_json::json!({
            "agent_state": "working",
            "cwd": cwd.to_string_lossy(),
            "conversation_id": "1234567890abcdef",
            "context_window": {
                "used_percentage": 45.5,
                "total_input_tokens": 45000,
                "total_output_tokens": 10000,
                "context_window_size": 1000000
            },
            "artifact_count": 3,
            "task_count": 1,
            "subagents": 2,
            "cost": {
                "total_usd": 1.23,
                "subagent_usd": 0.0,
                "estimated": false
            },
            "model": {
                "id": "gemini-1.5-pro",
                "effort": "high"
            }
        });

        let yolo_from_json = detect_yolo_in_json(&raw_val);

        for &cols in &widths {
            let mut data: InputData = serde_json::from_value(raw_val.clone()).unwrap();
            data.terminal_width = Some(cols);

            let t = Theme::new(&data, &cfg);
            let lines = render_statusline(&data, &cfg, &t, yolo_from_json, &home.to_string_lossy());
            assert!(!lines.is_empty());
            assert!(lines.len() <= 2);

            let target_cols = cols.saturating_sub(2);
            for line in &lines {
                let vis = visible_len(line);
                assert!(
                    vis <= target_cols,
                    "Line visible width {} exceeds target_cols {} at total width {}",
                    vis,
                    target_cols,
                    cols
                );
            }
        }
    }
}
