#!/bin/bash
INPUT=$(cat)

# Extract the command value from the JSON payload
CMD=$(echo "$INPUT" | python3 -c "import sys, json; print(json.load(sys.stdin).get('tool_input', {}).get('command', ''))" 2>/dev/null)

# Always allow the Qdrant reindex command immediately
if echo "$CMD" | grep -q "qdrant-indexer"; then
  exit 0
fi

# Check if the shell command attempts to read or search files directly
if echo "$CMD" | grep -Eq '(^|[;&|[:space:]])(cat|head|tail|less|more|sed|awk|grep|rg|ag|ack|find|bat|nl|strings|xxd|hexdump)([[:space:]]|$)'; then
  if [ -f /tmp/claude_qdrant_dirty ]; then
    echo "BLOCKED: Do not use shell commands (head/cat/grep/etc.) to bypass Read while the Qdrant index is dirty. Run the qdrant-indexer command first, then query mcp__qdrant__qdrant-find." >&2
    exit 2
  fi

  if [ ! -f /tmp/claude_qdrant_checked ]; then
    echo "BLOCKED: Do not use shell commands (head/cat/grep/etc.) to read files before querying mcp__qdrant__qdrant-find. Query Qdrant first; only fall back to file reads if Qdrant lacks the file (e.g., gitignored build artifacts like lcov.info)." >&2
    exit 2
  fi

  # Consume the one-time fallback pass
  rm -f /tmp/claude_qdrant_checked
fi

exit 0
