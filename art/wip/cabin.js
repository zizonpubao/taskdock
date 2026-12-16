// @ts-check
// A log cabin in a snowy valley at night, its windows lit, a faint aurora. Blue, beside the green dock.
import { run, W, H, UNLIT } from './common.js';
import { rampFrom, litRamp, hexToLinear, mixHex, skyGradient, starField, softField, streakField, shapeRect, shapePoly, shapeFn, formFlat, formRound, formPlane,
  patternOf, paintSurface, hash2, valueNoise, ditherStep } from './engine/pixelcore.js';

const SKY = rampFrom([0x0c1530, 0x14264c, 0x234572, 0x3c6a92, 0x6f9db4], 9);
const STAR = [0x5a78a0, 0x9cbcd8, 0xe8f4ff];
const AUR = [0x1c4a64, 0x2a6a78, 0x44928c, 0x78c0a4];
const ROCK = rampFrom([0x1a2c50, 0x2c4a76, 0x4a6e98, 0x86a8c4, 0xb4cede], 8);
const PINE = rampFrom([0x0b1626, 0x16304a, 0x2c5068], 6);
const CAP = rampFrom([0x4c6e92, 0x8cb0cc, 0xd0e4ee], 5);
const SNOW = rampFrom([0x0c1526, 0x122240, 0x1b3356, 0x2f5078, 0x5a82a6, 0x98bcd2], 14); // dark -> light
const LOG = rampFrom([0x1a1216, 0x4c3028, 0x8a5c40], 7);
const AMBER = [0x50424c, 0x7c5c50, 0xb08050, 0xe8ac60, 0xffd68c, 0xfff2c8];
const SMOKE = [0x2c4a70, 0x40628a, 0x5c80a2];
const lamp = hexToLinear(0xffb56a);
const o = { steps: 7, from: 0, to: 1, litClamp: 0.8, fill: [0.1, 0.13, 0.2] };

const PEAKS = [[-10, 40, 1.1], [34, 33, 1], [78, 44, 1.2], [112, 36, 1.05], [160, 41, 1.15], [204, 31, 0.95], [250, 40, 1.1]];
const FOOT = 70;
const groundY = (x) => FOOT + 3 * valueNoise(x / 40, 0.5, 3) - 4 * Math.max(0, (60 - x) / 60) - 3 * Math.max(0, (x - 190) / 50);

function conifer(L, x, foot, h, seed) {
  const tiers = Math.max(3, Math.round(h / 4.6)), wide = h * (0.22 + 0.08 * hash2(seed, 1, 3)), lean = (hash2(seed, 2, 3) - 0.5) * 2;
  for (let y = Math.round(foot - h); y <= foot; y++) for (let X = Math.floor(x - wide - 3); X <= x + wide + 3; X++) {
    const t = (y - (foot - h)) / h, f = (t * tiers) % 1, skirt = (0.35 + 0.65 * f) * (0.25 + 0.85 * t) * wide, side = X - x - lean * (1 - t);
    const rag = (hash2(X, y >> 1, seed) - 0.5) * 1.2;
    if (t < 0 || Math.abs(side) > Math.max(0.5, skirt + (t > 0.2 ? rag : 0))) continue;
    const snowy = f < 0.42 && hash2(X >> 1, y, seed + 9) > 0.18;         // snow lies on the top of each skirt
    L.put(X, y, snowy ? CAP[side > 0 ? 1 : 2] : PINE[(side > skirt * 0.3 ? 1 : 2) + (f > 0.8 ? -1 : 0)]);
  }
}

