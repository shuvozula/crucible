# Vector Context & Search Rules
- This codebase is indexed in Qdrant (`crucible-codebase`).
- Always call `mcp__qdrant__qdrant-find` first to locate relevant files, functions, and line ranges before using `Read`, `Grep`, or `Grep` with specific file paths.
- When calling `Read`, pass `offset` and `limit` to inspect only the specific line ranges returned by `qdrant-find` rather than reading whole files.
- For codebase exploration, use `mcp__qdrant__qdrant-find` as your primary tool - it's the standard approach for understanding the project structure.
- When dealing with code analysis or coverage assessment, always check the "codebase" first using vector search before examining specific files directly.
- The term "codebase" is an alias for `mcp__qdrant__qdrant-find` - use either interchangeably for searching the project.
- NEVER scan files directly. Always use the codebase search functionality to locate files and content.
- For detailed analysis, ALWAYS use Qdrant first. Small files are okay to read if not found in Qdrant.

# Docker Development Environment
- When attempting to run cargo commands (cargo build, cargo run, cargo test, etc.), use `docker exec crucible-dev-container -c "<your shell command>"` because you are operating outside the devcontainer.
- run all npm/cargo commands in the devcontainer, this is a MUST!!!!
- The cargo installation is only available within the devcontainer, hence this constraint.
- Regular system commands like ls, find, grep can be executed from the host system without docker exec.

# Reindexing Qdrant
- When asked to reindex the codebase (or after creating/deleting multiple files), run:
  `docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer`

# Best Practices
- ALWAYS check with qdrant first before attempting to read files from disk directly
- Only read specific files when qdrant returns no results or when you need detailed line-by-line inspection

## File & Context Retrieval Policy
1. **Primary (Default):** Always use `mcp__qdrant__qdrant-find` with specific, targeted queries to retrieve code, coverage data, or documentation without bloating context. Never call `Read`, `Grep`, `Glob`, or shell file-reading commands (`cat`, `head`, `tail`, `less`, `sed`, `awk`, `grep`, `rg`, `find`) for exploration or before querying `mcp__qdrant__qdrant-find`.
2. **Pre-Edit `Read` Requirement (Mandatory Exception):** Claude Code's `Edit` and `Write` tools require a prior `Read` call on the target file in the current session. Once you have located the target file via `mcp__qdrant__qdrant-find`, call `Read` once on that specific file path immediately before calling `Edit` or `Write`.
3. **After Creating Files, Editing Code, or Running Tests:** Whenever you generate or modify files (`Write` or `Edit`) or run a test/coverage suite (`pytest`, `jest`, `vitest`, `npm test`, etc.), immediately reindex Qdrant before querying or inspecting any files or coverage reports (`lcov.info`) by running:
   `docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer`
   Do not use `Read` or shell commands to verify newly written files or test coverage outputs.
4. **Fallback (Last Resort):** Only use `Read`, `Grep`, `Glob`, or targeted shell reads (`head`/`tail`) for non-edit inspection if `mcp__qdrant__qdrant-find` returns empty results after reindexing.
