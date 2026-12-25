#!/usr/bin/env bash
# Install agy-statusline and/or cc-statusline from the agent-statusline workspace on Linux/macOS.
#
# usage: ./install.sh [OPTIONS]
#   --agent auto|agy|claude|all   Target coding agent (default: auto)
#   --refresh SECONDS             Claude Code idle refreshInterval (default: 30; 0 omits it)
#   --ascii                       Use plain ASCII config instead of Nerd Fonts
#   --local-backend               Enable backend_metrics and hide_cost for Claude Code
#   --force-config                Overwrite existing statusline_config.json
#   --skip-build                  Install already-built target/release binaries
#   --unattended, -y              Do not prompt for confirmation
#   --dry-run                     Show actions without modifying files
#   -h, --help                    Show this help
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
AGENT="auto"
REFRESH=30
USE_ASCII=0
LOCAL_BACKEND=0
FORCE_CONFIG=0
SKIP_BUILD=0
UNATTENDED=0
DRY_RUN=0

while [ $# -gt 0 ]; do
    case "$1" in
        --agent) AGENT="${2:?--agent needs a value}"; shift 2 ;;
        --agent=*) AGENT="${1#*=}"; shift ;;
        --refresh) REFRESH="${2:?--refresh needs a value}"; shift 2 ;;
        --refresh=*) REFRESH="${1#*=}"; shift ;;
        --ascii) USE_ASCII=1; shift ;;
        --local-backend) LOCAL_BACKEND=1; shift ;;
        --force-config) FORCE_CONFIG=1; shift ;;
        --skip-build) SKIP_BUILD=1; shift ;;
        --unattended|-y) UNATTENDED=1; shift ;;
        --dry-run) DRY_RUN=1; shift ;;
        -h|--help) sed -n '2,13p' "$0"; exit 0 ;;
        *) echo "Unknown option: $1" >&2; exit 2 ;;
    esac
done

case "${AGENT}" in
    auto|agy|claude|all) ;;
    *) echo "--agent must be auto, agy, claude, or all" >&2; exit 2 ;;
esac
case "${REFRESH}" in
    ''|*[!0-9]*) echo "--refresh must be a whole number of seconds" >&2; exit 2 ;;
esac

run_py() {
    if command -v uv >/dev/null 2>&1; then
        uv run --no-project --quiet python3 - "$@"
    elif command -v python3 >/dev/null 2>&1; then
        python3 - "$@"
    else
        echo "Error: uv or python3 is required to update JSON settings safely." >&2
        exit 1
    fi
}

AGY_DIR="${HOME}/.gemini/antigravity-cli"
CLAUDE_DIR="${CLAUDE_CONFIG_DIR:-${HOME}/.claude}"

TARGETS=()
case "${AGENT}" in
    agy) TARGETS=("agy") ;;
    claude) TARGETS=("claude") ;;
    all) TARGETS=("agy" "claude") ;;
    auto)
        [ -d "${AGY_DIR}" ] && TARGETS+=("agy")
        [ -d "${CLAUDE_DIR}" ] && TARGETS+=("claude")
        if [ ${#TARGETS[@]} -eq 0 ]; then
            echo "Error: No agent config dir found (${AGY_DIR} or ${CLAUDE_DIR}). Pass --agent agy|claude|all." >&2
            exit 1
        fi
        ;;
esac

CONFIG_FILE="statusline_config.json"
[ "${USE_ASCII}" = 1 ] && CONFIG_FILE="ascii_statusline_config.json"

echo "[STATUS] Selected agents: ${TARGETS[*]}"

if [ "${SKIP_BUILD}" = 0 ] && ! command -v cargo >/dev/null 2>&1; then
    echo "Error: cargo is not installed. Install Rust (https://rustup.rs) or pass --skip-build." >&2
    exit 1
fi

if [ "${DRY_RUN}" = 0 ] && [ "${UNATTENDED}" = 0 ] && [ -t 0 ]; then
    read -r -p "Install status line for [${TARGETS[*]}] (${CONFIG_FILE})? [y/N] " reply
    case "${reply}" in
        y|Y) ;;
        *) echo "[STATUS] Operation stopped by user."; exit 0 ;;
    esac
fi

PACKAGES=()
for t in "${TARGETS[@]}"; do
    [ "${t}" = "agy" ] && PACKAGES+=("-p" "agy-statusline")
    [ "${t}" = "claude" ] && PACKAGES+=("-p" "cc-statusline")
done

if [ "${DRY_RUN}" = 1 ]; then
    echo "[STATUS] DRY RUN MODE: No files will change."
    [ "${SKIP_BUILD}" = 0 ] && echo "[STATUS] Action: cargo build --release ${PACKAGES[*]}"
elif [ "${SKIP_BUILD}" = 0 ]; then
    echo "[STATUS] Building release binaries..."
    (cd "${SCRIPT_DIR}" && cargo build --release --quiet "${PACKAGES[@]}")
fi

