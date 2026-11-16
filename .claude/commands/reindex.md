---
description: Reindex the Crucible codebase in Qdrant
---
Run this exact command via Bash and report when it finishes:
`docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer`
