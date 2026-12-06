# Crucible Deployment

This directory contains deployment scripts and configurations for deploying Crucible to a Kubernetes cluster.

## Deployment Script

The `deploy.sh` script handles the complete deployment process:
1. Creates a k3d cluster if it doesn't exist
2. Builds all required Docker images (backend, frontend, database migration)
3. Pushes images to the local registry
4. Deploys all components to Kubernetes using kustomize

## Directory Structure

```
deployment/
├── deploy.sh                 # Main deployment script
├── Dockerfile.db.migration   # Dockerfile for database migration job
├── k3d-config.yaml           # k3d cluster configuration
└── base/                     # Base Kubernetes manifests
│   ├── backend-deployment.yaml
│   ├── frontend-deployment.yaml
│   ├── postgresql-deployment.yaml
│   └── postgres-migration-job.yaml
└── overlays/                 # Environment-specific configurations
    └── dev/
        ├── kustomization.yaml
        ├── backend-dev-patch.yaml
        ├── frontend-dev-patch.yaml
        └── ingress.yaml
```

## Usage

### Deploy to Local Kubernetes Cluster

```bash
./deploy.sh
```

This will:
- Create a k3d cluster named `crucible-k8s` if it doesn't exist
- Build and push all Docker images to the local registry
- Deploy all components using the dev overlay

### Generate Manifests Without Applying

To generate Kubernetes manifests without applying them:

```bash
kubectl kustomize deployment/overlays/dev > generated-manifests.yaml
```

## Components

### Backend Service
- Runs the Rust web service using Actix-web
- Exposes port 8080

### Frontend Service  
- Runs the React application
- Exposes port 3000

### Database Migration Job
- Runs database migrations using a dedicated job
- Waits for PostgreSQL to be ready before running migrations
- Uses the `crucible-db-migration` image built from `Dockerfile.db.migration`

### McMaster-Carr API Credentials (optional)

The backend's Add-Asset wizard can fetch real product details from the official
[McMaster-Carr Product Information API](https://www.mcmaster.com/help/api/), which is
gated by an mTLS client certificate plus username/password issued to approved
customers. Until credentials exist, the feature stays disabled (backend answers 503,
wizard falls back to manual entry).

To enable it, create the secret out-of-band — never commit credential material:

```bash
kubectl -n <namespace> create secret generic mcmaster-api \
  --from-literal=username='<issued username>' \
  --from-literal=password='<issued password>' \
  --from-file=client-cert=<path to client cert PEM, or a cert+key bundle> \
  --from-file=client-key=<path to private key PEM>
```

`backend-deployment.yaml` references it with `optional: true`, so rollouts succeed
without the secret. After creating or updating it, restart the backend
(`kubectl rollout restart deployment crucible-backend`) — env is read once at startup.
See `docs/mcmaster-api-research-brief.md` for the API write-up and the subscription
policy (subscriptions are deleted after each fetch by default).

## Development Environment

The dev overlay includes:
- Higher resource limits for development
- Debug logging enabled
- Ingress configuration for local access
- Database migration job integration