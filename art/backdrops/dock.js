// @ts-check
// TaskDock backdrop: a wooden dock on a forest lake after sunset. Still, 240x480; only x 30..210 is always visible.
import plan from './plan.json' with { type: 'json' };
import { createApp, setFrame, withUrlEnv, bakeScene, blockoutScene, buildPalette, registerPalette, hexToLinear, rampFrom, litRamp, mixHex,
  skyGradient, starField, discBody, softField, streakField, bakeReflection, bakeOcclusion, shapePoly, shapeRect, shapeFn, shapeProfile, shapeEdge, formFlat, formPlane, formRound,
  formRelief, patternOf, patternSum, paintSurface, hash2, valueNoise, materialId } from './engine/pixelcore.js';

const [W, H] = plan.size;
setFrame(W, H);
const B = blockoutScene(plan, { view: [W, H], paint: null });

const HZ = 64;                                                // the waterline of the far shore
const SKY = rampFrom([0x10282c, 0x1c4443, 0x356a5c, 0x6f9c78, 0xbcc48c, 0xe8d6a0], 10);
const STAR = [0x4f7a74, 0x8fb8a4, 0xdcecd0];
const MOON = rampFrom([0x7f9c84, 0xc8d6b0, 0xf4f2d8], 4);
const RIDGE = rampFrom([0x1d3f38, 0x3c6a58, 0x6a947a], 6);
const PINE = rampFrom([0x0a1d1a, 0x1b4234, 0x3d6f4c], 7);
const WATER = rampFrom([0x0b1b1c, 0x102a29, 0x19403a, 0x2c6253, 0x5c9077], 12); // dark -> light
const WOOD = rampFrom([0x1c1614, 0x5a4332, 0x9a7a58], 7);
const HULL = rampFrom([0x1e1a1c, 0x6e3a2c, 0xb87850], 6);
const AMBER = [0x5a4a2c, 0x8f6a34, 0xd09848, 0xffcf82, 0xfff0c0];
const lampCol = hexToLinear(0xffb56a);
const near = [0.1, 0.13, 0.12];
const o = { steps: 7, from: 0, to: 1, litClamp: 0.8, fill: near };
const lit = [litRamp(WOOD, lampCol.map((c) => c * 2.2), o), litRamp(HULL, lampCol.map((c) => c * 1.2), o), litRamp(WOOD, [0.9, 1, 0.75], o)];
const keep = B.colors.filter((c) => ((c >> 8) & 255) > ((c >> 16) & 255) + 18).slice(0, 110);  // the greens the plan's light makes; warm tones come from WOOD and HULL only
registerPalette('plan', buildPalette({ ramps: [SKY, STAR, MOON, RIDGE, PINE, WATER, WOOD, HULL, AMBER, ...lit], colors: keep }));

/** a conifer: stacked skirts, each wider than the last, its tip off-centre; k varies the silhouette */
function conifer(x, foot, h, seed) {
  const tiers = Math.max(2, Math.round(h / 4.2)), wide = h * (0.2 + 0.1 * hash2(seed, 1, 3)), lean = (hash2(seed, 2, 3) - 0.5) * 2;
  return shapeFn(Math.floor(x - wide - 3), foot - h, Math.ceil(wide * 2 + 6), h + 1, (X, Y) => {
    const t = (Y - (foot - h)) / h;
    if (t < 0) return 0;
    const f = (t * tiers) % 1, skirt = (0.35 + 0.65 * f) * (0.25 + 0.85 * t) * wide, side = X - x - lean * (1 - t);
    const rag = (hash2(X, Y >> 1, seed) - 0.5) * 1.2;
    return Math.abs(side) <= Math.max(0.5, skirt + (t > 0.2 ? rag : 0)) ? 1 : 0;
  });
}
const ridgeY = (x) => 44 - 13 * valueNoise(x / 44, 0.5, 11) - 7 * valueNoise(x / 17, 2.5, 12) + 5 * Math.abs(x - 130) / 130;
const shoreY = (x) => HZ - 2 - Math.max(0, (70 - x) / 70) ** 1.3 * 15 - Math.max(0, (x - 172) / 68) ** 1.2 * 13 - 2 * valueNoise(x / 12, 1, 8);

