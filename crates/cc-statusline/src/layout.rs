use statusline_core::layout::{
    align_left_columns, join_non_empty, render_responsive, LayoutSpec,
};

use crate::data::InputData;
use crate::segments::{RenderEnv, Segments};
use crate::theme::Theme;

/// Columns Claude Code keeps for itself around the status row: it indents the row by two and
/// cuts it off with `…` two short of the right edge (measured against v2.1.310). A line any
/// wider than `COLUMNS - CC_MARGIN` loses its tail.
const CC_MARGIN: usize = 4;

/// Build the final statusline output (1 or 2 lines).
pub(crate) fn render_statusline(data: &InputData, t: &Theme, env: &RenderEnv) -> Vec<String> {
    let s = Segments::new(data, t, env);
    let dot = &t.dot;

    let line1_wide = join_non_empty(
        &[
            &s.mode_seg,
            &s.m_wide,
            &s.ctx_bar_wide,
            &s.dir_wide,
            &s.v_wide,
            &s.sess_wide,
            &s.tok_details_wide,
        ],
        dot,
    );
    let line2_wide = join_non_empty(
        &[
            &s.backend_seg,
            &s.cost_seg,
            &s.lines_wide,
            &s.dur_seg,
            &s.limits_wide,
        ],
        dot,
    );

    let spec = LayoutSpec {
        cols: env.cols,
        margin: CC_MARGIN,
        single_line_min_cols: 135,
        single_line_gap: 8,
        drop_blank_lines: true,
        line1_wide: &line1_wide,
        line2_wide: &line2_wide,
    };

    render_responsive(&spec, 9, |idx| {
        let (p1, r1_right, ctx_seg) = match idx {
            0 => (
                join_non_empty(&[&s.mode_seg, &s.m_wide], dot),
                join_non_empty(
                    &[&s.backend_seg, &s.cost_seg, &s.lines_wide, &s.dur_seg],
                    dot,
                ),
                s.ctx_bar_wide.as_str(),
            ),
            1 => (
                join_non_empty(&[&s.mode_seg, &s.m_wide], dot),
                join_non_empty(
                    &[&s.backend_seg, &s.cost_seg, &s.lines_wide, &s.dur_seg],
                    dot,
                ),
                s.ctx_bar_med.as_str(),
            ),
            2 => (
                join_non_empty(&[&s.mode_seg, &s.m_med], dot),
                join_non_empty(&[&s.backend_seg, &s.cost_seg, &s.lines_wide], dot),
                s.ctx_bar_med.as_str(),
            ),
            3 => (
                join_non_empty(&[&s.mode_seg, &s.m_med], dot),
                join_non_empty(&[&s.cost_seg, &s.lines_narrow], "  "),
                s.ctx_bar_narrow.as_str(),
            ),
            4 => (
                join_non_empty(&[&s.mode_seg, &s.m_narrow], dot),
                s.cost_seg.clone(),
                s.ctx_bar_narrow.as_str(),
            ),
            _ => (
                join_non_empty(&[&s.mode_seg, &s.m_narrow], dot),
                String::new(),
                "",
            ),
        };

        let (p2, r2_right, tok_seg) = match idx {
            0 => (
                join_non_empty(&[&s.dir_wide, &s.v_wide, &s.sess_wide], dot),
                s.limits_wide.as_str(),
                s.tok_details_wide.as_str(),
            ),
            1 => (
                join_non_empty(&[&s.dir_wide, &s.v_wide, &s.sess_wide], dot),
                s.limits_wide.as_str(),
                s.tok_details_med.as_str(),
            ),
            2 => (
                join_non_empty(&[&s.dir_wide, &s.v_wide, &s.sess_wide], dot),
                s.limits_med.as_str(),
                s.tok_details_med.as_str(),
            ),
            3 => (
                join_non_empty(&[&s.dir_med, &s.v_med, &s.sess_med], dot),
                s.limits_med.as_str(),
                s.tok_details_med.as_str(),
            ),
            4 => (
                join_non_empty(&[&s.dir_med, &s.v_med, &s.sess_med], dot),
                s.limits_med.as_str(),
                "",
            ),
            5 => (
                join_non_empty(&[&s.dir_narrow, &s.v_narrow], dot),
                s.limits_med.as_str(),
                "",
            ),
            6 => (
                join_non_empty(&[&s.dir_narrow, &s.v_narrow], dot),
                s.limits_narrow.as_str(),
                "",
            ),
            7 => (
                join_non_empty(&[&s.dir_narrow], dot),
                s.limits_narrow.as_str(),
                "",
            ),
            8 => (join_non_empty(&[&s.dir_narrow], dot), "", ""),
            _ => (String::new(), "", ""),
        };

        let (r1_left, r2_left) = align_left_columns(p1, ctx_seg, p2, tok_seg, dot);
        ((r1_left, r1_right), (r2_left, r2_right.to_string()))
    })
}
