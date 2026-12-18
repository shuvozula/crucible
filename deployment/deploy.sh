#!/bin/bash

# Deployment Script for Crucible
# Builds images and deploys to k3d cluster

set -e  # Exit on any error

echo "=== Crucible Deployment Script ==="

# Check if cluster is available
echo ""
echo "Checking cluster availability..."
if ! k3d cluster list crucible-k8s >/dev/null 2>&1; then
    echo "❌ Kubernetes cluster not available"
    echo "Creating k3d cluster with configuration..."

    # Create cluster using config file
    k3d cluster create crucible-k8s --config deployment/k3d-config.yaml || {
        echo "❌ Failed to create k3d cluster"
        exit 1
    }

    echo "✅ Cluster created successfully"
else
    echo "✅ Cluster already exists"
fi
echo "✅ Cluster is available"

# Get the registry address - use the port mapping directly
REGISTRY="localhost:5001"

# Build backend image
echo ""
echo "Building backend image..."
cd /Users/shuvo/projects/crucible

# Check if backend binary exists
if [ ! -f "./backend/target/release/crucible-backend" ]; then
    echo "⚠️ Backend binary not found, building now..."
    cd ./backend
    cargo clean && cargo build --release
    cd ..
fi

echo "Building backend Docker image..."
docker build -t crucible-backend:latest -f deployment/Dockerfile.backend .

# Tag and push backend image to k3d registry
echo ""
echo "Tagging and pushing backend image to registry..."
docker tag crucible-backend:latest ${REGISTRY}/crucible-backend:latest
docker push ${REGISTRY}/crucible-backend:latest

# Build database migration image
echo ""
echo "Building database migration image..."
docker build -t crucible-db-migration:latest -f deployment/Dockerfile.db.migration .

# Tag and push database migration image to k3d registry
echo ""
echo "Tagging and pushing database migration image to registry..."
docker tag crucible-db-migration:latest ${REGISTRY}/crucible-db-migration:latest
docker push ${REGISTRY}/crucible-db-migration:latest

# Build frontend image (we'll use the existing build from devcontainer)
echo ""
echo "Building frontend image..."
docker build -t crucible-frontend:latest -f deployment/Dockerfile.frontend .

# Tag and push frontend image to k3d registry
echo ""
echo "Tagging and pushing frontend image to registry..."
docker tag crucible-frontend:latest ${REGISTRY}/crucible-frontend:latest
docker push ${REGISTRY}/crucible-frontend:latest

# Build PostGIS image (postgis/postgis is amd64-only upstream; this is the
# native arm64 build for Apple Silicon k3d nodes — see Dockerfile.postgis)
echo ""
echo "Building PostGIS image..."
docker build -t postgis/postgis:15-3.5 -f deployment/Dockerfile.postgis deployment/

echo ""
echo "Tagging and pushing PostGIS image to registry..."
docker tag postgis/postgis:15-3.5 ${REGISTRY}/postgis/postgis:15-3.5
docker push ${REGISTRY}/postgis/postgis:15-3.5

echo ""
echo "Images built and pushed successfully!"
echo "  - crucible-backend:latest"
echo "  - crucible-db-migration:latest"
echo "  - crucible-frontend:latest"
echo "  - postgis/postgis:15-3.5"

# Deploy to kubernetes
echo ""
echo "Deploying to kubernetes cluster..."
kubectl apply -k deployment/overlays/dev

if [ $? -ne 0 ]; then
    echo "❌ Deployment failed"
    exit 1
fi

echo ""
echo "✅ Deployment completed successfully!"

# Show deployment status
echo ""
echo "Checking deployment status..."
kubectl get pods

# Wait for database migration job to complete (if it exists)
echo ""
echo "Waiting for database migration job to complete..."
kubectl wait --for=condition=complete job/crucible-db-migration --timeout=300s || {
    echo "⚠️ Database migration job may not have completed successfully"
}

echo ""
echo "=== Deployment Summary ==="
echo "Backend service: crucible-backend-svc (port 8080)"
echo "Frontend service: crucible-frontend-svc (port 3000)"
echo "Ingress configured for crucible.local"

echo ""
echo "To test locally:"
echo "- Port forward backend: kubectl port-forward svc/crucible-backend-svc 8080:8080"
echo "- Port forward frontend: kubectl port-forward svc/crucible-frontend-svc 3000:3000"