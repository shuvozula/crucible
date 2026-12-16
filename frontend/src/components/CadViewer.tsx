import { useEffect, useRef, useState } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls';
import { LineSegments2 } from 'three/examples/jsm/lines/LineSegments2';
import { LineSegmentsGeometry } from 'three/examples/jsm/lines/LineSegmentsGeometry';
import { LineMaterial } from 'three/examples/jsm/lines/LineMaterial';
import occtimportjs from 'occt-import-js';
// The emscripten loader resolves the wasm relative to the (Vite-optimized) module
// URL, which 404s to an HTML page in dev; ?url gives the real asset URL instead.
import wasmUrl from 'occt-import-js/dist/occt-import-js.wasm?url';

interface CadViewerProps {
  assetId: number;
  assetCode: string;
  assetName: string;
  assetDescription?: string;
  assetCategory?: string;
  onClose: () => void;
}

export default function CadViewer({
  assetId,
  assetCode,
  assetName,
  assetDescription,
  assetCategory,
  onClose,
}: CadViewerProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!containerRef.current) return;

    const container = containerRef.current;
    let scene: THREE.Scene | null = null;
    let camera: THREE.PerspectiveCamera | null = null;
    let renderer: THREE.WebGLRenderer | null = null;
    let controls: OrbitControls | null = null;
    let rafId = 0;
    let handleResize: (() => void) | null = null;
    // Cleanup can run while loadAndRender's awaits are pending — then it misses a renderer not built yet.
    let disposed = false;

    async function loadAndRender() {
      try {
        // Fetch STEP blob
        const response = await fetch(`/api/assets/${assetId}/drawing`);
        if (!response.ok) {
          throw new Error(`Failed to fetch drawing: ${response.status}`);
        }
        const buffer = await response.arrayBuffer();

        // Initialize occt-import-js
        const occt = await occtimportjs({ locateFile: () => wasmUrl });
        if (disposed) return; // modal closed mid-load: building now would leak past the already-run cleanup
        const result = occt.ReadStepFile(new Uint8Array(buffer), null);

        if (!result.success || !result.meshes || result.meshes.length === 0) {
          throw new Error('STEP file parsing failed or contains no meshes');
        }

        // Setup three.js scene
        scene = new THREE.Scene();
        scene.background = new THREE.Color(0x1a1a1a);

        camera = new THREE.PerspectiveCamera(
          50,
          container.clientWidth / container.clientHeight,
          0.1,
          10000
        );

        renderer = new THREE.WebGLRenderer({ antialias: true });
        renderer.setSize(container.clientWidth, container.clientHeight);
        renderer.setPixelRatio(window.devicePixelRatio);
        container.appendChild(renderer.domElement);

        // Add lights
        const ambientLight = new THREE.AmbientLight(0xffffff, 0.6);
        scene.add(ambientLight);
        const directionalLight = new THREE.DirectionalLight(0xffffff, 0.8);
        directionalLight.position.set(5, 10, 5);
        scene.add(directionalLight);

        // Add meshes from STEP file
        const material = new THREE.MeshStandardMaterial({
          color: 0xc4b5fd,
          metalness: 0.3,
          roughness: 0.4,
        });
        // LineBasicMaterial.linewidth is clamped to 1px by WebGL; LineMaterial gives real pixels
        const edgeMaterial = new LineMaterial({ color: 0x101024, linewidth: 2 });
        edgeMaterial.resolution.set(container.clientWidth, container.clientHeight);

        result.meshes.forEach((meshData: any) => {
          const geometry = new THREE.BufferGeometry();
          geometry.setAttribute(
            'position',
            new THREE.Float32BufferAttribute(meshData.attributes.position.array, 3)
          );
          if (meshData.attributes.normal) {
            geometry.setAttribute(
              'normal',
              new THREE.Float32BufferAttribute(meshData.attributes.normal.array, 3)
            );
          }
          if (meshData.index) {
            // occt-import-js returns indexed geometry; without this the mesh renders as garbage triangles
            geometry.setIndex(new THREE.Uint32BufferAttribute(meshData.index.array, 1));
          }
          const mesh = new THREE.Mesh(geometry, material);
          // Hard feature edges only (20° dihedral threshold) so tessellation facets on curves stay hidden
          mesh.add(
            new LineSegments2(
              new LineSegmentsGeometry().fromEdgesGeometry(new THREE.EdgesGeometry(geometry, 20)),
              edgeMaterial
            )
          );
          scene!.add(mesh);
        });

        // Auto-frame camera
        const box = new THREE.Box3();
        scene.traverse((obj) => {
          if (obj instanceof THREE.Mesh) {
            box.expandByObject(obj);
          }
        });
        const center = box.getCenter(new THREE.Vector3());
        const size = box.getSize(new THREE.Vector3());
        const maxDim = Math.max(size.x, size.y, size.z);
        const fov = (camera.fov * Math.PI) / 180;
        let cameraZ = Math.abs(maxDim / 2 / Math.tan(fov / 2));
        cameraZ *= 1.5; // Add some margin

        // 3/4 CAD view: Z-up object seen from above and to the side (45 deg azimuth,
        // 45 deg elevation); camera.up = Z makes orbiting a turntable around the part axis
        camera.up.set(0, 0, 1);
        camera.position
          .copy(center)
          .addScaledVector(new THREE.Vector3(0.5, 0.5, Math.SQRT1_2), cameraZ);
        camera.lookAt(center);

        // Fixed near/far (0.1/10000) put tall parts entirely past the far plane at the
        // framed distance (13 m fairing frames ~21 m back): scale depth range to model.
        camera.near = Math.max(0.1, maxDim / 1000);
        camera.far = cameraZ + maxDim * 2;
        camera.updateProjectionMatrix();

        // Add orbit controls
        controls = new OrbitControls(camera, renderer.domElement);
        controls.target.copy(center);
        controls.update();

        setLoading(false);

        // Animation loop
        function animate() {
          rafId = requestAnimationFrame(animate);
          controls!.update();
          renderer!.render(scene!, camera!);
        }
        animate();

        // Handle resize
        handleResize = () => {
          if (!camera || !renderer) return;
          camera.aspect = container.clientWidth / container.clientHeight;
          camera.updateProjectionMatrix();
          renderer.setSize(container.clientWidth, container.clientHeight);
          edgeMaterial.resolution.set(container.clientWidth, container.clientHeight);
        };
        window.addEventListener('resize', handleResize);
      } catch (err) {
        setError(err instanceof Error ? err.message : 'Failed to load CAD model');
        setLoading(false);
      }
    }

    loadAndRender();

    return () => {
      disposed = true;
      cancelAnimationFrame(rafId);
      if (handleResize) window.removeEventListener('resize', handleResize);
      if (renderer && container.contains(renderer.domElement)) {
        container.removeChild(renderer.domElement);
        renderer.dispose();
        // dispose() frees GPU memory but keeps the context alive; without forceContextLoss each
        // open leaks one of the browser's ~16 WebGL contexts until "Error creating WebGL context".
        renderer.forceContextLoss();
      }
      if (controls) controls.dispose();
    };
  }, [assetId]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black bg-opacity-75"
      onClick={onClose}
    >
      <div
        className="relative w-full h-full max-w-6xl max-h-[90vh] m-4 bg-gray-900 rounded-lg shadow-xl overflow-hidden flex"
        onClick={(e) => e.stopPropagation()}
      >
        {/* 3D Viewport */}
        <div className="flex-1 relative">
          {loading && (
            <div className="absolute inset-0 flex items-center justify-center">
              <div className="text-white">Loading CAD model...</div>
            </div>
          )}
          {error && (
            <div className="absolute inset-0 flex items-center justify-center">
              <div className="text-red-400">{error}</div>
            </div>
          )}
          <div ref={containerRef} className="w-full h-full" />
        </div>

        {/* Metadata Panel */}
        <div className="w-80 p-6 bg-gray-800 border-l border-gray-700 overflow-y-auto">
          <div className="flex justify-between items-start mb-4">
            <h2 className="text-xl font-bold text-white">{assetName}</h2>
            <button
              onClick={onClose}
              className="text-gray-400 hover:text-white"
              aria-label="Close"
            >
              ✕
            </button>
          </div>

          <div className="space-y-4">
            <div>
              <h3 className="text-sm font-semibold text-gray-400 uppercase">Asset Code</h3>
              <p className="text-white">{assetCode}</p>
            </div>

            {assetCategory && (
              <div>
                <h3 className="text-sm font-semibold text-gray-400 uppercase">Category</h3>
                <p className="text-white">{assetCategory}</p>
              </div>
            )}

            {assetDescription && (
              <div>
                <h3 className="text-sm font-semibold text-gray-400 uppercase">Description</h3>
                <p className="text-gray-300 whitespace-pre-wrap">{assetDescription}</p>
              </div>
            )}

            <div className="pt-4 border-t border-gray-700">
              <p className="text-xs text-gray-500">
                Read-only viewer. Use mouse to orbit, pan, and zoom.
              </p>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}