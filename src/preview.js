// One shared WebGL renderer; draws only on demand (no animation loop).
import * as THREE from './vendor/three.module.js';
import { GLTFLoader } from './vendor/GLTFLoader.js';
let renderer, loading;
const camera = new THREE.PerspectiveCamera(30, 1.5, 0.01, 20);
export async function snapshot(name, angle = 0.35) {
  loading ??= new GLTFLoader().loadAsync('assets/cosmetics.glb');
  const gltf = await loading;
  const source = gltf.scene.children.find(o => o.name === name.replaceAll(' ', '_'));
  if (!source) throw new Error('Model missing: ' + name);
  if (!renderer) {
    renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true });
    renderer.setSize(360, 240);
  }
  const model = source.clone();
  const scene = new THREE.Scene().add(model, new THREE.HemisphereLight(0xffffff, 0x555577, 5));
  const box = new THREE.Box3().setFromObject(model);
  const size = box.getSize(new THREE.Vector3()), mid = box.getCenter(new THREE.Vector3());
  model.position.sub(mid);
  const d = Math.max(size.x, size.y, size.z) * 1.9;
  // Face the widest side of the model.
  const a = angle + (size.x < size.z ? Math.PI / 2 : 0);
  camera.position.set(Math.sin(a) * d, d * 0.2, Math.cos(a) * d);
  camera.lookAt(0, 0, 0);
  renderer.render(scene, camera);
  return renderer.domElement.toDataURL();
}
