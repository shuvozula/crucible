#!/bin/bash

# Generate Kubernetes manifests for Crucible deployment

echo "Generating Kubernetes manifests for Crucible..."

# Generate base manifests
echo "Generating base manifests..."
kubectl kustomize base > base-manifests.yaml

# Generate dev manifests
echo "Generating dev manifests..."
kubectl kustomize overlays/dev > dev-manifests.yaml

echo "Manifests generated successfully!"
echo "Base manifests: base-manifests.yaml"
echo "Dev manifests: dev-manifests.yaml"