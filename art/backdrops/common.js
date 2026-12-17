// @ts-check
// Shared runner for the TaskDock backdrops: 240x480, locked camera, layers sky / far / mid / play.
// Only x 30..210 and y 0..350 are always visible; the header text covers y 0..27, the to-do list starts at y 106,
// so everything below that line stays dark and calm. Runs inside a pixelcore project (./engine).
import plan0 from './plan.json' with { type: 'json' };
import { createApp, setFrame, withUrlEnv, bakeScene, blockoutScene, buildPalette, registerPalette, hexToLinear } from './engine/pixelcore.js';

export const W = 240, H = 480;
export const UNLIT = { unlit: true };

/**
 * @param {{ light: any, ramps: ArrayLike<number>[], lights: any[], stages: (layer: (name: string) => string, z: (name: string) => number) => any[] }} def
 */
export async function run(def) {
  setFrame(W, H);
  const plan = structuredClone(plan0);
  Object.assign(plan.light, def.light);
  const B = blockoutScene(plan, { view: [W, H], paint: null });
  registerPalette('plan', buildPalette({ ramps: def.ramps }));
  const layer = (/** @type {string} */ n) => B.layerOf[n];
  const z = (/** @type {string} */ n) => B.stack.planes.find((p) => p.name === B.layerOf[n])?.z ?? 0.8;
  const stages = def.stages(layer, z);
  const ENV = withUrlEnv(B.stack.apply({ ...B.env, palette: 'plan', bloom: { halo: 0 }, lights: { dither: 0.02 } }));
  ENV.fog = { density: 0 };                                   // every plane is painted in its final tones: no air on top, or the snap changes their hue
  const LIGHTS = def.lights.map((l, i) => ({ name: `lamp${i + 1}`, kind: 'point', soft: true, emis: 118, ...l, color: hexToLinear(l.color) }));
  const scene = (/** @type {any} */ app) => ({
    camera: { x: B.first[0], y: B.first[1] },
    enter() {
      const baked = bakeScene({ layers: B.stack.layers, stages, view: [W, H], size: B.size, seed: B.seed });
      app.renderer.setEnvironment(ENV);
      app.renderer.preloadPalette('plan');
      app.setLayers(baked);
    },
    render(/** @type {any} */ r) { for (const l of LIGHTS) r.addLight(l); },
    inspect: () => ({ lamps: LIGHTS.length }),
  });
  const app = await createApp({ canvas: /** @type {HTMLCanvasElement} */ (document.getElementById('view')), width: W, height: H,
    seed: B.seed, rendererOptions: { depth: B.stack.depth }, scenes: { main: scene }, initial: 'main' });
  const px = /** @type {any} */ (globalThis).__px;
  if (px) px.lights = () => LIGHTS;
  app.start();
}
