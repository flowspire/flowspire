// Regenerate the bundled, original Flowspire welcome artwork with Node.js.
// The runtime only loads the resulting PNG. No generation runs in the app.
import { deflateSync } from 'node:zlib';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const width = 1600;
const height = 1000;
const pixels = new Float32Array(width * height * 3);

function hash(x, y) {
  let n = Math.imul(x, 374761393) + Math.imul(y, 668265263);
  n = Math.imul(n ^ (n >>> 13), 1274126177);
  return ((n ^ (n >>> 16)) >>> 0) / 4294967295;
}

function gaussian(x) {
  return Math.exp(-x * x);
}

function curve(t, a, b, c, d) {
  const u = 1 - t;
  return u ** 3 * a + 3 * u ** 2 * t * b + 3 * u * t ** 2 * c + t ** 3 * d;
}

for (let py = 0; py < height; py++) {
  const y = py / (height - 1);
  const edges = [curve(y, 0.25, 0.49, 0.02, 0.0),
    curve(y, 0.58, 1.00, 0.29, 0.30), curve(y, 1.01, 1.08, 0.65, 0.67)];
  for (let px = 0; px < width; px++) {
    const x = px / (width - 1);
    let rim = 0, glow = 0, wash = 0;
    for (let k = 0; k < edges.length; k++) {
      const d = x - edges[k];
      const strength = 0.72 + 0.28 * Math.sin(Math.PI * (y + k * 0.19)) ** 2;
      rim += gaussian(d / 0.00125) * strength;
      glow += gaussian(d / 0.012) * strength;
      // Broad satin shading falls away from each illuminated edge.
      wash += (d < 0 ? Math.exp(d / 0.18) : Math.exp(-d / 0.008)) * strength;
    }
    const grain = (hash(px + 614, py - 91) - 0.5) * 1.8;
    const i = (py * width + px) * 3;
    pixels[i] = 15 + 32 * wash + 16 * glow + 64 * rim + grain;
    pixels[i + 1] = 12 + 22 * wash + 7 * glow + 35 * rim + grain;
    pixels[i + 2] = 25 + 54 * wash + 30 * glow + 112 * rim + grain;
  }
}

const scanlines = Buffer.alloc((width * 3 + 1) * height);
for (let y = 0; y < height; y++) {
  const row = y * (width * 3 + 1);
  for (let x = 0; x < width * 3; x++) {
    scanlines[row + 1 + x] = Math.max(0, Math.min(255, Math.round(pixels[y * width * 3 + x])));
  }
}

function crc32(data) {
  let crc = 0xffffffff;
  for (const byte of data) {
    crc ^= byte;
    for (let j = 0; j < 8; j++) crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1));
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const name = Buffer.from(type);
  const body = Buffer.concat([name, data]);
  const length = Buffer.alloc(4);
  const checksum = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  checksum.writeUInt32BE(crc32(body));
  return Buffer.concat([length, body, checksum]);
}

const header = Buffer.alloc(13);
header.writeUInt32BE(width, 0);
header.writeUInt32BE(height, 4);
header[8] = 8;
header[9] = 2;
const png = Buffer.concat([
  Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
  chunk('IHDR', header),
  chunk('IDAT', deflateSync(scanlines, { level: 9 })),
  chunk('IEND', Buffer.alloc(0)),
]);
writeFileSync(fileURLToPath(new URL('../assets/welcome-cosmos.png', import.meta.url)), png);
