# Local Testing Setup Plan for Crucible

## Project Overview

This project is a full-stack application consisting of:
- Frontend: React application
- Backend: Rust web service using Actix-web
- Deployment: Kubernetes manifests for orchestration

## Current Structure

### Deployment Directory (`./crucible/deployment/`)
- `Dockerfile`: Multi-stage build for both frontend and backend
- `base/` directory with core deployment configurations:
  - `frontend-deployment.yaml`
  - `backend-deployment.yaml`
- `overlays/dev/` directory with development-specific patches:
  - `backend-dev-patch.yaml`
  - `frontend-dev-patch.yaml`
  - `ingress.yaml`

## Local Testing Approach

### Step 1: Build Docker Images
Use the existing multi-stage Dockerfile to build images locally.

### Step 2: Deploy to Local Kubernetes Cluster
- Use minikube or kind for local Kubernetes testing
- Apply the dev overlay manifests

### Step 3: Configure Local Access
- Set up ingress for accessing frontend/backend services locally

## Implementation Steps

1. **Ensure prerequisites** (Docker, kubectl, minikube/kind)
2. **Build Docker images**
3. **Start local Kubernetes cluster**
4. **Deploy manifests using kustomize**
5. **Verify deployment and access**

## Prerequisites Check
- Docker installed and running
- kubectl installed
- minikube or kind installed for local cluster

## Build Commands
```bash
# Build the images
docker build -t crucible-frontend:latest -f ./crucible/deployment/Dockerfile .
```

## Deployment Commands
```bash
# Start minikube (if using minikube)
minikube start

# Apply dev manifests
kubectl apply -k ./crucible/deployment/overlays/dev

# Check deployment status
kubectl get pods
kubectl get services
```