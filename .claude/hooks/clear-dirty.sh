#!/bin/bash
INPUT=$(cat)

# Extract the command value from the JSON payload
CMD=$(echo "$INPUT" | python3 -c "import sys, json; print(json.load(sys.stdin).get('tool_input', {}).get('command', ''))" 2>/dev/null)

# 1. If the Qdrant indexer just ran, mark the index clean
if echo "$CMD" | grep -q "qdrant-indexer"; then
  rm -f /tmp/claude_qdrant_dirty
  rm -f /tmp/claude_qdrant_checked
  exit 0
fi

# 2. If a test runner or coverage generator ran, mark the index dirty so new lcov.info/coverage artifacts get indexed
if echo "$CMD" | grep -Eq '(^|[;&|[:space:]])(pytest|jest|vitest|mocha|coverage|nyc|c8|go[[:space:]]+test|cargo[[:space:]]+test|npm[[:space:]]+(run[[:space:]]+)?test|yarn[[:space:]]+test|pnpm[[:space:]]+test)([[:space:]]|$)'; then
  touch /tmp/claude_qdrant_dirty
fi

# Always reset the per-step Qdrant check pass after any Bash call
rm -f /tmp/claude_qdrant_checked
exit 0
