# Vector Context & Search Rules
- This codebase is indexed in Qdrant (`crucible-codebase`).
- Always call `mcp__qdrant__qdrant-find` first to locate relevant files, functions, and line ranges before using `Read`, `Grep`, or `Glob`.
- When calling `Read`, pass `offset` and `limit` to inspect only the specific line ranges returned by `qdrant-find` rather than reading whole files.

# Reindexing Qdrant
- When asked to reindex the codebase (or after creating/deleting multiple files), run:
  `docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer`
