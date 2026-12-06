#!/usr/bin/env bash
# Local Qwen4-35B-A3B TUI launcher; does not change normal CodeTether defaults.
set -euo pipefail

URL="${QWEN4_URL:-http://127.0.0.1:58090}"
URL="${URL%/}"
URL="${URL%/v1}"
MODEL="${QWEN4_MODEL:-qwen4-35b}"
ASK_SCRIPT="${QWEN4_ASK_SCRIPT:-$HOME/qwen4/ask-qwen4.sh}"

healthy() {
  curl -fsS --max-time 3 "$URL/health" 2>/dev/null | jq -e '.status == "ok"' >/dev/null 2>&1
}

if ! healthy; then
  if [[ -x "$ASK_SCRIPT" ]]; then
    "$ASK_SCRIPT" --start
  else
    echo "Local Qwen4 server is not healthy at $URL/health." >&2
    exit 1
  fi
fi

export QWEN4_URL="$URL"
export QWEN4_MODEL="$MODEL"
export CODETETHER_DEFAULT_PROVIDER=qwen4
export CODETETHER_DEFAULT_MODEL="qwen4/$MODEL"
export CODETETHER_SESSION_MAX_TOKENS="${CODETETHER_QWEN4_MAX_OUTPUT_TOKENS:-8192}"
export CODETETHER_TOOL_PROFILE="${CODETETHER_TOOL_PROFILE:-}"
exec codetether tui "$@"
