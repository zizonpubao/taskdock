// @ts-check
// A rooftop over a city at night, a water tank and a cat on the parapet. Near-black, the closest to a dark calendar.
import { run, W, H, UNLIT } from './common.js';
import { rampFrom, litRamp, hexToLinear, skyGradient, starField, shapeRect, shapeFn, formRound, formFlat, patternOf, paintSurface, hash2, valueNoise } from './engine/pixelcore.js';

const SKY = rampFrom([0x0a0c18, 0x101428, 0x1c2040, 0x34305a, 0x5c4468], 9);
const STAR = [0x4a5078, 0x8088b0, 0xdce0f4];
const MOON = [0xcfc4b4, 0xe4dac4, 0xf4ecd4];
const FAR = rampFrom([0x1a1c38, 0x2a2a4c, 0x3c3860], 4);
const MID = rampFrom([0x0e1020, 0x181b32, 0x262a46], 5);
const PLANT = [0x182c34, 0x2c4a4c];
const WIN = [0x50486c, 0x8c6c58, 0xd8a058, 0xffd890, 0x6c88c0, 0xa8c4ec];
const BRICK = rampFrom([0x07080f, 0x0d0f19, 0x151826, 0x202436, 0x343a52], 9);
const WOOD = rampFrom([0x0e0c14, 0x2c2430, 0x54424c, 0x80645c], 7);
const AMBER = [0x4c3c44, 0x8c6048, 0xe0a058, 0xffd488, 0xfff0c4];
const CAT = [0x05060b, 0x2c3048];
const lamp = hexToLinear(0xffb868);
const o = { steps: 7, from: 0, to: 1, litClamp: 0.8, fill: [0.12, 0.13, 0.2] };
const ROOF = 92;                                              // top of the parapet

function tower(L, x0, w, top, foot, tone, seed, o2) {
  for (let y = top; y < foot; y++) for (let x = x0; x < x0 + w; x++) L.put(x, y, tone[x === x0 ? 2 : x > x0 + w - 3 ? 0 : 1]);
  L.hline(x0, x0 + w - 1, top, tone[3] ?? tone[2]);
  if (hash2(seed, 3, 5) > 0.5 && top < 80) { const a = x0 + 2 + Math.floor(hash2(seed, 4, 5) * (w - 6)); L.rect(a, top - 3, 4, 3, tone[1]); L.vline(a + 1, top - 7, top - 4, tone[1]); }
  const [cw, ch, share] = o2;
  for (let y = top + 3, r = 0; y < foot - 2; y += ch, r++) for (let x = x0 + 2, c = 0; x < x0 + w - 2; x += cw, c++) {
    const on = hash2(c + seed * 7, r, 41) < share * (0.5 + valueNoise(c / 2, r / 3, seed));
    if (!on) continue;
    const t = hash2(c, r + seed * 3, 43);
    L.put(x, y, WIN[t > 0.86 ? 4 : t > 0.5 ? 2 : t > 0.2 ? 1 : 0]); if (cw > 3) L.put(x + 1, y, WIN[t > 0.86 ? 4 : t > 0.5 ? 2 : 1]);
  }
}

