use std::fs;
use std::path::{Path, PathBuf};

/// Parse the contents of a git `HEAD` file into a branch name, or a short hash when detached.
fn parse_head(content: &str) -> Option<String> {
    let trimmed = content.trim();
    if let Some(r) = trimmed.strip_prefix("ref: ") {
        let r = r.trim();
        return Some(r.strip_prefix("refs/heads/").unwrap_or(r).to_string());
    }
    if trimmed.len() >= 7 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(trimmed[..7].to_string());
    }
    None
}

/// Find the git directory for `cwd`, walking up to the repository root.
///
/// A `.git` *file* -- a linked worktree or a submodule -- names the real git directory on its
/// `gitdir:` line, relative to the file itself unless absolute.
fn find_git_dir(cwd: &str) -> Option<PathBuf> {
    let mut dir = Some(Path::new(cwd));
    while let Some(d) = dir {
        let dot_git = d.join(".git");
        if let Ok(meta) = fs::metadata(&dot_git) {
            if meta.is_dir() {
                return Some(dot_git);
            }
            let content = fs::read_to_string(&dot_git).ok()?;
            let target = content
                .lines()
                .find_map(|l| l.strip_prefix("gitdir:"))?
                .trim();
            return Some(d.join(target));
        }
        dir = d.parent();
    }
    None
}

/// Read the current git branch for a working directory.
///
/// Reads `HEAD` directly instead of spawning git: the status line runs on every refresh, and a
/// process spawn costs more than the whole render.
pub fn get_git_branch(cwd: &str) -> Option<String> {
    if cwd.is_empty() {
        return None;
    }
    let git_dir = find_git_dir(cwd)?;
    parse_head(&fs::read_to_string(git_dir.join("HEAD")).ok()?)
}

/// The part of `path` below `home`, or `None` when `path` is not inside it.
///
/// Matching on whole components: `/home/user` must not claim `/home/username`.
fn strip_home<'a>(path: &'a str, home: &str) -> Option<&'a str> {
    let home = home.trim_end_matches(['/', '\\']);
    if home.is_empty() {
        return None;
    }
    let rest = path.strip_prefix(home)?;
    (rest.is_empty() || rest.starts_with(['/', '\\'])).then_some(rest)
}

/// Shorten a path for display, with home-directory replacement.
pub fn get_shortened_path(path: &str, max_len: usize, home_path: &str) -> String {
    if path.is_empty() {
        return String::new();
    }
    let short_path = match strip_home(path, home_path) {
        Some(rest) => format!("~{}", rest),
        None => path.to_string(),
    };

    let leaf = || {
        Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path)
            .to_string()
    };

    if max_len == 0 {
        if short_path == "~" {
            "~".to_string()
        } else {
            leaf()
        }
    } else if short_path.chars().count() > max_len {
        format!("...{}", leaf())
    } else {
        short_path
    }
}

/// Format a git branch name with icon and color.
pub fn format_branch(
    branch: Option<&str>,
    max_len: usize,
    fg_blue: &str,
    icon_branch: &str,
    reset: &str,
) -> String {
    if let Some(name) = branch {
        let mut b_name = name.to_string();
        if max_len > 0 && b_name.chars().count() > max_len {
            b_name = format!("{}..", b_name.chars().take(max_len).collect::<String>());
        }
        format!("{}{}{} {}{}", fg_blue, icon_branch, reset, b_name, reset)
    } else {
        String::new()
    }
}

/// Prefix a segment body with its icon, or leave the body bare when the icon set has none.
pub fn labeled(color: &str, icon: &str, body: &str, reset: &str) -> String {
    if icon.is_empty() {
        body.to_string()
    } else {
        format!("{}{}{} {}", color, icon, reset, body)
    }
}

/// Build a progress bar string (unicode block or ASCII).
pub fn make_bar(
    pct: f64,
    len: usize,
    fill_color: &str,
    fg_gray: &str,
    reset: &str,
    use_ascii: bool,
) -> String {
    let pct_int = pct.clamp(0.0, 100.0);
    let mut filled = ((pct_int * len as f64) / 100.0).round() as usize;
    if pct_int > 0.0 && filled == 0 {
        filled = 1;
    }

    if use_ascii {
        let empty = len.saturating_sub(filled);
        let mut bar = String::with_capacity(len + fill_color.len() + reset.len() + 2);
        bar.push('[');
        bar.push_str(fill_color);
        for _ in 0..filled {
            bar.push('=');
        }
        bar.push_str(reset);
        for _ in 0..empty {
            bar.push(' ');
        }
        bar.push(']');
        bar
    } else {
        let remainder = ((pct_int * len as f64) % 100.0).floor() as usize;

        let block_full = '\u{2588}';
        let block_dark = '\u{2593}';
        let block_med = '\u{2592}';
        let block_light = '\u{2591}';

        let mut bar = String::with_capacity(len * 16);
        for i in 0..len {
            if i < filled {
                bar.push_str(fill_color);
                bar.push(block_full);
                bar.push_str(reset);
            } else if i == filled {
                let partial_block = if remainder >= 75 {
                    block_dark
                } else if remainder >= 50 {
                    block_med
                } else {
                    block_light
                };
                bar.push_str(fill_color);
                bar.push(partial_block);
                bar.push_str(reset);
                bar.push_str(fg_gray);
            } else {
                bar.push_str(fg_gray);
                bar.push(block_light);
                bar.push_str(reset);
            }
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::visible_len;

    #[test]
    fn test_make_bar() {
        let bar = make_bar(100.0, 5, "", "", "", false);
        assert_eq!(visible_len(&bar), 5);
        let bar_ascii = make_bar(50.0, 6, "", "", "", true);
        assert_eq!(visible_len(&bar_ascii), 8);
        assert_eq!(bar_ascii, "[===   ]");
        let bar_ascii_low = make_bar(4.2, 15, "", "", "", true);
        assert_eq!(bar_ascii_low, "[=              ]");
    }

    #[test]
    fn test_get_shortened_path_component_boundary() {
        assert_eq!(
            get_shortened_path("/home/username/proj", 40, "/home/user"),
            "/home/username/proj"
        );
        assert_eq!(
            get_shortened_path("/home/user/proj", 40, "/home/user"),
            "~/proj"
        );
        assert_eq!(get_shortened_path("/home/user", 0, "/home/user"), "~");
    }

    #[test]
    fn test_parse_head() {
        assert_eq!(parse_head("ref: refs/heads/main\n"), Some("main".to_string()));
        assert_eq!(
            parse_head("ref: refs/heads/feat/foo\n"),
            Some("feat/foo".to_string())
        );
        assert_eq!(
            parse_head("0123456789abcdef0123456789abcdef01234567\n"),
            Some("0123456".to_string())
        );
        assert_eq!(parse_head("not a hash"), None);
    }

    #[test]
    fn test_labeled() {
        assert_eq!(labeled("\x1b[32m", "", "body", "\x1b[0m"), "body");
        assert_eq!(
            labeled("\x1b[32m", "DIR:", "body", "\x1b[0m"),
            "\x1b[32mDIR:\x1b[0m body"
        );
    }
}
