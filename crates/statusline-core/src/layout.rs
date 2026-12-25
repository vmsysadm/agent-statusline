use crate::ansi::{truncate_to_visible_width, visible_len};

/// Join non-empty items with a separator.
pub fn join_non_empty(items: &[&str], sep: &str) -> String {
    items
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(sep)
}

/// Right-align two segments within a given column width.
pub fn right_align(left: &str, right: &str, total_cols: usize) -> String {
    if right.is_empty() {
        return left.to_string();
    }
    let left_vis = visible_len(left);
    let right_vis = visible_len(right);

    let pad = if total_cols > left_vis + right_vis {
        total_cols - left_vis - right_vis
    } else {
        1
    };

    format!("{}{}{}", left, " ".repeat(pad), right)
}

/// Pad a string on the right with spaces to reach `target_len` visible columns.
pub fn pad_to_visible_len(s: &str, target_len: usize) -> String {
    format!(
        "{}{}",
        s,
        " ".repeat(target_len.saturating_sub(visible_len(s)))
    )
}

/// Align two left-side row prefixes so their secondary segments (`col2_row1`, `col2_row2`)
/// start in the same column when both rows have both parts.
pub fn align_left_columns(
    p1: String,
    col2_row1: &str,
    p2: String,
    col2_row2: &str,
    dot: &str,
) -> (String, String) {
    let p1_len = visible_len(&p1);
    let p2_len = visible_len(&p2);

    if !col2_row1.is_empty() && !col2_row2.is_empty() && p1_len > 0 && p2_len > 0 {
        let max_p = p1_len.max(p2_len);
        let p1_pad = pad_to_visible_len(&p1, max_p);
        let p2_pad = pad_to_visible_len(&p2, max_p);
        (
            format!("{}{}{}", p1_pad, dot, col2_row1),
            format!("{}{}{}", p2_pad, dot, col2_row2),
        )
    } else {
        let r1 = if col2_row1.is_empty() {
            p1
        } else if p1.is_empty() {
            col2_row1.to_string()
        } else {
            format!("{}{}{}", p1, dot, col2_row1)
        };
        let r2 = if col2_row2.is_empty() {
            p2
        } else if p2.is_empty() {
            col2_row2.to_string()
        } else {
            format!("{}{}{}", p2, dot, col2_row2)
        };
        (r1, r2)
    }
}

/// Parameters controlling responsive 1-line / 2-line layout.
pub struct LayoutSpec<'a> {
    pub cols: usize,
    pub margin: usize,
    pub single_line_min_cols: usize,
    pub single_line_gap: usize,
    pub drop_blank_lines: bool,
    pub line1_wide: &'a str,
    pub line2_wide: &'a str,
}

/// Render a 1-line or 2-line responsive status line using caller-supplied degradation tiers.
pub fn render_responsive<F>(
    spec: &LayoutSpec<'_>,
    fallback_idx: usize,
    candidate: F,
) -> Vec<String>
where
    F: Fn(usize) -> ((String, String), (String, String)),
{
    let target_cols = spec.cols.saturating_sub(spec.margin);
    let len1_wide = visible_len(spec.line1_wide);
    let len2_wide = visible_len(spec.line2_wide);

    let mut output_lines = Vec::new();

    if spec.cols >= spec.single_line_min_cols
        && target_cols >= (len1_wide + len2_wide + spec.single_line_gap)
    {
        output_lines.push(right_align(spec.line1_wide, spec.line2_wide, target_cols));
    }

    if output_lines.is_empty() {
        let ((r1_left, r1_right), (r2_left, r2_right)) = (0..fallback_idx)
            .map(&candidate)
            .find(|((l1, r1), (l2, r2))| {
                let l1_vis = visible_len(l1);
                let r1_vis = visible_len(r1);
                let req1 = if r1_vis == 0 {
                    l1_vis
                } else {
                    l1_vis + 1 + r1_vis
                };

                let l2_vis = visible_len(l2);
                let r2_vis = visible_len(r2);
                let req2 = if r2_vis == 0 {
                    l2_vis
                } else {
                    l2_vis + 1 + r2_vis
                };

                req1 <= target_cols && req2 <= target_cols
            })
            .unwrap_or_else(|| candidate(fallback_idx));

        let mut line1_str = right_align(&r1_left, &r1_right, target_cols);
        if visible_len(&line1_str) > target_cols {
            line1_str = truncate_to_visible_width(&line1_str, target_cols);
        }

        let mut line2_str = right_align(&r2_left, &r2_right, target_cols);
        if visible_len(&line2_str) > target_cols {
            line2_str = truncate_to_visible_width(&line2_str, target_cols);
        }

        output_lines.push(line1_str);
        output_lines.push(line2_str);
    }

    if spec.drop_blank_lines {
        output_lines.retain(|l| visible_len(l.trim()) > 0);
    }

    output_lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_join_non_empty() {
        assert_eq!(join_non_empty(&["a", "", "b", "c"], " | "), "a | b | c");
        assert_eq!(join_non_empty(&["", ""], " | "), "");
    }

    #[test]
    fn test_right_align_empty_right_has_no_trailing_spaces() {
        assert_eq!(right_align("left", "", 40), "left");
        assert_eq!(right_align("left", "right", 12), "left   right");
    }

    #[test]
    fn test_align_left_columns() {
        let (r1, r2) = align_left_columns("short".into(), "CTX", "much longer".into(), "TOK", " | ");
        assert_eq!(r1, "short       | CTX");
        assert_eq!(r2, "much longer | TOK");
    }
}