install_agy() {
    local local_bin="${SCRIPT_DIR}/target/release/agy-statusline"
    local src_cfg="${SCRIPT_DIR}/crates/agy-statusline/${CONFIG_FILE}"
    local bin_target="${AGY_DIR}/agy-statusline"
    local cfg_target="${AGY_DIR}/statusline_config.json"
    local prev_path="${AGY_DIR}/previous_statusline.json"
    local settings_path="${AGY_DIR}/settings.json"

    if [ "${DRY_RUN}" = 1 ]; then
        echo "[STATUS] [agy] Action: install ${local_bin} -> ${bin_target}"
        echo "[STATUS] [agy] Action: config ${src_cfg} -> ${cfg_target} (force=${FORCE_CONFIG})"
        echo "[STATUS] [agy] Action: set statusLine in ${settings_path}"
        return
    fi

    [ -x "${local_bin}" ] || { echo "Error: binary not found at ${local_bin}" >&2; exit 1; }
    mkdir -p "${AGY_DIR}"
    install -m 755 "${local_bin}" "${bin_target}.new"
    mv -f "${bin_target}.new" "${bin_target}"

    if [ "${FORCE_CONFIG}" = 1 ] || [ ! -f "${cfg_target}" ]; then
        cp "${src_cfg}" "${cfg_target}"
        echo "[STATUS] [agy] Installed config (${CONFIG_FILE}) to ${cfg_target}."
    else
        echo "[STATUS] [agy] Preserved existing config at ${cfg_target}."
    fi

    run_py "${settings_path}" "${bin_target}" "${prev_path}" <<'EOF'
import json, os, sys

settings_path, binary, previous_path = sys.argv[1], sys.argv[2], sys.argv[3]
settings = {}
if os.path.exists(settings_path):
    with open(settings_path, encoding="utf-8") as f:
        settings = json.load(f)

current = settings.get("statusLine")
if current is not None and not (isinstance(current, dict) and current.get("command") == binary):
    with open(previous_path, "w", encoding="utf-8") as f:
        json.dump(current, f, indent=2, ensure_ascii=False)

settings["statusLine"] = {"command": binary, "enabled": True}
tmp = settings_path + ".agent-statusline.tmp"
with open(tmp, "w", encoding="utf-8") as f:
    json.dump(settings, f, indent=2, ensure_ascii=False)
    f.write("\n")
os.replace(tmp, settings_path)
EOF
    echo "[STATUS] [agy] Updated ${settings_path}."
    echo "{}" | "${bin_target}" --print-title >/dev/null
    echo "[STATUS] [agy] Smoke test passed."
}

install_claude() {
    local local_bin="${SCRIPT_DIR}/target/release/cc-statusline"
    local src_cfg="${SCRIPT_DIR}/crates/cc-statusline/${CONFIG_FILE}"
    local target_dir="${CLAUDE_DIR}/cc-statusline"
    local bin_target="${target_dir}/cc-statusline"
    local cfg_target="${target_dir}/statusline_config.json"
    local prev_path="${target_dir}/previous_statusline.json"
    local settings_path="${CLAUDE_DIR}/settings.json"

    if [ "${DRY_RUN}" = 1 ]; then
        echo "[STATUS] [claude] Action: install ${local_bin} -> ${bin_target}"
        echo "[STATUS] [claude] Action: config ${src_cfg} -> ${cfg_target} (force=${FORCE_CONFIG}, local_backend=${LOCAL_BACKEND})"
        echo "[STATUS] [claude] Action: set statusLine in ${settings_path} (refresh=${REFRESH})"
        return
    fi

    [ -x "${local_bin}" ] || { echo "Error: binary not found at ${local_bin}" >&2; exit 1; }
    mkdir -p "${target_dir}"
    install -m 755 "${local_bin}" "${bin_target}.new"
    mv -f "${bin_target}.new" "${bin_target}"

    if [ "${FORCE_CONFIG}" = 1 ] || [ ! -f "${cfg_target}" ]; then
        cp "${src_cfg}" "${cfg_target}"
        echo "[STATUS] [claude] Installed config (${CONFIG_FILE}) to ${cfg_target}."
    else
        echo "[STATUS] [claude] Preserved existing config at ${cfg_target}."
    fi

    if [ "${LOCAL_BACKEND}" = 1 ]; then
        run_py "${cfg_target}" <<'EOF'
import json, os, sys
p = sys.argv[1]
with open(p, encoding="utf-8") as f:
    cfg = json.load(f)
cfg["backend_metrics"] = True
cfg["hide_cost"] = True
tmp = p + ".tmp"
with open(tmp, "w", encoding="utf-8") as f:
    json.dump(cfg, f, indent=2, ensure_ascii=False)
    f.write("\n")
os.replace(tmp, p)
EOF
        echo "[STATUS] [claude] Enabled backend_metrics and hide_cost in ${cfg_target}."
    fi

    run_py "${settings_path}" "${bin_target}" "${REFRESH}" "${prev_path}" <<'EOF'
import json, os, shlex, sys

settings_path, binary, refresh, previous_path = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
command = shlex.quote(binary)

settings = {}
if os.path.exists(settings_path):
    with open(settings_path, encoding="utf-8") as f:
        settings = json.load(f)

current = settings.get("statusLine")
if current is not None and not (isinstance(current, dict) and current.get("command") == command):
    with open(previous_path, "w", encoding="utf-8") as f:
        json.dump(current, f, indent=2, ensure_ascii=False)

status_line = {"type": "command", "command": command, "padding": 0}
if refresh > 0:
    status_line["refreshInterval"] = refresh
settings["statusLine"] = status_line

tmp = settings_path + ".agent-statusline.tmp"
with open(tmp, "w", encoding="utf-8") as f:
    json.dump(settings, f, indent=2, ensure_ascii=False)
    f.write("\n")
os.replace(tmp, settings_path)
EOF
    echo "[STATUS] [claude] Updated ${settings_path}."
    echo "{}" | "${bin_target}" >/dev/null
    echo "[STATUS] [claude] Smoke test passed."
}

for t in "${TARGETS[@]}"; do
    [ "${t}" = "agy" ] && install_agy
    [ "${t}" = "claude" ] && install_claude
done

echo "[STATUS] Installation complete."
