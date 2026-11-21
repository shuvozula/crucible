#!/bin/bash
INPUT=$(cat)
TOOL_NAME=$(echo "$INPUT" | python3 -c "import sys, json; print(json.load(sys.stdin).get('tool_name', ''))" 2>/dev/null)

if [ -f /tmp/claude_qdrant_dirty ]; then
  echo "BLOCKED: Files were recently created or modified. Run /reindex (docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer) first, then query mcp__qdrant__qdrant-find." >&2
  exit 2
fi

if [ ! -f /tmp/claude_qdrant_checked ]; then
  echo "BLOCKED: Query mcp__qdrant__qdrant-find first to avoid context bloat. Only after querying Qdrant may you call Read once on the target file (before Edit/Write) or fall back if Qdrant returned no results." >&2
  exit 2
fi

# Consume the one-time pass
rm -f /tmp/claude_qdrant_checked
exit 0
