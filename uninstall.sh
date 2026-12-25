#!/usr/bin/env bash
# Uninstall agy-statusline and/or cc-statusline on Linux/macOS and restore prior statusLine settings.
#
# usage: ./uninstall.sh [OPTIONS]
#   --agent auto|agy|claude|all   Target coding agent (default: auto)
#   --purge                       Also remove config files
#   --unattended, -y              Do not prompt for confirmation
#   --dry-run                     Show actions without modifying files
#   -h, --help                    Show this help
set -euo pipefail

AGENT="auto"
PURGE=0
UNATTENDED=0
DRY_RUN=0

while [ $# -gt 0 ]; do
    case "$1" in
        --agent) AGENT="${2:?--agent needs a value}"; shift 2 ;;
        --agent=*) AGENT="${1#*=}"; shift ;;
        --purge) PURGE=1; shift ;;
        --unattended|-y) UNATTENDED=1; shift ;;
        --dry-run) DRY_RUN=1; shift ;;
        -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
        *) echo "Unknown option: $1" >&2; exit 2 ;;
    esac
done

case "${AGENT}" in
    auto|agy|claude|all) ;;
    *) echo "--agent must be auto, agy, claude, or all" >&2; exit 2 ;;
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
        [ -f "${AGY_DIR}/agy-statusline" ] && TARGETS+=("agy")
        [ -f "${CLAUDE_DIR}/cc-statusline/cc-statusline" ] && TARGETS+=("claude")
        if [ ${#TARGETS[@]} -eq 0 ]; then
            echo "[STATUS] No installed agent-statusline binaries found."
            exit 0
        fi
        ;;
esac

if [ "${DRY_RUN}" = 0 ] && [ "${UNATTENDED}" = 0 ] && [ -t 0 ]; then
    read -r -p "Uninstall status line for [${TARGETS[*]}]? [y/N] " reply
    case "${reply}" in
        y|Y) ;;
        *) echo "[STATUS] Operation stopped by user."; exit 0 ;;
    esac
fi

uninstall_agy() {
    local bin_target="${AGY_DIR}/agy-statusline"
    local cfg_target="${AGY_DIR}/statusline_config.json"
    local prev_path="${AGY_DIR}/previous_statusline.json"
    local settings_path="${AGY_DIR}/settings.json"

    if [ "${DRY_RUN}" = 1 ]; then
        echo "[STATUS] [agy] DRY RUN: restore/disable statusLine in ${settings_path}; remove ${bin_target}"
        return
    fi

    if [ -f "${settings_path}" ]; then
        run_py "${settings_path}" "${bin_target}" "${prev_path}" <<'EOF'
import json, os, sys
settings_path, binary, prev_path = sys.argv[1], sys.argv[2], sys.argv[3]
with open(settings_path, encoding="utf-8") as f:
    settings = json.load(f)
current = settings.get("statusLine")
if isinstance(current, dict) and current.get("command") == binary:
    if os.path.exists(prev_path):
        with open(prev_path, encoding="utf-8") as f:
            settings["statusLine"] = json.load(f)
    else:
        settings["statusLine"]["enabled"] = False
    tmp = settings_path + ".agent-statusline.tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(settings, f, indent=2, ensure_ascii=False)
        f.write("\n")
    os.replace(tmp, settings_path)
EOF
    fi
    rm -f "${bin_target}" "${prev_path}"
    [ "${PURGE}" = 1 ] && rm -f "${cfg_target}"
    echo "[STATUS] [agy] Uninstalled."
}

uninstall_claude() {
    local target_dir="${CLAUDE_DIR}/cc-statusline"
    local bin_target="${target_dir}/cc-statusline"
    local cfg_target="${target_dir}/statusline_config.json"
    local prev_path="${target_dir}/previous_statusline.json"
    local settings_path="${CLAUDE_DIR}/settings.json"

    if [ "${DRY_RUN}" = 1 ]; then
        echo "[STATUS] [claude] DRY RUN: restore/remove statusLine in ${settings_path}; remove ${bin_target}"
        return
    fi

    if [ -f "${settings_path}" ]; then
        run_py "${settings_path}" "${bin_target}" "${prev_path}" <<'EOF'
import json, os, shlex, sys
settings_path, binary, prev_path = sys.argv[1], sys.argv[2], sys.argv[3]
command = shlex.quote(binary)
with open(settings_path, encoding="utf-8") as f:
    settings = json.load(f)
current = settings.get("statusLine")
if isinstance(current, dict) and current.get("command") == command:
    if os.path.exists(prev_path):
        with open(prev_path, encoding="utf-8") as f:
            settings["statusLine"] = json.load(f)
    else:
        del settings["statusLine"]
    tmp = settings_path + ".agent-statusline.tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(settings, f, indent=2, ensure_ascii=False)
        f.write("\n")
    os.replace(tmp, settings_path)
EOF
    fi
    rm -f "${bin_target}" "${prev_path}"
    if [ "${PURGE}" = 1 ]; then
        rm -f "${cfg_target}"
        rmdir "${target_dir}" 2>/dev/null || true
    fi
    echo "[STATUS] [claude] Uninstalled."
}

for t in "${TARGETS[@]}"; do
    [ "${t}" = "agy" ] && uninstall_agy
    [ "${t}" = "claude" ] && uninstall_claude
done

echo "[STATUS] Uninstallation complete."
