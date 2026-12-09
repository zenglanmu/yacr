'use strict';

/*
 * Minimal PNG decoder for the native `cad_capture_full` evidence image.
 *
 * Only what the capture path emits is supported: 8-bit, non-interlaced, RGB or
 * RGBA (the Rust compositor writes RGBA). This is image decoding, not a system
 * screenshot tool.
 */

const zlib = require('node:zlib');

const SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

function paeth(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  return pb <= pc ? b : c;
}

function decodePng(buffer) {
  if (!buffer.subarray(0, 8).equals(SIGNATURE)) throw new Error('not a PNG');
  let offset = 8;
  let header = null;
  const idat = [];
  while (offset + 8 <= buffer.length) {
    const length = buffer.readUInt32BE(offset);
    const type = buffer.toString('ascii', offset + 4, offset + 8);
    const data = buffer.subarray(offset + 8, offset + 8 + length);
    offset += 12 + length;
    if (type === 'IHDR') {
      header = {
        width: data.readUInt32BE(0),
        height: data.readUInt32BE(4),
        bitDepth: data[8],
        colorType: data[9],
        compression: data[10],
        filter: data[11],
        interlace: data[12],
      };
    } else if (type === 'IDAT') {
      idat.push(data);
    } else if (type === 'IEND') {
      break;
    }
  }
  if (header === null) throw new Error('PNG has no IHDR');
  if (header.bitDepth !== 8 || header.interlace !== 0 || header.compression !== 0 || header.filter !== 0) {
    throw new Error(`unsupported PNG format: ${JSON.stringify(header)}`);
  }
  const channels = { 0: 1, 2: 3, 4: 2, 6: 4 }[header.colorType];
  if (!channels) throw new Error(`unsupported PNG colour type ${header.colorType}`);
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const stride = header.width * channels;
  const out = Buffer.alloc(stride * header.height);
  let source = 0;
  for (let y = 0; y < header.height; y += 1) {
    const filter = raw[source];
    source += 1;
    const row = y * stride;
    const previous = (y - 1) * stride;
    for (let x = 0; x < stride; x += 1) {
      const value = raw[source + x];
      const left = x >= channels ? out[row + x - channels] : 0;
      const up = y > 0 ? out[previous + x] : 0;
      const upLeft = y > 0 && x >= channels ? out[previous + x - channels] : 0;
      let restored;
      switch (filter) {
        case 0: restored = value; break;
        case 1: restored = value + left; break;
        case 2: restored = value + up; break;
        case 3: restored = value + Math.floor((left + up) / 2); break;
        case 4: restored = value + paeth(left, up, upLeft); break;
        default: throw new Error(`unsupported PNG filter ${filter} on row ${y}`);
      }
      out[row + x] = restored & 0xff;
    }
    source += stride;
  }
  return { width: header.width, height: header.height, channels, data: out };
}

module.exports = { decodePng };
