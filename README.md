# agent-statusline

High-performance Rust status lines for **Antigravity CLI** (`agy-statusline`) and **Claude Code** (`cc-statusline`), unified in a single Cargo workspace with a shared `statusline-core` crate and cross-platform installers.

> **Using a coding agent on a new machine?** Point the agent to this repo and tell it to follow [AGENTS.md](AGENTS.md). It detects the active agent and OS and runs the matching installer.

## Screenshots (Antigravity CLI)

| Wide Layout | Medium Layout |
| --- | --- |
| ![Wide Layout](docs/statusline_dual.png) | ![Medium Layout](docs/statusline_single.png) |

## ASCII Preview (Claude Code, 150 cols)

```text
! YOLO | MOD: Opus 5.5 (xhigh)               | CTX: [==             ] 12.8% (128.2K/1.0M)                         $1.23 | LOC: +156 -23 | TIME: 45m
DIR: ~/my-project | GIT: main | ID: 3f9c2a71 | TOK: (5.6K in/1.2K out/117.8K cache/4.8K write) 91% hit      [=    ] 24% 5h 2h5m  [==   ] 41% 7d 3d4h
```

## Architecture

| Crate | Purpose |
| --- | --- |
| `crates/statusline-core` | Shared ANSI helpers, `Palette` & `IconLookup`, responsive 1/2-line layout engine, worktree-aware git branch reader, path shortener, and progress bars. |
| `crates/agy-statusline` | Antigravity CLI binary: agent state, model + 5h/weekly quotas (Gemini + 3P providers), context/tokens, artifacts/subagents/tasks, sandbox, YOLO detection, and OSC terminal tab titles. |
| `crates/cc-statusline` | Claude Code binary: permission mode (`YOLO`, `PLAN`, `ACCEPT-EDITS`, `AUTO`, `DONT-ASK`), model/effort/fast mode, context/tokens/prompt cache, cost/lines/time, rate limits, and optional local HTTP backend metrics (Basalt/Strata). |

## Quick Install

Requires Rust / Cargo (`https://rustup.rs`). Both installers preserve existing user configs, back up any previous `statusLine` entry in `settings.json`, and run a smoke check.

### Windows (PowerShell)

```powershell
git clone https://github.com/vmsysadm/agent-statusline.git
cd agent-statusline

# Auto-detect installed agents (interactive confirmation)
.\install.ps1

# Target a specific agent unattended
.\install.ps1 -Agent agy -Mode Unattended
.\install.ps1 -Agent claude -Mode Unattended

# Plain ASCII mode (no Nerd Font) or local LLM backend (Basalt/Strata)
.\install.ps1 -Agent claude -Mode Unattended -LocalBackend
.\install.ps1 -Agent all -Mode Unattended -Ascii

# Preview without changing files
.\install.ps1 -Agent all -Mode DryRun
```

### Linux / macOS (Bash)

```bash
git clone https://github.com/vmsysadm/agent-statusline.git
cd agent-statusline

# Auto-detect installed agents
./install.sh

# Target a specific agent unattended
./install.sh --agent claude --unattended
./install.sh --agent claude --unattended --local-backend
./install.sh --agent all --unattended --ascii

# Preview without changing files
./install.sh --agent all --dry-run
```

## Configuration

| Agent | Default Config Path | Override Env Var |
| --- | --- | --- |
| Antigravity CLI | `~/.gemini/antigravity-cli/statusline_config.json` | `USE_ASCII`, `USE_NERD_FONTS` |
| Claude Code | `${CLAUDE_CONFIG_DIR:-~/.claude}/cc-statusline/statusline_config.json` | `CC_STATUSLINE_CONFIG`, `USE_ASCII`, `USE_NERD_FONTS` |

### Local Backend Options (`cc-statusline`)

When running Claude Code against a local HTTP backend (Basalt or Strata via `ANTHROPIC_BASE_URL=http://...`):

- `"backend_metrics": true` — probes `ANTHROPIC_BASE_URL` (`/api/state/stream` with optional `ANTHROPIC_AUTH_TOKEN`) for session-scoped decode tok/s, prefill tok/s, and cache reuse %. Automatically ignores `https://` cloud endpoints.
- `"hide_cost": true` — hides the `$0.00` cost segment.
- `"hide_bypass": true` — hides the `YOLO` badge when Claude Code already displays bypass permissions.

You can enable `backend_metrics` and `hide_cost` during install with `-LocalBackend` (Windows) or `--local-backend` (Linux/macOS).

## Build and Test

```bash
cargo test --workspace
cargo build --release --workspace
```

Manual smoke checks:

```bash
# Claude Code
COLUMNS=150 ./target/release/cc-statusline < crates/cc-statusline/tests/fixtures/full.json

# Antigravity CLI title probe
echo '{}' | ./target/release/agy-statusline --print-title
```

## Uninstall

```powershell
# Windows
.\uninstall.ps1 -Agent auto        # add -Purge to delete config files too
```

```bash
# Linux / macOS
./uninstall.sh --agent auto        # add --purge to delete config files too
```

Both uninstallers restore any `statusLine` entry that was backed up during installation.

## Credits & License

- Derived from [agy-statusline](https://codeberg.org/jochenkirstaetter/agy-statusline) by **Jochen Kirstätter**.
- Consolidates `vmsysadm/agy-statusline-win` and `vmsysadm/cc-statusline`.
- Licensed under the **MIT License**.
