---
status: active
---

# Agent Guide (`agent-statusline`)

This repository builds native Rust status line binaries for **Antigravity CLI** (`agy-statusline`) and **Claude Code** (`cc-statusline`) from a single Cargo workspace sharing `statusline-core`.

## Auto-Install Instructions for Coding Agents

If a user points you to this repository to install a status line on the current machine, follow these steps:

### 1. Identify Target Agent and OS

| If you are running as | `--agent` / `-Agent` value | Binary installed | Config location |
| --- | --- | --- | --- |
| Antigravity CLI (`agy`) | `agy` | `agy-statusline` | `~/.gemini/antigravity-cli/statusline_config.json` |
| Claude Code (`claude`) | `claude` | `cc-statusline` | `${CLAUDE_CONFIG_DIR:-~/.claude}/cc-statusline/statusline_config.json` |
| Both or unspecified | `auto` | Detects existing config directories | Both above |

Check optional flags before running:
- **No Nerd Font / plain terminal / Windows Server:** add `-Ascii` (Windows) or `--ascii` (Linux/macOS).
- **Local HTTP LLM backend (Basalt/Strata):** if `ANTHROPIC_BASE_URL` starts with `http://`, add `-LocalBackend` (Windows) or `--local-backend` (Linux/macOS) when installing for `claude`. This enables `"backend_metrics": true` and `"hide_cost": true`.

### 2. Verify Prerequisite

Verify `cargo` is on `PATH` (`cargo --version`). If Cargo is missing, inform the user and do not install Rust without confirmation.

### 3. Preview and Install

Run a dry run first if the user wants to inspect changes, then install:

**Windows (PowerShell):**
```powershell
.\install.ps1 -Agent <agy|claude|auto> -Mode DryRun
.\install.ps1 -Agent <agy|claude|auto> -Mode Unattended
```

**Linux / macOS (Bash):**
```bash
./install.sh --agent <agy|claude|auto> --dry-run
./install.sh --agent <agy|claude|auto> --unattended
```

### 4. Smoke Verification

Both installers run a smoke test automatically. You can also test manually:
- Antigravity CLI: `'{}' | ~/.gemini/antigravity-cli/agy-statusline --print-title`
- Claude Code: `'{}' | ~/.claude/cc-statusline/cc-statusline`

## Development & Testing

```bash
cargo test --workspace
cargo build --release --workspace
```

## Workspace Structure & Boundaries

- `crates/statusline-core/` — Shared ANSI helpers, color palette & icon lookup, responsive 1/2-line layout engine, and git/path/progress-bar widgets.
- `crates/agy-statusline/` — Antigravity CLI status line, session activity probes, Windows parent-process YOLO check (`#[cfg(windows)]`), and OSC terminal title integration.
- `crates/cc-statusline/` — Claude Code status line, permission-mode resolver (`#[cfg(target_os = "linux")]` `/proc` inspection + transcript scan), rate-limit windows, and Basalt/Strata local backend metrics.
- `install.ps1` / `uninstall.ps1` — Windows installer and uninstaller.
- `install.sh` / `uninstall.sh` — Linux/macOS installer and uninstaller.
- `docs/` and `scripts/` — Payload docs, screenshots, and Antigravity tab-title E2E test harness.
