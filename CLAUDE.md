# Vector Context & Search Rules
- This codebase is indexed in Qdrant (`crucible-codebase`).
- Always call `mcp__qdrant__qdrant-find` first to locate relevant files, functions, and line ranges before using `Read`, `Grep`, or `Glob`.
- When calling `Read`, pass `offset` and `limit` to inspect only the specific line ranges returned by `qdrant-find` rather than reading whole files.
- For codebase exploration, use `mcp__qdrant__qdrant-find` as your primary tool - it's the standard approach for understanding the project structure.
- When dealing with code analysis or coverage assessment, always check the "codebase" first using vector search before examining specific files directly.
- The term "codebase" is an alias for `mcp__qdrant__qdrant-find` - use either interchangeably for searching the project.
- NEVER scan files directly. Always use the codebase search functionality to locate files and content.

# Docker Development Environment
- When attempting to run cargo commands (cargo build, cargo run, cargo test, etc.), use `docker exec crucible-dev-container -c "<your shell command>"` because you are operating outside the devcontainer.
- The cargo installation is only available within the devcontainer, hence this constraint.
- Regular system commands like ls, find, grep can be executed from the host system without docker exec.

# Reindexing Qdrant
- When asked to reindex the codebase (or after creating/deleting multiple files), run:
  `docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer`
