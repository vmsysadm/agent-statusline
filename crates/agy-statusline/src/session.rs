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

/// Decision on whether and where this statusline invocation may paint the terminal title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TitleTarget {
    /// A headless agy ancestor owns this invocation — never touch any console.
    Suppressed,
    /// Allowed to paint the terminal title. `agy_pids` lists every invoking `agy` ancestor
    /// (nearest first) so Windows can reattach to its console when the CLI spawns statusline
    /// commands with `CREATE_NO_WINDOW` (which otherwise gives the child a private hidden
    /// console whose `CONOUT$` writes vanish on exit).
    Allowed { agy_pids: Vec<u32> },
}

/// Resolve title ownership from the invoking ancestor chain (excluding the statusline itself).
fn resolve_title_target(ancestors: &[procinfo::ProcessEntry]) -> TitleTarget {
    let mut agy_pids = Vec::new();

    for entry in ancestors {
        if let Some(cmd) = entry.cmdline.as_deref() {
            if is_agy_cli(cmd) {
                if is_headless(cmd) {
                    return TitleTarget::Suppressed;
                }
                agy_pids.push(entry.pid);
            }
        }
    }

    TitleTarget::Allowed { agy_pids }
}

/// Decide whether this statusline invocation is allowed to repaint the terminal title, and
/// identify any interactive `agy` ancestor PIDs whose console it may need to reattach to.
///
/// Falls back to `Allowed { agy_pids: [] }` whenever no headless agy ancestor is found — a
/// manual run, a non-Windows build, or a chain link that could not be opened. That keeps the
/// previous behaviour for every case the walk cannot speak to, and only suppresses a write
/// when a borrowed console is positively identified.
pub(crate) fn title_target() -> TitleTarget {
    let chain = procinfo::ancestry(MAX_DEPTH);
    if chain.len() <= 1 {
        return TitleTarget::Allowed { agy_pids: Vec::new() };
    }
    resolve_title_target(&chain[1..])
}

#[cfg(test)]
mod tests {
    use super::*;

    const AGY: &str = r#""C:\Users\u\AppData\Local\agy\bin\agy.exe""#;

    fn entries(ancestors: &[&str]) -> Vec<procinfo::ProcessEntry> {
        ancestors
            .iter()
            .enumerate()
            .map(|(i, c)| procinfo::ProcessEntry {
                pid: 1000 + i as u32,
                cmdline: Some((*c).to_string()),
            })
            .collect()
    }

    fn owns(ancestors: &[&str]) -> bool {
        !matches!(resolve_title_target(&entries(ancestors)), TitleTarget::Suppressed)
    }

    #[test]
    fn test_ownership_decision() {
        assert_eq!(
            resolve_title_target(&entries(&[AGY])),
            TitleTarget::Allowed { agy_pids: vec![1000] }
        );
        assert!(owns(&[&format!("{} --continue", AGY)]));
        assert!(owns(&[&format!("{} --prompt-interactive \"hi\"", AGY)]));
        assert!(owns(&[&format!("{} -i \"use --print later\"", AGY)]));
        assert_eq!(
            resolve_title_target(&entries(&["pwsh -p", AGY])),
            TitleTarget::Allowed { agy_pids: vec![1001] }
        );
        assert!(owns(&[AGY, "git log -p"]));
        assert_eq!(
            resolve_title_target(&entries(&[])),
            TitleTarget::Allowed { agy_pids: vec![] }
        );

        // Headless eval children and descendants never touch the console title.
        assert!(!owns(&[&format!("{} -p \"eval case 3\"", AGY)]));
        assert!(!owns(&[&format!("{} --print=hi", AGY), AGY]));
        assert!(!owns(&[AGY, &format!("{} -p \"eval case 3\"", AGY)]));
    }

    #[test]
    fn test_self_fork_still_owns_title() {
        assert_eq!(
            resolve_title_target(&entries(&[AGY, AGY])),
            TitleTarget::Allowed { agy_pids: vec![1000, 1001] }
        );
        assert!(owns(&[
            &format!("{} --continue", AGY),
            &format!("{} --continue", AGY),
        ]));
    }
}