run({
  light: { key: { azimuth: 120, elevation: 40, behind: false, color: 0xbcd4f4, intensity: 0.7 }, fill: { near: 0.4, far: 0.5 }, haze: { color: 0x4c78a0, from: 0.1, to: 0.35 } },
  ramps: [SKY, STAR, AUR, ROCK, PINE, CAP, SNOW, LOG, AMBER, SMOKE, litRamp(LOG, lamp.map((c) => c * 2), o), litRamp(LOG, [0.6, 0.72, 1], o), litRamp(CAP, lamp.map((c) => c * 0.9), o)],
  lights: [{ x: 143, y: 79, radius: 40, color: 0xffb56a, intensity: 0.5 }, { x: 165, y: 79, radius: 36, color: 0xffb56a, intensity: 0.45 }],
  stages: (layer, z) => [
    { name: 'sky', paint(ctx) {
      const L = ctx.layers[layer('sky')];
      skyGradient(L, 0, 0, W, 76, SKY, { seam: 3, warp: 3, curve: 1.25, seed: 7 });
      starField(L, 0, 0, W, 40, STAR, { density: 42, bright: 0.1, emis: 0, seed: 15 });
      // aurora: two hanging ribbons, bright at the hem, in flat levels
      for (const [cy, amp, s, len] of [[25, 5, 5, 15], [32, 4, 9, 10]]) for (let x = 0; x < W; x++) {
        const hem = cy + amp * Math.sin(x / 31 + s) + 3 * Math.sin(x / 13 + s * 2), on = valueNoise(x / 26, s, 31);
        if (on < 0.4) continue;
        const l = len * (0.5 + 0.9 * valueNoise(x / 3.2, s, 33)) * Math.min(1, (on - 0.4) * 4);
        for (let k = 0; k < l; k++) {
          const v = (1 - k / l) * 3.2 * Math.min(1, 0.45 + on * 0.6), i = ditherStep(x, Math.round(hem) - k, Math.min(3, v), { width: 0.5 });
          if (v > 0.35) L.put(x, Math.round(hem) - k, AUR[Math.max(0, Math.min(2, i))]);
        }
      }
    } },
    { name: 'peaks', paint(ctx) {
      const L = ctx.layers[layer('far')];
      L.brush({ z: z('far'), occ: 0, mat: UNLIT });
      for (let x = 0; x < W; x++) {
        let top = 99, own = PEAKS[0];
        for (const p of PEAKS) { const y = p[1] + Math.abs(x - p[0]) * 0.62 * p[2] + 3 * valueNoise(x / 5, p[0], 5); if (y < top) { top = y; own = p; } }
        for (let y = Math.round(top); y < 78; y++) {
          const d = y - top, edge = own[0] + 5 * (valueNoise(y / 4, own[0], 8) - 0.5) * 2 + (y - own[1]) * 0.12, lit = x < edge;
          const line = own[1] + 13 + 8 * valueNoise(x / 4, own[0], 12), rib = valueNoise(x / 3 + y / 5, y / 7, 14);
          let s = lit ? (y < line || rib > 0.62 ? 6 : 4) : y < line - 3 || rib > 0.75 ? 3 : 2;
          if (d < 1 && lit) s = 7;
          L.put(x, y, mixHex(ROCK[s], SKY[6], Math.max(0, (y - 50) / 60)));
        }
      }
    } },
    { name: 'woods', paint(ctx) {
      const L = ctx.layers[layer('mid')];
      L.brush({ z: z('mid'), occ: 0, mat: UNLIT, ztest: false });
      for (let i = 0, x = -2; x < W + 4; i++) {
        const edge = Math.abs(x - 128) / 112, r = hash2(i, 5, 27), h = (8 + 22 * edge ** 1.3) * (0.65 + 0.55 * r);
        if (!(x > 92 && x < 116 && r < 0.6)) conifer(L, Math.round(x), Math.round(groundY(x) + 2 + r * 3), h, i + 70);
        x += 4 + hash2(i, 6, 18) * (4 + 4 * edge);
      }
      L.brush({ ztest: true });
    } },
    { name: 'snow', paint(ctx) {
      const L = ctx.layers[layer('play')], D = [...SNOW].reverse();
      L.brush({ z: 0.6, occ: 0, emis: 0, mat: UNLIT });
      softField(L, 0, 60, W, H - 60, D, { from: 1.6, to: 12.6, curve: 0.5, amp: 1.5, cell: [120, 20], seam: 2, warp: 8, seed: 5, mask: (x, y) => y >= groundY(x) });
      L.brush({ ztest: false });
      for (let x = 0; x < W; x++) L.put(x, Math.ceil(groundY(x)), SNOW[12]);
      streakField(L, 0, 120, W, H - 120, [SNOW[3], SNOW[4]], { gap: [10, 20], len: [12, 40], density: 0.1, seed: 22 });
      // window light on the snow, in flat steps with a broken edge
      for (const [cx, w] of [[143, 13], [165, 11]]) for (let y = 88; y < 112; y++) for (let x = cx - 26; x < cx + 26; x++) {
        const t = (y - 88) / 22, half = w * (0.5 + 0.75 * t), d = Math.abs(x - cx - 2 * t) / half + t * 0.75 + 0.25 * (valueNoise(x / 4, y / 1.6, 4) - 0.5);
        if (d < 1.15) L.put(x, y, AMBER[d < 0.42 ? 3 : d < 0.72 ? 2 : d < 0.95 ? 1 : 0]);
      }
      // a track of footprints from the door
      for (let i = 0; i < 15; i++) { const y = 91 + i * (2 + i * 0.22), x = 154 - i * 1.5 - i * i * 0.16 + (i % 2 ? 2 : -1); L.hline(Math.round(x), Math.round(x) + 1, Math.round(y), i < 7 ? SNOW[5] : SNOW[2]); }
      L.brush({ ztest: true, mat: {} });
    } },
    { name: 'cabin', paint(ctx) {
      const L = ctx.layers[layer('play')];
      const wall = (shape) => paintSurface(L, shape, formFlat(), { ramp: LOG, body: 3, occ: 0, wear: 0.2, pattern: (F) => (Math.floor(F.y ?? F.v) % 3 === 0 ? -2 : hash2(Math.floor((F.x ?? F.u) / 9), Math.floor((F.y ?? F.v) / 3), 5) > 0.7 ? 1 : 0) }, { z: 0.5 });
      wall(shapeRect(130, 70, 46, 18));
      wall(shapePoly([[130, 70], [153, 53], [176, 70]].flat()));
      for (const x of [129, 175]) paintSurface(L, shapeRect(x, 70, 3, 18), formRound({ of: 'cylinder', box: [x, 70, 3, 18] }), { ramp: LOG, body: 2, occ: 0 }, { z: 0.49 });
      L.brush({ z: 0.48, occ: 0, mat: UNLIT });
      // chimney and its smoke
      L.rect(166, 52, 5, 10, LOG[2]); L.rect(166, 52, 5, 1, CAP[2]); L.rect(165, 51, 7, 1, CAP[4]); L.vline(166, 53, 61, LOG[3]);
      for (let i = 0; i < 20; i++) { const r = 1 + i * 0.13, cx = 168 + i * 0.75 + 2 * Math.sin(i / 3.2); L.brush({ z: 0.55, occ: 0, mat: UNLIT }); for (let y = -2; y <= 2; y++) for (let x = -3; x <= 3; x++) if (x * x + y * y * 2 <= r * r && hash2(x + i, y, 6) > i * 0.032) L.put(Math.round(cx + x), Math.round(49 - i * 1.15 + y), SMOKE[i < 6 ? 2 : i < 13 ? 1 : 0]); }
      L.brush({ z: 0.47, occ: 0, mat: UNLIT });
      // the snow on the roof: a thick slab, its lower edge shaded
      for (let i = 0; i <= 29; i++) for (const s of [-1, 1]) {
        const x = 153 + s * i, y = Math.round(50 + i * 0.74), thick = 4 + (hash2(i, s + 2, 7) > 0.6 ? 1 : 0);
        for (let k = 0; k < thick; k++) L.put(x, y + k, k === 0 ? CAP[4] : k < thick - 2 ? CAP[s < 0 ? 3 : 2] : CAP[s < 0 ? 1 : 0]);
      }
      // door and windows
      L.rect(151, 76, 6, 12, LOG[0]); L.rect(152, 77, 4, 11, LOG[4]); L.vline(153, 77, 87, LOG[3]); L.put(155, 82, AMBER[4]);
      for (const [x, y, w, h] of [[138, 75, 9, 8], [161, 75, 9, 8], [150, 61, 6, 5]]) {
        L.brush({ z: 0.46, occ: 0, emis: 0, mat: UNLIT }); L.rect(x - 1, y - 1, w + 2, h + 2, LOG[1]); L.hline(x - 1, x + w, y + h, CAP[3]);
        L.brush({ z: 0.45, emis: 100, mat: UNLIT }); L.rect(x, y, w, h, AMBER[4]); L.rect(x + 1, y + 1, w - 2, (h >> 1) - 1, AMBER[5]);
        L.brush({ z: 0.44, emis: 0, mat: UNLIT }); L.vline(x + (w >> 1), y, y + h - 1, LOG[2]); L.hline(x, x + w - 1, y + (h >> 1), LOG[2]);
      }
      // a split-rail fence running off to the left
      L.brush({ z: 0.46, occ: 0, mat: UNLIT });
      for (let i = 0; i < 9; i++) {
        const x = 112 - i * 12, y = Math.round(90 + i * 0.7 + 2 * Math.sin(i * 1.3));
        L.rect(x, y - 8, 2, 9, LOG[2]); L.hline(x, x + 1, y - 9, CAP[4]);
        if (i < 8) for (let k = 0; k <= 11; k++) { const yy = Math.round(y + (0.7 + 2 * (Math.sin((i + 1) * 1.3) - Math.sin(i * 1.3))) * (k / 12)); L.put(x - k, yy - 6, LOG[3]); L.put(x - k, yy - 3, LOG[2]); if (hash2(k, i, 8) > 0.35) L.put(x - k, yy - 7, CAP[3]); }
      }
    } },
  ],
});