const stages = [
  { name: 'sky', paint(ctx) {
    const L = ctx.layers[B.layerOf.sky];
    skyGradient(L, 0, 0, W, HZ + 2, SKY, { seam: 3, warp: 3, curve: 1.35, glow: { x: 150, y: 60, r: 120, ry: 34, steps: 2.4 }, seed: 4 });
    starField(L, 0, 0, W, 34, STAR, { density: 34, bright: 0.12, emis: 0, seed: 9, mask: (x, y) => Math.hypot(x - 152, y - 22) > 10 });
    const mx = 152, my = 22;                                  // a clean crescent, open to the upper left
    for (let y = -6; y <= 6; y++) for (let x = -6; x <= 6; x++) if (x * x + y * y <= 27 && (x + 2.6) ** 2 + (y + 1.8) ** 2 > 23) L.put(mx + x, my + y, x + y > 4 ? MOON[3] : MOON[2]);
  } },
  { name: 'ridge', paint(ctx) {
    const name = B.layerOf.far, L = ctx.layers[name], z = B.stack.planes.find((p) => p.name === name)?.z ?? 0.8;
    const hill = shapeFn(0, 10, W, HZ - 8, (x, y) => (y >= ridgeY(x) - (hash2(x >> 1, 3, 5) > 0.45 ? 1 + hash2(x, 4, 5) * 1.6 : 0) ? 1 : 0));
    paintSurface(L, hill, formRelief({ shape: hill, round: 8, bumps: [[0.05, 4], [0.14, 1.4]], seed: 3 }), { ramp: RIDGE, body: 3, pattern: patternOf('clumps', { cell: 5, relief: 0, seed: 4 }), occ: 0, detail: 0.6 }, { z });
  } },
  { name: 'shore', paint(ctx) {
    const name = B.layerOf.mid, L = ctx.layers[name], z = B.stack.planes.find((p) => p.name === name)?.z ?? 0.7;
    const bank = shapeFn(0, 30, W, HZ - 28, (x, y) => (y >= shoreY(x) ? 1 : 0));
    paintSurface(L, bank, formRelief({ shape: bank, round: 4, seed: 6 }), { ramp: PINE, body: 2, pattern: patternOf('streaks', { cell: 3 }), occ: 0 }, { z });
    for (let i = 0, x = -2; x < W + 4; i++) {
      const edge = Math.abs(x - 124) / 120, r = hash2(i, 5, 21);
      const h = Math.round((5 + 20 * edge ** 1.25) * (0.6 + 0.6 * r));
      const gap = x > 96 && x < 150 && hash2(i, 9, 4) < 0.45;
      if (!gap) {
        const s = conifer(Math.round(x), Math.round(shoreY(Math.max(0, Math.min(W - 1, x))) + 3 + r * 2), Math.max(5, h), i + 40);
        paintSurface(L, s, formRound({ of: 'cone', box: [s.x, s.y, s.w, s.h], bands: 3, light: [0.8, -0.6], tilt: [0.5, 0.1, -0.3] }), { ramp: PINE, body: 2 + (hash2(i, 7, 2) > 0.6 ? 1 : 0), pattern: patternOf('streaks', { cell: 2, along: 'u' }), occ: 0, seed: i }, { z: z - 0.002 * (1 + (i % 3)) });
      }
      x += 3 + hash2(i, 6, 8) * (3 + 3 * edge);
    }
  } },
  { name: 'lake', paint(ctx) {
    const L = ctx.layers[B.layerOf.play], D = [...WATER].reverse();     // light at the far shore -> dark at the foot
    L.brush({ z: 0.6, occ: 0, emis: 0, nx: 0, ny: 0, mat: { unlit: true, reflect: 0.6 } });
    const y0 = HZ;
    softField(L, 0, y0, W, H - y0, D, { from: 2.2, to: 10.6, curve: 0.42, amp: 0.9, cell: [110, 16], seam: 2, warp: 5, seed: 12 });
    // the far shore and its hills, mirrored and darkened, broken up as they come nearer
    const mix = (k) => (c, under) => mixHex(under, c, k);
    bakeReflection(L, ctx.layers[B.layerOf.far], { line: HZ, y: HZ, h: 34, gap: 0.5, jitter: 2, tone: mix(0.35), seed: 5 });
    bakeReflection(L, ctx.layers[B.layerOf.mid], { line: HZ, y: HZ, h: 30, gap: 0.4, jitter: 2, tone: mix(0.7), seed: 6 });
    L.brush({ ztest: false });
    streakField(L, 0, y0 + 2, W, 70, [WATER[6], WATER[7], WATER[8]], { gap: [3, 8], len: [5, 22], density: 0.16, focus: { x: 150, w: 70, boost: 1.6 }, seed: 8 });
    streakField(L, 0, y0 + 72, W, H - y0 - 72, [WATER[2], WATER[3]], { gap: [8, 17], len: [16, 46], density: 0.14, seed: 18 });
    L.brush({ ztest: true, mat: {} });
  } },
  { name: 'dock', paint(ctx) {
    const L = ctx.layers[B.layerOf.play];
    const wood = (body, k = {}) => ({ ramp: WOOD, body, occ: 0, wear: 0.25, ...k });
    const post = (x, y, w, h, z) => paintSurface(L, shapeRect(x, y, w, h), formRound({ of: 'cylinder', box: [x, y, w, h], light: [0.8, -0.4] }), wood(2, { pattern: patternOf('streaks', { along: 'v', cell: 2 }) }), { z });
    // far row of piles, then the deck, then the near row
    for (const [x, y] of [[130, 94], [172, 93], [216, 92]]) post(x, y, 3, 9, 0.5);
    const deck = shapeEdge(shapePoly([[113, 88], [240, 84], [240, 93], [105, 97]].flat()), { kind: 'step', amp: 1, cell: 5, sides: 'bottom', seed: 4 });
    paintSurface(L, deck, formPlane({ origin: [105, 97], pitch: 45 }), wood(4, { pattern: (F, M) => {
      const b = Math.floor((F.x ?? F.u) / 5 + 0.001); return (Math.floor(F.u) % 5 === 0 ? -2 : 0) + (hash2(b, 1, 7) > 0.7 ? 1 : 0); } }), { z: 0.46 });
    paintSurface(L, shapePoly([[105, 97], [240, 93], [240, 97], [105, 101]].flat()), formFlat(), wood(2, { pattern: patternOf('boards', { along: 'u', cell: 4 }) }), { z: 0.45 });
    for (const [x, y, h] of [[107, 93, 19], [148, 92, 18], [190, 91, 17], [230, 90, 17]]) { post(x, y, 4, h, 0.44); L.brush({ z: 0.43, occ: 0, mat: {} }); L.hline(x, x + 3, y, WOOD[5]); }
    // the lamp pole, its arm and the lantern
    post(124, 50, 2, 41, 0.45);
    L.brush({ z: 0.44, occ: 0, mat: {} });
    L.hline(114, 126, 52, WOOD[3]); L.hline(114, 126, 53, WOOD[1]); L.put(122, 54, WOOD[2]); L.put(121, 54, WOOD[2]); L.put(123, 55, WOOD[2]);
    L.vline(116, 54, 55, WOOD[1]);
    L.rect(114, 56, 5, 1, WOOD[1]); L.rect(113, 57, 7, 1, WOOD[2]); L.rect(114, 63, 5, 1, WOOD[1]);
    L.brush({ z: 0.43, occ: 0, emis: 118, mat: {} }); L.rect(114, 58, 5, 5, AMBER[3]);
    L.brush({ emis: 128 }); L.rect(115, 59, 3, 3, AMBER[4]);
    L.brush({ emis: 0 });
    // a rowboat tied to the first pile
    const hull = shapeFn(58, 88, 40, 12, (x, y) => { const t = (x - 78) / 18; const top = 92 - 3.2 * t * t * (t > 0 ? 1.15 : 0.9), bot = 99.5 - 5.5 * Math.abs(t) ** 3; return Math.abs(t) <= 1 && y >= top && y <= bot ? 1 : 0; });
    paintSurface(L, hull, formRound({ of: 'cylinderX', box: [58, 88, 40, 12], light: [0.5, -1], tilt: [0.5, 0, -0.4] }), { ramp: HULL, body: 2, occ: 0, pattern: patternOf('boards', { along: 'u', cell: 3 }) }, { z: 0.47 });
    L.brush({ z: 0.465, occ: 0, mat: {} });
    for (let x = 61; x <= 95; x++) { const t = (x - 78) / 18; L.put(x, Math.round(92 - 3.2 * t * t * (t > 0 ? 1.15 : 0.9)), HULL[4]); }
    L.rect(72, 93, 2, 2, WOOD[1]); L.rect(84, 93, 2, 2, WOOD[1]);
    for (let x = 96; x <= 107; x++) L.put(x, Math.round(90 + 3 * Math.sin(((x - 96) / 11) * Math.PI)), WOOD[4]);
  } },
  { name: 'mirror', paint(ctx) {
    const L = ctx.layers[B.layerOf.play];
    // what stands in the near water: piles, deck edge, boat; only lake px take it (their material reflects)
    bakeReflection(L, L, { line: 110, x: 104, w: 136, y: 110, h: 20, onMat: true, gap: 0.55, jitter: 2, emis: 0, tone: (c, u) => mixHex(u, c, 0.3), seed: 3 });
    bakeReflection(L, L, { line: 99, x: 56, w: 44, y: 100, h: 9, onMat: true, gap: 0.3, jitter: 1, emis: 0, tone: (c, u) => mixHex(u, c, 0.45), seed: 4 });
    L.brush({ z: 0.6, occ: 0, emis: 0, mat: { unlit: true, reflect: 0.6 }, ztest: false });
    // the lantern's path, broken dashes that widen and fade toward the viewer
    for (let y = 103, i = 0; y < 158; i++) {
      const t = (y - 103) / 55, w = Math.round((2 + 5 * (1 - Math.abs(t - 0.35))) * (0.5 + hash2(i, 1, 6))), x = 116 + Math.round((hash2(i, 2, 6) - 0.5) * (3 + 6 * t)), c = t < 0.22 ? AMBER[2] : t < 0.5 ? AMBER[1] : AMBER[0];
      for (let k = -(w >> 1); k <= w >> 1; k++) if (L.albedo && !(x + k >= 105 && y < 112 && x + k <= 111)) L.put(x + k, y, c);
      y += 2 + Math.floor(t * 4 + hash2(i, 3, 6) * 2);
    }
    L.brush({ ztest: true, mat: {} });
  } },
];

