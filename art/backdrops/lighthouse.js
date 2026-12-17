// @ts-check
// A lighthouse on a rocky point after a violet sunset, one sail on the horizon.
import { run, W, H, UNLIT } from './common.js';
import { rampFrom, litRamp, hexToLinear, mixHex, skyGradient, starField, softField, streakField, shapeFn, shapeProfile, shapeRect, formRound, formRelief, formFacet,
  patternOf, paintSurface, hash2, valueNoise, Plate, cloudField, bakeReflection } from './engine/pixelcore.js';

const HZ = 66;
const SKY = rampFrom([0x1a1638, 0x33265c, 0x5c3c7e, 0x9c5888, 0xdc8a86, 0xf8c898], 11);
const CLOUD = rampFrom([0x3e2c60, 0x744878, 0xc87c8c, 0xf8c0a0], 6);
const STAR = [0x6c5c98, 0xb0a0cc, 0xf4e8f4];
const CAPE = rampFrom([0x2c2250, 0x4c3870, 0x6e4e84], 5);
const SEA = rampFrom([0x110f26, 0x1a1738, 0x2a2350, 0x46366e, 0x7c5484, 0xc08090], 15); // dark -> light
const ROCK = rampFrom([0x14101e, 0x342a44, 0x5e4c68, 0x8c7488], 8);
const TOWER = rampFrom([0x3c3450, 0x8c7c94, 0xd8c4c4, 0xf8ecdc], 8);
const BAND = rampFrom([0x2c1428, 0x7c2c3c, 0xc05048], 6);
const AMBER = [0x8c5c6c, 0xc88868, 0xf8c070, 0xffe4a0, 0xfff8dc];
const lamp = hexToLinear(0xffc880);
const o = { steps: 6, from: 0, to: 1, litClamp: 0.9, fill: [0.16, 0.13, 0.2] };
const key = [1.1, 0.72, 0.62];

