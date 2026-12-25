//! Which agy session owns the console the statusline may write to.
//!
//! The statusline writes its terminal-title escape sequence straight to the console
//! buffer (`CONOUT$`), which is *shared by every process attached to that console*. A
//! child `agy -p` inherits its parent's console, so its statusline refreshes land on the
//! parent's tab title — an eval run spawning a dozen headless sessions overwrites the
//! interactive session's title a dozen times a second.
//!
//! Stdout is not affected: each session's statusline text goes back to whoever invoked it.
//! Only the console write crosses sessions, so only it is gated here.
//!
//! Ownership is decided from the invoking process chain: a headless session (`-p` /
//! `--print` / `--prompt`) has no tab of its own, so anything it paints lands on the tab
//! of whoever started it. The whole chain is checked, not just the nearest CLI, so a
//! session spawned *by* a headless session stays silent too.
//!
//! Counting agy processes would be the obvious shortcut and is wrong: a CLI that forks or
//! re-execs itself appears twice in the chain for a single session, which would silence a
//! perfectly ordinary interactive session. Only the print-mode flag distinguishes a
//! session that owns a console from one that borrows it.

use crate::procinfo;

/// How far up the process tree to look for the invoking agy CLI. The statusline may be
/// launched through a shell wrapper, so the CLI is not always the immediate parent.
const MAX_DEPTH: usize = 12;

/// Executable stem of the Antigravity CLI.
const AGY_EXE_STEM: &str = "agy";

/// Flags that put the CLI in non-interactive print mode. `--prompt-interactive` (and its
/// `-i` alias) keeps a real session on the console and is deliberately absent.
const HEADLESS_FLAGS: [&str; 3] = ["p", "print", "prompt"];

/// True when the command line belongs to the Antigravity CLI itself.
fn is_agy_cli(cmdline: &str) -> bool {
    procinfo::executable_stem(cmdline).as_deref() == Some(AGY_EXE_STEM)
}

/// True when an agy command line runs a single prompt non-interactively.
///
/// Go's flag package accepts `-print`, `--print`, and `--print=value` alike, so the
/// argument is normalised to its bare flag name before matching. Matching whole names
/// keeps `--prompt-interactive` out.
fn is_headless(cmdline: &str) -> bool {
    procinfo::split_args(cmdline).iter().skip(1).any(|arg| {
        let name = arg.trim_start_matches('-');
        if name.len() == arg.len() {
            return false; // a bare word, not a flag
        }
        let name = name.split('=').next().unwrap_or(name);
        HEADLESS_FLAGS.contains(&name)
    })
}

/// True when this statusline invocation is allowed to repaint the terminal title.
///
/// Falls back to `true` whenever no headless agy ancestor is found — a manual run, a
/// non-Windows build, or a chain link that could not be opened. That keeps the previous
/// behaviour for every case the walk cannot speak to, and only suppresses a write when a
/// borrowed console is positively identified.
pub(crate) fn owns_terminal_title() -> bool {
    // Index 0 is the statusline itself; every entry above it is a potential invoker.
    !procinfo::ancestry(MAX_DEPTH)
        .iter()
        .skip(1)
        .filter_map(|e| e.cmdline.as_deref())
        .any(|c| is_agy_cli(c) && is_headless(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    const AGY: &str = r#""C:\Users\u\AppData\Local\agy\bin\agy.exe""#;

    fn owns(ancestors: &[&str]) -> bool {
        !ancestors.iter().any(|c| is_agy_cli(c) && is_headless(c))
    }

    #[test]
    fn test_ownership_decision() {
        assert!(owns(&[AGY]));
        assert!(owns(&[&format!("{} --continue", AGY)]));
        assert!(owns(&[&format!("{} --prompt-interactive \"hi\"", AGY)]));
        assert!(owns(&[&format!("{} -i \"use --print later\"", AGY)]));
        assert!(owns(&["pwsh -p", AGY]));
        assert!(owns(&[AGY, "git log -p"]));
        assert!(owns(&[]));

        // Headless eval children and descendants never touch the console title.
        assert!(!owns(&[&format!("{} -p \"eval case 3\"", AGY)]));
        assert!(!owns(&[&format!("{} --print=hi", AGY), AGY]));
        assert!(!owns(&[AGY, &format!("{} -p \"eval case 3\"", AGY)]));
    }

    #[test]
    fn test_self_fork_still_owns_title() {
        assert!(owns(&[AGY, AGY]));
        assert!(owns(&[
            &format!("{} --continue", AGY),
            &format!("{} --continue", AGY),
        ]));
    }
}
