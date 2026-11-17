#!/bin/bash
if [ -f /tmp/claude_qdrant_dirty ]; then
  echo "BLOCKED: Files were recently created or modified. Run /reindex (docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer) first, then query mcp__qdrant__qdrant-find instead of reading files directly." >&2
  exit 2
fi

if [ ! -f /tmp/claude_qdrant_checked ]; then
  echo "BLOCKED: You must query mcp__qdrant__qdrant-find first with a targeted query to avoid context bloat. Only use Read, Grep, or Glob if Qdrant returns no results." >&2
  exit 2
fi

rm -f /tmp/claude_qdrant_checked
exit 0
