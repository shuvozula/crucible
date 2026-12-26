#!/bin/bash

# Teardown script for Crucible deployment
# This script tears down the k3d cluster first, then deletes the Kubernetes resources

set -e

echo "🧹 Teardown starting..."

# Delete the k3d cluster
echo "🗑️  Deleting k3d cluster: crucible-k8s"
docker exec crucible-dev-container sh -c "k3d cluster delete crucible-k8s"

# Delete the Kubernetes resources
echo "📦 Deleting Kubernetes resources..."
docker exec crucible-dev-container sh -c "cd /workspace && kustomize build deployment/overlays/dev | kubectl delete -f -"

echo "✅ Teardown complete!"