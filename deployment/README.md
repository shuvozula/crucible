# Crucible Kubernetes Deployment

Kubernetes deployment configuration for Crucible Manufacturing Execution System using Kustomize.

## Directory Structure

```
deployment/
├── base/
│   ├── backend-deployment.yaml
│   ├── frontend-deployment.yaml
│   └── kustomization.yaml
└── overlays/
    └── dev/
        ├── kustomization.yaml
        ├── backend-dev-patch.yaml
        ├── frontend-dev-patch.yaml
        └── ingress.yaml
```

## Base Manifests

The base directory contains the core Kubernetes manifests:

- **backend-deployment.yaml**: Deployment and Service for the Rust backend
- **frontend-deployment.yaml**: Deployment and Service for the React frontend
- **kustomization.yaml**: Kustomize configuration for base resources

## Dev Overlay

The dev overlay provides development-specific configurations:

- **backend-dev-patch.yaml**: Development-specific backend settings (higher resource limits, debug logging)
- **frontend-dev-patch.yaml**: Development-specific frontend settings
- **ingress.yaml**: Ingress configuration for local development access

## Usage

### Deploy to Kubernetes

To deploy using the dev overlay:
```bash
kubectl apply -k deployment/overlays/dev
```

### Generate Manifests Without Applying

To generate manifests without applying them:
```bash
kubectl kustomize deployment/overlays/dev > generated-manifests.yaml
```

## Configuration

### Environment Variables

The manifests include default environment variables:
- Backend: PORT=8080, RUST_LOG=info
- Frontend: Standard React environment variables

### Resource Limits

- **Backend**: 
  - Requests: 128Mi memory, 100m CPU
  - Limits: 256Mi memory, 200m CPU
- **Frontend**:
  - Requests: 64Mi memory, 50m CPU
  - Limits: 128Mi memory, 100m CPU

## Customization

To create additional overlays (e.g., for staging or production), create new directories under `overlays/` with their own kustomization.yaml files that reference the base and add appropriate patches.