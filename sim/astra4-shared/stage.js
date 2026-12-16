// The studio: pale backdrop, one warm sun, soft shadows, GTAO. frame(state, cam) draws exactly one frame from the
// rocket's own state, so the film, the live page and the score can never disagree with the geometry. Altitude is
// mapped into the scene by ALT_K so the vehicle climbs while the camera follows it.
import * as THREE from 'three';
import {EffectComposer} from 'three/addons/postprocessing/EffectComposer.js';
import {RenderPass} from 'three/addons/postprocessing/RenderPass.js';
import {GTAOPass} from 'three/addons/postprocessing/GTAOPass.js';
import {OutputPass} from 'three/addons/postprocessing/OutputPass.js';
import {buildRocket} from './rocket.js';

export const COL = {bg: '#ece7dd', ground: '#ddd5c4', mark: '#c9bda6', shadow: '#6b5c45'};
const BASE_Y = 1.75; // nozzle tip sits at -1.68; clear the pad
const ALT_K = 0.015; // scene units per metre of altitude

export function createStage({canvas}) {
  const renderer = new THREE.WebGLRenderer({canvas, antialias: false, preserveDrawingBuffer: true, powerPreference: 'high-performance'});
  renderer.toneMapping = THREE.NeutralToneMapping;
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFSoftShadowMap;
  renderer.localClippingEnabled = true;

  const scene = new THREE.Scene();
  scene.background = new THREE.Color(COL.bg);
  const size = {w: 1600, h: 900};
  const camera = new THREE.PerspectiveCamera(30, 16 / 9, 0.05, 6000);

  // environment — a warm pale room, PMREM'd, so the metal has something to reflect
  const pmrem = new THREE.PMREMGenerator(renderer);
  const env = new THREE.Scene();
  env.background = new THREE.Color('#ded5c4');
  const panel = (hex, mul, w, h, pos) => {
    const m = new THREE.Mesh(new THREE.PlaneGeometry(w, h), new THREE.MeshBasicMaterial({color: new THREE.Color(hex).multiplyScalar(mul), side: THREE.DoubleSide}));
    m.position.set(...pos);
    m.lookAt(0, 0, 0);
    env.add(m);
  };
  panel('#fff4e2', 3.2, 14, 8, [-9, 7, 6]); // key
  panel('#e8f0ff', 1.6, 12, 8, [10, 5, -4]); // cool fill
  panel('#ffffff', 2.2, 16, 6, [0, 11, -9]); // top rim
  const floor = new THREE.Mesh(new THREE.CircleGeometry(24, 32), new THREE.MeshBasicMaterial({color: '#b9ae99'}));
  floor.rotation.x = -Math.PI / 2;
  floor.position.y = -4;
  env.add(floor);
  scene.environment = pmrem.fromScene(env, 0.04).texture;
  scene.environmentIntensity = 0.9;
  pmrem.dispose();

  // sun + shadow
  const SUN_DIR = new THREE.Vector3(-0.42, 0.78, 0.46).normalize();
  const EXT = 18;
  const sun = new THREE.DirectionalLight('#fff7ec', 2.2);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, {left: -EXT, right: EXT, top: EXT, bottom: -EXT, near: 2, far: 160});
  sun.shadow.bias = -0.0004;
  sun.shadow.normalBias = 0.004;
  scene.add(sun, sun.target);
  scene.add(new THREE.HemisphereLight('#fffcf4', '#c9bda6', 0.55));

  // ground — concrete pad with a blast scar, fading into the backdrop
  const ground = new THREE.Mesh(
    new THREE.PlaneGeometry(600, 600),
    new THREE.ShaderMaterial({
      side: THREE.DoubleSide,
      uniforms: {uG: {value: new THREE.Color(COL.ground)}, uM: {value: new THREE.Color(COL.mark)}, uBg: {value: new THREE.Color(COL.bg)}},
      vertexShader: 'varying vec3 vW; void main(){ vec4 wp = modelMatrix * vec4(position,1.0); vW = wp.xyz; gl_Position = projectionMatrix * viewMatrix * wp; }',
      fragmentShader: `
        varying vec3 vW; uniform vec3 uG, uM, uBg;
        void main() {
          float d = length(vW.xz);
          float pad = 1.0 - smoothstep(6.6, 7.0, d);
          float ring = 1.0 - smoothstep(0.0, 0.18, abs(d - 6.8));
          float scar = (1.0 - smoothstep(2.2, 2.6, d)) * 0.5;
          float n = fract(sin(dot(floor(vW.xz * 24.0), vec2(12.9898, 78.233))) * 43758.5453);
          vec3 col = mix(uG, uM, clamp(pad * 0.8 + ring * 0.9 + scar, 0.0, 1.0));
          col *= 0.985 + 0.03 * n;
          gl_FragColor = vec4(mix(col, uBg, smoothstep(26.0, 140.0, d)), 1.0);
        }`,
    }),
  );
  ground.rotation.x = -Math.PI / 2;
  scene.add(ground);
  const shade = new THREE.Mesh(new THREE.PlaneGeometry(600, 600), new THREE.ShadowMaterial({color: COL.shadow, opacity: 0.3}));
  shade.rotation.x = -Math.PI / 2;
  shade.position.y = 0.01;
  shade.receiveShadow = true;
  shade.material.polygonOffset = true;
  shade.material.polygonOffsetFactor = -4;
  shade.material.polygonOffsetUnits = -8;
  scene.add(shade);

  const rocket = buildRocket();
  scene.add(rocket.root);

  // post: render + GTAO + output. No bloom — the pale backdrop sits at any usable threshold.
  const composer = new EffectComposer(renderer, new THREE.WebGLRenderTarget(4, 4, {type: THREE.HalfFloatType, samples: 8}));
  composer.addPass(new RenderPass(scene, camera));
  const gtao = new GTAOPass(scene, camera, size.w, size.h);
  gtao.output = GTAOPass.OUTPUT.Default;
  gtao.blendIntensity = 0.75;
  gtao.updateGtaoMaterial({radius: 0.22, distanceExponent: 1.5, thickness: 0.6, scale: 1.1, samples: 16, distanceFallOff: 1.0, screenSpaceRadius: false});
  gtao.updatePdMaterial({lumaPhi: 10, depthPhi: 2, normalPhi: 3, radius: 6, rings: 2, samples: 16});
  composer.addPass(gtao);
  composer.addPass(new OutputPass());

  function resize(w, h, pr) {
    size.w = w;
    size.h = h;
    renderer.setPixelRatio(pr);
    renderer.setSize(w, h, false);
    composer.setPixelRatio(pr);
    composer.setSize(w, h);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
  }

  const tmp = new THREE.Vector3();
  const right = new THREE.Vector3().crossVectors(new THREE.Vector3(0, 1, 0), SUN_DIR).normalize();
  const upL = new THREE.Vector3().crossVectors(SUN_DIR, right);
  const pv = new THREE.Vector3();
  let lastCut = null;

  function frame(st, cam) {
    rocket.update(st);
    const y = BASE_Y + (st.alt ?? 0) * ALT_K;
    rocket.root.position.set(0, y, 0);
    // the section plane faces the camera and contains the vehicle axis at any altitude
    rocket.clip.normal.set(-Math.sin(cam.az), 0, -Math.cos(cam.az));
    rocket.clip.constant = 0;
    const ty = cam.ty + y;
    const ce = Math.cos(cam.el);
    camera.position.set(cam.tx + cam.d * ce * Math.sin(cam.az), ty + cam.d * Math.sin(cam.el), cam.tz + cam.d * ce * Math.cos(cam.az));
    camera.lookAt(cam.tx, ty, cam.tz);
    camera.setViewOffset(size.w, size.h, -(cam.sx ?? 0), -(cam.sy ?? 0), size.w, size.h);
    camera.updateMatrixWorld();
    rocket.root.updateMatrixWorld(true);
    // snap the sun target to shadow texels so the shadow does not shimmer as the camera moves
    tmp.set(0, y, 0);
    const texel = (2 * EXT) / sun.shadow.mapSize.x;
    const rr = Math.round(tmp.dot(right) / texel) * texel;
    const uu = Math.round(tmp.dot(upL) / texel) * texel;
    const dd = tmp.dot(SUN_DIR);
    sun.target.position.copy(right).multiplyScalar(rr).addScaledVector(upL, uu).addScaledVector(SUN_DIR, dd);
    sun.position.copy(sun.target.position).addScaledVector(SUN_DIR, 70);
    sun.target.updateMatrixWorld();
    // GTAO must see the same cut as the model, or the cut half returns as a pale ghost
    const cut = (st.section ?? 0) > 0.02;
    if (cut !== lastCut) {
      lastCut = cut;
      if (gtao.normalMaterial) {
        gtao.normalMaterial.clippingPlanes = cut ? [rocket.clip] : [];
        gtao.normalMaterial.needsUpdate = true;
      }
    }
    composer.render();
  }

  function project(x, y, z) {
    pv.set(x, y, z).project(camera);
    if (pv.z > 1) return null;
    return [(pv.x * 0.5 + 0.5) * size.w, (-pv.y * 0.5 + 0.5) * size.h];
  }

  function setQuality({samples, ao, shadow}) {
    if (samples !== undefined) {
      const mk = () => new THREE.WebGLRenderTarget(4, 4, {type: THREE.HalfFloatType, samples});
      composer.renderTarget1.dispose();
      composer.renderTarget2.dispose();
      composer.renderTarget1 = mk();
      composer.renderTarget2 = mk();
      composer.writeBuffer = composer.renderTarget1;
      composer.readBuffer = composer.renderTarget2;
      composer.setSize(size.w, size.h);
    }
    if (ao !== undefined) gtao.enabled = ao;
    if (shadow !== undefined && sun.shadow.mapSize.x !== shadow) {
      sun.shadow.mapSize.set(shadow, shadow);
      if (sun.shadow.map) {
        sun.shadow.map.dispose();
        sun.shadow.map = null;
      }
    }
  }

  return {renderer, scene, camera, rocket, composer, gtao, sun, resize, frame, project, size, setQuality};
}