run({
  light: { key: { azimuth: 165, elevation: 30, behind: false, color: 0xffb09a, intensity: 1 }, fill: { near: 0.42, far: 0.5 }, haze: { color: 0xa46a90, from: 0.1, to: 0.4 } },
  ramps: [SKY, CLOUD, STAR, CAPE, SEA, ROCK, TOWER, BAND, AMBER, litRamp(TOWER, key, o), litRamp(BAND, key, o), litRamp(ROCK, key, o), litRamp(ROCK, lamp.map((c) => c * 1.2), o)],
  lights: [{ x: 160, y: 35, radius: 34, color: 0xffc880, intensity: 0.4 }],
  stages: (layer, z) => [
    { name: 'sky', paint(ctx) {
      const L = ctx.layers[layer('sky')];
      skyGradient(L, 0, 0, W, HZ + 2, SKY, { seam: 3, warp: 2, curve: 1.15, glow: { x: 74, y: 68, r: 100, ry: 30, steps: 3 }, seed: 3 });
      starField(L, 0, 0, W, 26, STAR, { density: 40, bright: 0.1, emis: 0, seed: 4 });
      const P = new Plate(L.w, L.h);
      cloudField(P, { top: 30, bottom: 50, cover: 0.36, cell: [70, 7], tones: { shade: 1, body: 2, lit: 3, rim: 4 }, light: [-0.6, 1], belly: 1, seed: 12 });
      cloudField(P, { top: 48, bottom: 61, cover: 0.34, cell: [90, 4], tones: { shade: 2, body: 3, lit: 4, rim: 5 }, light: [-0.6, 1], belly: 1, seed: 27 });
      P.flush(L, [CLOUD[0], CLOUD[1], CLOUD[2], CLOUD[3], CLOUD[4]]);
      // the beam: one wedge that lifts the sky under it by a share, in two flat levels
      L.brush({ z: 1, ztest: false });
      for (let x = 0; x < 157; x++) for (let y = 0; y < HZ; y++) {
        const d = (157 - x), c = 35 - d * 0.1, half = 1 + d * 0.06, k = Math.abs(y - c) / half;
        if (k > 1) continue;
        const i = (y * L.w + x) * 4, under = (L.albedo[i] << 16) | (L.albedo[i + 1] << 8) | L.albedo[i + 2];
        L.put(x, y, mixHex(under, 0xffe4a0, (k < 0.5 ? 0.3 : 0.16) * Math.max(0.25, 1 - d / 170)));
      }
      L.brush({ ztest: true });
    } },
    { name: 'cape', paint(ctx) {
      const L = ctx.layers[layer('far')];
      L.brush({ z: z('far'), occ: 0, mat: UNLIT });
      for (let x = 0; x < W; x++) {
        const right = HZ - 2 - Math.max(0, (x - 176) / 64) ** 0.7 * 15 - 2.5 * valueNoise(x / 7, 2, 6) * (x > 176 ? 1 : 0);
        const left = HZ - 1 - Math.max(0, (40 - x) / 40) ** 0.8 * 7 - 1.5 * valueNoise(x / 6, 5, 6) * (x < 40 ? 1 : 0);
        const top = x > 176 ? right : x < 40 ? left : 99;
        for (let y = Math.round(top); y < HZ; y++) L.put(x, y, CAPE[y - top < 1 ? 3 : valueNoise(x / 6, y / 3, 8) > 0.6 ? 2 : 1]);
      }
    } },
    { name: 'sea', paint(ctx) {
      const L = ctx.layers[layer('play')], D = [...SEA].reverse();
      L.brush({ z: 0.6, occ: 0, emis: 0, mat: UNLIT });
      softField(L, 0, HZ, W, H - HZ, D, { from: 1.2, to: 13.4, curve: 0.42, amp: 0.8, cell: [120, 14], seam: 2, warp: 4, seed: 9 });
      L.brush({ ztest: false });
      L.hline(0, W - 1, HZ, SEA[8]);
      streakField(L, 0, HZ + 1, W, 62, [SEA[8], SEA[10], SEA[12]], { gap: [2, 7], len: [4, 18], density: 0.13, focus: { x: 74, w: 48, boost: 4 }, seed: 5 });
      streakField(L, 0, HZ + 1, 130, 40, [AMBER[0], AMBER[1]], { gap: [2, 6], len: [3, 9], density: 0.03, runs: 0.2, focus: { x: 74, w: 22, boost: 14 }, seed: 6 });
      streakField(L, 0, 130, W, H - 130, [SEA[3], SEA[4]], { gap: [9, 18], len: [14, 44], density: 0.13, seed: 19 });
      // a small sail on the horizon
      L.brush({ z: 0.59 });
      for (let k = 0; k < 9; k++) { L.hline(50 - (k >> 1), 50, HZ - 8 + k, TOWER[k < 6 ? 5 : 4]); if (k > 2) L.hline(52, 52 + ((k - 2) >> 1), HZ - 8 + k, TOWER[3]); }
      L.hline(45, 55, HZ + 2, BAND[2]); L.hline(46, 54, HZ + 3, BAND[1]); L.hline(47, 53, HZ + 5, SEA[12]); L.hline(48, 51, HZ + 7, SEA[11]);
      L.brush({ ztest: true, mat: {} });
    } },
    { name: 'point', paint(ctx) {
      const L = ctx.layers[layer('play')];
      // the rocky point: a low heap of cut stone rising to the right
      const top = (x) => 94 - 18 * Math.min(1, Math.max(0, (x - 116) / 34)) ** 0.8 + 5 * Math.max(0, (x - 196) / 44) - 3 * valueNoise(x / 7, 1, 4);
      const foot = (x) => 97 + 5 * valueNoise(x / 11, 3, 4) + 3 * Math.min(1, Math.max(0, (x - 116) / 40));
      const rock = shapeFn(114, 68, 126, 42, (x, y) => (y >= top(x) && y <= foot(x) ? 1 : 0));
      paintSurface(L, rock, formFacet(formRelief({ shape: rock, round: 6, bumps: [[0.06, 4], [0.16, 1.4]], seed: 5 }), { cell: 9, seed: 8, tilt: 0.5 }), { ramp: ROCK, body: 4, occ: 0, pattern: patternOf('cells', { cell: 8, seed: 3, cracks: 0.5 }) }, { z: 0.5 });
      // keeper's house and wall
      paintSurface(L, shapeRect(177, 66, 22, 12), formRound({ of: 'cylinder', box: [165, 66, 46, 12] }), { ramp: TOWER, body: 3, occ: 0, pattern: patternOf('courses', { cell: 3 }) }, { z: 0.48 });
      L.brush({ z: 0.47, occ: 0, mat: {} });
      for (let k = 0; k < 7; k++) L.hline(175 + k, 200 - k, 66 - k, BAND[k === 6 ? 3 : 2 + (k % 2)]);
      L.rect(190, 57, 3, 4, ROCK[3]);
      L.brush({ z: 0.46, emis: 100, mat: UNLIT }); L.rect(181, 70, 4, 4, AMBER[3]); L.rect(191, 70, 4, 4, AMBER[3]);
      // the tower: a taper, two red bands
      const half = (t) => 4.2 + 3.2 * t;
      const tower = shapeProfile(160, 41, 37, half, {});
      paintSurface(L, tower, formRound({ of: 'cylinder', box: [152, 41, 16, 37], light: [-1, -0.2] }), { ramp: TOWER, body: 5, occ: 0, pattern: patternOf('courses', { cell: 4, step: -1, relief: 1 }) }, { z: 0.46 });
      for (const [y, h] of [[48, 7], [62, 7]]) {
        const band = shapeFn(150, y, 22, h, (x, yy) => (Math.abs(x + 0.5 - 160.5) <= half((yy - 41) / 37) ? 1 : 0));
        paintSurface(L, band, formRound({ of: 'cylinder', box: [152, 41, 16, 37], light: [-1, -0.2] }), { ramp: BAND, body: 3, occ: 0 }, { z: 0.455 });
      }
      L.brush({ z: 0.44, occ: 0, emis: 0, mat: {} });
      L.rect(159, 71, 4, 7, ROCK[1]); L.rect(160, 58, 2, 3, ROCK[1]);                       // door, stair window
      L.hline(154, 167, 40, ROCK[5]); L.hline(155, 166, 41, ROCK[2]);                         // gallery
      for (let x = 154; x <= 167; x += 3) L.vline(x, 37, 39, ROCK[3]);
      L.hline(154, 167, 37, ROCK[4]);
      for (let k = 0; k < 5; k++) L.hline(160 - k, 161 + k, 27 + k, BAND[k < 2 ? 3 : 2]);     // cap
      L.vline(160, 24, 26, ROCK[4]);
      L.brush({ z: 0.43, emis: 120, mat: UNLIT }); L.rect(157, 32, 8, 7, AMBER[2]); L.rect(158, 33, 6, 5, AMBER[4]);
      L.brush({ z: 0.42, emis: 0, mat: {} }); L.vline(156, 32, 39, ROCK[2]); L.vline(165, 32, 39, ROCK[2]);
    } },
    { name: 'shoreline', paint(ctx) {
      const L = ctx.layers[layer('play')];
      L.brush({ z: 0.6, occ: 0, emis: 0, mat: UNLIT, ztest: true });
      // the point and the tower in the water, only over the sea's own px (nearer paint keeps its place)
      const foot = (x) => Math.round(97 + 5 * valueNoise(x / 11, 3, 4) + 3 * Math.min(1, Math.max(0, (x - 116) / 40)));
      for (let x = 114; x < W; x++) { const f = foot(x); for (let y = f + 1; y < f + 22; y++) { const t = (y - f) / 22; if (hash2(x >> 2, y, 3) > 0.25 + t * 0.7) L.put(x, y, SEA[Math.round(5 - 2 * t)]); } }
      for (let y = 104, i = 0; y < 150; i++) { const t = (y - 104) / 46, w = Math.round((7 - 3 * t) * (0.5 + hash2(i, 1, 6))), x = 160 + Math.round((hash2(i, 2, 6) - 0.5) * 8); L.hline(x - (w >> 1), x + (w >> 1), y, t < 0.3 ? AMBER[1] : t < 0.6 ? AMBER[0] : SEA[8]); y += 2 + Math.floor(t * 4 + hash2(i, 3, 6) * 2); }
      L.brush({ z: 0.41, mat: UNLIT });
      for (let x = 115; x < W; x++) if (hash2(x >> 2, 3, 12) > 0.35) L.put(x, foot(x) + (hash2(x >> 2, 4, 12) > 0.5 ? 1 : 0), SEA[hash2(x >> 1, 5, 12) > 0.5 ? 13 : 11]);
    } },
  ],
});