const ENV = withUrlEnv(B.stack.apply({ ...B.env, palette: 'plan', bloom: { halo: 0 }, lights: { dither: 0.02 } }));
const LIGHTS = [{ name: 'lamp1', x: 116, y: 64, radius: 62, color: lampCol, kind: 'point', intensity: 0.75, soft: true, emis: 118 }];

const scene = (app) => ({
  camera: { x: B.first[0], y: B.first[1] },
  enter() {
    const baked = bakeScene({ layers: B.stack.layers, stages, view: [W, H], size: B.size, seed: B.seed });
    app.renderer.setEnvironment(ENV);
    app.renderer.preloadPalette('plan');
    app.setLayers(baked);
  },
  render(r) { for (const l of LIGHTS) r.addLight(l); },
  inspect: () => ({ lamps: LIGHTS.length }),
  boxes: () => [{ name: 'lantern', x: 106, y: 48, w: 24, h: 24 }, { name: 'boat', x: 56, y: 84, w: 44, h: 20 }, { name: 'dock', x: 104, y: 82, w: 106, h: 32 }],
});
const app = await createApp({ canvas: /** @type {HTMLCanvasElement} */ (document.getElementById('view')), width: W, height: H,
  seed: B.seed, rendererOptions: { depth: B.stack.depth }, scenes: { main: scene }, initial: 'main' });
const px = /** @type {any} */ (globalThis).__px;
if (px) px.lights = () => LIGHTS;
app.start();
