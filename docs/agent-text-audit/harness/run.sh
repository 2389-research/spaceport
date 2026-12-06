#!/usr/bin/env bash
# ABOUTME: Runs one isolated headless agent on a prepared eval repository and
# ABOUTME: records its stream-JSON transcript beside the repository.
#
# Usage: run.sh RUN_ID
# The agent gets a cleared environment and a private HOME under $EV, and its
# repository lives outside the owner's home, so no user CLAUDE.md, skill,
# plugin, hook or MCP server reaches it. It signs in with the long-lived token
# in ~/.config/spaceport-ablation/oauth-token (mode 600, never printed).
set -uo pipefail

ID=$1
EV=${EV:-/Users/Shared/spaceport-ablation}
SRC=${SRC:-$HOME/.cache/spaceport-ablation}
HARNESS=$(cd "$(dirname "$0")" && pwd)
RUN=$EV/runs/$ID
TASK=$(awk -F'\t' -v id="$ID" '$1 == id { print $2 }' "$EV/key.tsv")
[ -n "$TASK" ] || { echo "error: $ID is not in $EV/key.tsv" >&2; exit 2; }
OUT=$EV/transcripts/$ID.jsonl
mkdir -p "$EV/transcripts"

ALLOWED=(Read Edit Write Glob Grep TodoWrite)
for command in cargo git just ls rg grep find cat head tail wc sed awk sort diff "python3 scripts"; do
  ALLOWED+=("Bash($command:*)")
done

cd "$RUN" || exit 2
started=$(date +%s)
mkdir -p "$EV/home"
env -i TERM=dumb HOME="$EV/home" \
  PATH="$HOME/.cargo/bin:/usr/bin:/bin:/opt/homebrew/bin" \
  CARGO_HOME="$HOME/.cargo" RUSTUP_HOME="$HOME/.rustup" \
  CLAUDE_CODE_OAUTH_TOKEN="$(tr -d '[:space:]' < "$HOME/.config/spaceport-ablation/oauth-token")" \
  "$HOME/.local/bin/claude" -p "$(cat "$HARNESS/tasks/$TASK.md")" \
  --model claude-opus-5-5 \
  --setting-sources project \
  --strict-mcp-config \
  --permission-mode acceptEdits \
  --allowedTools "${ALLOWED[@]}" \
  --output-format stream-json --verbose \
  </dev/null >"$OUT" 2>"$EV/transcripts/$ID.stderr"
status=$?
printf '%s\t%s\t%s\n' "$ID" "$status" "$(( $(date +%s) - started ))" >> "$EV/runs.tsv"
exit $status