run({
  light: { key: { azimuth: 60, elevation: 40, behind: false, color: 0xaab4e0, intensity: 0.9 }, fill: { near: 0.4, far: 0.45 }, haze: { color: 0x342e54, from: 0.05, to: 0.2 } },
  ramps: [SKY, STAR, MOON, FAR, MID, PLANT, WIN, BRICK, WOOD, AMBER, CAT, litRamp(WOOD, lamp.map((c) => c * 1.8), o), litRamp(BRICK, lamp.map((c) => c * 2.2), o), litRamp(WOOD, [0.5, 0.56, 0.8], o)],
  lights: [{ x: 120, y: 80, radius: 44, color: 0xffb868, intensity: 0.5 }],
  stages: (layer, z) => [
    { name: 'sky', paint(ctx) {
      const L = ctx.layers[layer('sky')];
      skyGradient(L, 0, 0, W, ROOF, SKY, { seam: 4, warp: 3, curve: 1.3, seed: 5 });
      starField(L, 0, 0, W, 44, STAR, { density: 26, bright: 0.1, emis: 0, seed: 8, mask: (x, y) => Math.hypot(x - 92, y - 71) > 20 });
      // a big low moon behind the cat, with three flat seas
      for (let y = -17; y <= 17; y++) for (let x = -17; x <= 17; x++) if (x * x + y * y <= 270) { const sea = valueNoise((x + 40) / 7, (y + 40) / 5, 23) > 0.62 || (x + 5) ** 2 + (y + 6) ** 2 < 14; L.put(92 + x, 71 + y, sea ? MOON[0] : x * x + y * y > 236 ? MOON[1] : MOON[2]); }
    } },
    { name: 'far city', paint(ctx) {
      const L = ctx.layers[layer('far')];
      L.brush({ z: z('far'), occ: 0, mat: UNLIT, ztest: false });
      for (let i = 0, x = -4; x < W; i++) { const w = 9 + Math.floor(hash2(i, 1, 51) * 12), top = Math.round(66 - 24 * hash2(i, 2, 51) * (0.5 + Math.abs(x - 100) / 160)); const low = x + w > 74 && x < 110; tower(L, x, w, low ? Math.max(top, 87) : top, 100, FAR, i + 5, [3, 3, 0.34]); x += w - 1; }
    } },
    { name: 'near city', paint(ctx) {
      const L = ctx.layers[layer('mid')];
      L.brush({ z: z('mid'), occ: 0, mat: UNLIT, ztest: false });
      for (let i = 0, x = -6; x < W; i++) { const w = 17 + Math.floor(hash2(i, 1, 61) * 14), e = Math.abs(x + w / 2 - 112) / 120, top = Math.round(80 - 34 * e * (0.6 + 0.6 * hash2(i, 2, 61))); if (x + w < 76 || x > 108) tower(L, x, w, top, 104, MID, i + 30, [4, 4, 0.42]); x += w + Math.floor(hash2(i, 4, 61) * 5); }
    } },
    { name: 'roof', paint(ctx) {
      const L = ctx.layers[layer('play')];
      // the wall under the parapet: very dark brick, darker to the foot, where the list is read
      L.brush({ z: 0.6, occ: 0, emis: 0, mat: UNLIT });
      for (let y = ROOF + 5; y < H; y++) for (let x = 0; x < W; x++) {
        const row = Math.floor(y / 5), off = row % 2 ? 5 : 0, joint = y % 5 === 0 || (x + off) % 11 === 0, t = Math.min(1, (y - ROOF - 5) / 120);
        const b = hash2(Math.floor((x + off) / 11), row, 9), patch = valueNoise(x / 30, y / 18, 12);
        const body = 4.4 - 2.4 * t ** 0.6 + (patch - 0.5) * 1.1 + (b > 0.86 ? 0.8 : b < 0.1 ? -0.6 : 0);
        L.put(x, y, BRICK[Math.max(0, Math.min(8, Math.round(body - (joint && patch > 0.3 ? 1 : 0))))]);
      }
      // the parapet cap, lit by the lamp
      paintSurface(L, shapeRect(0, ROOF, W, 5), formFlat(), { ramp: BRICK, body: 6, occ: 0, pattern: (F) => { const x = Math.floor(F.x ?? F.u), y = Math.floor(F.y ?? F.v); return (x % 22 === 0 ? -2 : 0) + (y === ROOF || y === 0 ? 1 : 0) + (y === ROOF + 4 || y === 4 ? -2 : 0); } }, { z: 0.5 });
      // the water tank on its legs
      L.brush({ z: 0.52, occ: 0, mat: {} });
      for (const x of [163, 174, 186, 197]) L.rect(x, 74, 2, 18, WOOD[2]);
      for (let k = 0; k <= 11; k++) { L.put(164 + k, 76 + k, WOOD[2]); L.put(175 - k, 76 + k, WOOD[2]); L.put(187 + k, 76 + k, WOOD[2]); L.put(198 - k, 76 + k, WOOD[2]); }
      L.rect(160, 72, 42, 2, WOOD[3]);
      paintSurface(L, shapeRect(162, 47, 38, 25), formRound({ of: 'cylinder', box: [162, 47, 38, 25], light: [-1, -0.3], bands: 5 }), { ramp: WOOD, body: 5, occ: 0, pattern: patternOf('boards', { along: 'v', cell: 4, seed: 4 }) }, { z: 0.5 });
      L.brush({ z: 0.49, occ: 0, mat: {} });
      for (const y of [52, 60, 68]) L.hline(162, 199, y, WOOD[1]);
      for (let k = 0; k < 9; k++) L.hline(181 - Math.round((k + 1) * 2.4), 181 + Math.round((k + 1) * 2.4), 38 + k, WOOD[k === 8 ? 2 : 4 + ((k >> 1) % 2)]);
      L.vline(181, 34, 37, WOOD[3]);
      // a lamp on a bent pipe, left of the tank
      L.vline(128, 74, 91, WOOD[3]); L.hline(121, 128, 73, WOOD[3]); L.hline(117, 123, 74, WOOD[4]); L.hline(116, 124, 75, WOOD[4]);
      L.brush({ z: 0.48, emis: 112, mat: UNLIT }); L.hline(118, 122, 76, AMBER[3]); L.hline(119, 121, 77, AMBER[4]);
      // the cat, its back to us, looking at the moon
      L.brush({ z: 0.45, emis: 0, mat: UNLIT });
      const cat = ['..#...#...', '..##.##...', '..#####...', '..#####...', '...###....', '..#####...', '.#######..', '.#######..', '.#######..', '.########.', '..#####..#', '.........#', '........##'];
      cat.forEach((r, y) => [...r].forEach((c, x) => { if (c === '#') L.put(88 + x, ROOF - 11 + y, CAT[0]); }));
      L.brush({ z: 0.44 });
      
      // two plant pots
      for (const [x, s] of [[40, 1], [54, 2]]) {
        L.brush({ z: 0.47, mat: {} }); L.rect(x, ROOF - 5, 7, 5, WOOD[4]); L.hline(x - 1, x + 7, ROOF - 6, WOOD[5]);
        L.brush({ z: 0.46, mat: UNLIT });
        for (let k = 0; k < 34; k++) { const a = hash2(k, s, 71) * Math.PI, r = 2 + hash2(k, s, 72) * (s === 1 ? 7 : 5), px = Math.round(x + 3 + Math.cos(a) * r * 0.8), py = Math.round(ROOF - 7 - Math.sin(a) * r); L.rect(px, py, 2, 1, hash2(k, s, 73) > 0.6 ? 0x2c4a4c : 0x182c34); }
      }
    } },
  ],
});
