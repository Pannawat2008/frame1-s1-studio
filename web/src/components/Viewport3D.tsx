import React, { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { MeshData, PartInstance } from "../engine/cadEngine";

interface Viewport3DProps {
  instances: PartInstance[];
  meshes: Record<string, MeshData>;
  explodePct?: number;
  showEdges?: boolean;
  onSelectPart?: (inst: PartInstance | null) => void;
}

function buildThreeGeometry(data: MeshData): THREE.BufferGeometry {
  const geom = new THREE.BufferGeometry();
  geom.setAttribute("position", new THREE.Float32BufferAttribute(data.positions, 3));
  geom.setAttribute("normal", new THREE.Float32BufferAttribute(data.normals, 3));
  geom.setIndex(data.indices);
  geom.computeBoundingSphere();
  return geom;
}

function colorForPart(partId: string): number {
  switch (partId) {
    case "profile_beam":
      return 0xa8c7dc;
    case "corner_cube_3way":
      return 0x38bdf8;
    case "corner_l_90":
      return 0x64748b;
    case "joiner_inline_t":
      return 0xfbbf24;
    case "tnut_narrow":
      return 0xf59e0b;
    case "end_cap":
      return 0x334155;
    case "mounting_foot":
      return 0x1e293b;
    default:
      return 0x94a3b8;
  }
}

export const Viewport3D: React.FC<Viewport3DProps> = ({
  instances,
  meshes,
  explodePct = 0,
  showEdges = false,
  onSelectPart,
}) => {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const sceneRef = useRef<THREE.Scene | null>(null);
  const cameraRef = useRef<THREE.PerspectiveCamera | null>(null);
  const controlsRef = useRef<OrbitControls | null>(null);
  const groupRef = useRef<THREE.Group | null>(null);
  const centerRef = useRef<THREE.Vector3>(new THREE.Vector3(0, 0, 0));
  const radiusRef = useRef<number>(250);
  const autoFramedKeyRef = useRef<string>("");
  const [selectedLabel, setSelectedLabel] = useState<string>("Select a part to inspect");
  const [activeView, setActiveView] = useState<"iso" | "front" | "top" | "right" | "fit">("iso");

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;

    const scene = new THREE.Scene();
    sceneRef.current = scene;

    const camera = new THREE.PerspectiveCamera(
      42,
      host.clientWidth / Math.max(host.clientHeight, 1),
      0.5,
      10000
    );
    camera.up.set(0, 0, 1);
    camera.position.set(420, -440, 320);
    cameraRef.current = camera;

    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setSize(host.clientWidth, host.clientHeight);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.08;
    host.appendChild(renderer.domElement);

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.08;
    controlsRef.current = controls;

    // 3-point neutral workshop lighting
    scene.add(new THREE.AmbientLight(0xf4f4f5, 0.72));
    const keyLight = new THREE.DirectionalLight(0xffffff, 1.3);
    keyLight.position.set(500, -400, 800);
    scene.add(keyLight);
    const fillLight = new THREE.DirectionalLight(0xd4d4d8, 0.55);
    fillLight.position.set(-500, 450, 350);
    scene.add(fillLight);
    const rimLight = new THREE.DirectionalLight(0xe4e4e7, 0.4);
    rimLight.position.set(0, 500, -400);
    scene.add(rimLight);

    // CAD floor grid in XY plane (Z-up)
    const grid = new THREE.GridHelper(1200, 24, 0x27272a, 0x1c1c1e);
    grid.rotation.x = Math.PI / 2;
    grid.position.set(200, 160, -6);
    scene.add(grid);

    const axes = new THREE.AxesHelper(75);
    scene.add(axes);

    const rootGroup = new THREE.Group();
    scene.add(rootGroup);
    groupRef.current = rootGroup;

    const raycaster = new THREE.Raycaster();
    const pointer = new THREE.Vector2();
    let downX = 0;
    let downY = 0;

    const onDown = (ev: PointerEvent) => {
      downX = ev.clientX;
      downY = ev.clientY;
    };
    const onUp = (ev: PointerEvent) => {
      if (Math.hypot(ev.clientX - downX, ev.clientY - downY) > 5) return;
      const rect = renderer.domElement.getBoundingClientRect();
      pointer.x = ((ev.clientX - rect.left) / rect.width) * 2 - 1;
      pointer.y = -((ev.clientY - rect.top) / rect.height) * 2 + 1;
      raycaster.setFromCamera(pointer, camera);
      const hits = raycaster.intersectObjects(rootGroup.children, false);
      if (hits.length > 0) {
        const inst = hits[0].object.userData?.instance as PartInstance | undefined;
        if (inst) {
          setSelectedLabel(`${inst.role} · ${inst.part_id} (${inst.length_mm.toFixed(1)} mm)`);
          onSelectPart?.(inst);
        }
      } else {
        setSelectedLabel("Select a part to inspect");
        onSelectPart?.(null);
      }
    };
    renderer.domElement.addEventListener("pointerdown", onDown);
    renderer.domElement.addEventListener("pointerup", onUp);

    let rafId = 0;
    const animate = () => {
      rafId = requestAnimationFrame(animate);
      controls.update();
      renderer.render(scene, camera);
    };
    animate();

    const ro = new ResizeObserver(() => {
      if (!host) return;
      const w = host.clientWidth;
      const h = Math.max(host.clientHeight, 1);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
    });
    ro.observe(host);

    return () => {
      cancelAnimationFrame(rafId);
      ro.disconnect();
      renderer.domElement.removeEventListener("pointerdown", onDown);
      renderer.domElement.removeEventListener("pointerup", onUp);
      controls.dispose();
      renderer.dispose();
      if (renderer.domElement.parentNode === host) {
        host.removeChild(renderer.domElement);
      }
    };
  }, [onSelectPart]);

  // Rebuild meshes & instances when geometry or explode % updates
  useEffect(() => {
    const group = groupRef.current;
    if (!group) return;

    while (group.children.length > 0) {
      const child = group.children.pop()!;
      if (child instanceof THREE.Mesh) {
        // shared geometries disposed below
      }
    }

    const builtGeoms = new Map<string, THREE.BufferGeometry>();
    for (const [k, data] of Object.entries(meshes)) {
      builtGeoms.set(k, buildThreeGeometry(data));
    }

    // Compute assembly centroid for explode expansion
    const centroid = new THREE.Vector3();
    if (instances.length > 0) {
      for (const inst of instances) {
        centroid.x += inst.position[0];
        centroid.y += inst.position[1];
        centroid.z += inst.position[2];
      }
      centroid.divideScalar(instances.length);
    }

    const matCache = new Map<string, THREE.MeshStandardMaterial>();
    for (const inst of instances) {
      const geom = builtGeoms.get(inst.mesh_key);
      if (!geom) continue;
      let mat = matCache.get(inst.part_id);
      if (!mat) {
        const isMetal = inst.part_id === "profile_beam" || inst.part_id === "corner_l_90";
        mat = new THREE.MeshStandardMaterial({
          color: colorForPart(inst.part_id),
          metalness: isMetal ? 0.55 : 0.25,
          roughness: isMetal ? 0.34 : 0.48,
        });
        matCache.set(inst.part_id, mat);
      }

      const mesh = new THREE.Mesh(geom, mat);
      const px = inst.position[0] + (inst.position[0] - centroid.x) * (explodePct / 100) * 0.45;
      const py = inst.position[1] + (inst.position[1] - centroid.y) * (explodePct / 100) * 0.45;
      const pz = inst.position[2] + (inst.position[2] - centroid.z) * (explodePct / 100) * 0.45;
      mesh.position.set(px, py, pz);
      mesh.rotation.set(inst.rotation_rad[0], inst.rotation_rad[1], inst.rotation_rad[2], "XYZ");
      mesh.userData = { instance: inst };
      group.add(mesh);

      if (showEdges) {
        const edges = new THREE.EdgesGeometry(geom, 32);
        const line = new THREE.LineSegments(
          edges,
          new THREE.LineBasicMaterial({ color: 0x09090b, transparent: true, opacity: 0.5 })
        );
        line.position.copy(mesh.position);
        line.rotation.copy(mesh.rotation);
        group.add(line);
      }
    }

    const box = new THREE.Box3().setFromObject(group);
    if (!box.isEmpty()) {
      const c = new THREE.Vector3();
      const size = new THREE.Vector3();
      box.getCenter(c);
      box.getSize(size);
      centerRef.current.copy(c);
      radiusRef.current = Math.max(size.length() * 0.68, 22);
      const frameKey = `${instances.length}:${Math.round(size.x)}:${Math.round(size.y)}:${Math.round(size.z)}`;
      if (cameraRef.current && controlsRef.current) {
        controlsRef.current.target.copy(c);
        if (autoFramedKeyRef.current !== frameKey) {
          autoFramedKeyRef.current = frameKey;
          const d = radiusRef.current * 1.9;
          cameraRef.current.position.set(c.x + d * 0.72, c.y - d * 0.78, c.z + d * 0.55);
        }
        controlsRef.current.update();
      }
    }

    return () => {
      for (const g of builtGeoms.values()) g.dispose();
      for (const m of matCache.values()) m.dispose();
    };
  }, [instances, meshes, explodePct, showEdges]);

  const setCameraPreset = (preset: "iso" | "front" | "top" | "right" | "fit") => {
    setActiveView(preset);
    const cam = cameraRef.current;
    const ctrl = controlsRef.current;
    if (!cam || !ctrl) return;
    const c = centerRef.current;
    const d = radiusRef.current * 1.85;
    ctrl.target.copy(c);
    switch (preset) {
      case "iso":
      case "fit":
        cam.position.set(c.x + d * 0.72, c.y - d * 0.78, c.z + d * 0.55);
        break;
      case "front":
        cam.position.set(c.x, c.y - d, c.z);
        break;
      case "top":
        cam.position.set(c.x, c.y - 0.01, c.z + d);
        break;
      case "right":
        cam.position.set(c.x + d, c.y, c.z);
        break;
    }
    ctrl.update();
  };

  const cameraViews: { id: "iso" | "front" | "top" | "right" | "fit"; label: string }[] = [
    { id: "iso", label: "Iso" },
    { id: "front", label: "Front" },
    { id: "top", label: "Top" },
    { id: "right", label: "Right" },
    { id: "fit", label: "Fit" },
  ];

  return (
    <div className="viewport-wrap" ref={hostRef}>
      <div className="viewport-hud-top">
        <div className="hud-bar">
          {cameraViews.map((v) => (
            <button
              key={v.id}
              className={`hud-btn ${activeView === v.id ? "active" : ""}`}
              onClick={() => setCameraPreset(v.id)}
            >
              {v.label}
            </button>
          ))}
        </div>
        <div className="hud-bar">
          <span className="hud-readout">{selectedLabel}</span>
        </div>
      </div>
      <div className="viewport-hud-bottom">
        <div className="hud-bar">
          <span className="hud-readout">
            Left drag orbit · Right drag pan · Scroll zoom · Z-up mm
          </span>
        </div>
      </div>
    </div>
  );
};
