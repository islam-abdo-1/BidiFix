// Build the Windows icon set from the rendered PNG logo.
// No external dependencies: PNG decode/encode and ICO packing use Node's zlib.
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const root = path.resolve(import.meta.dirname, "..");
const renders = path.join(root, "assets", "branding", "renders");
const outDir = path.join(root, "apps", "desktop", "src-tauri", "icons");

function decodePng(buffer) {
  const signature = "89504e470d0a1a0a";
  if (buffer.subarray(0, 8).toString("hex") !== signature) {
    throw new Error("not a PNG file");
  }

  let width = 0;
  let height = 0;
  let bitDepth = 0;
  let colorType = 0;
  let interlace = 0;
  const chunks = [];
  let offset = 8;

  while (offset < buffer.length) {
    const length = buffer.readUInt32BE(offset);
    const type = buffer.toString("ascii", offset + 4, offset + 8);
    const data = buffer.subarray(offset + 8, offset + 8 + length);

    if (type === "IHDR") {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
      interlace = data[12];
    } else if (type === "IDAT") {
      chunks.push(data);
    } else if (type === "IEND") {
      break;
    }

    offset += length + 12;
  }

  if (bitDepth !== 8 || interlace !== 0) {
    throw new Error(`unsupported PNG (depth ${bitDepth}, interlace ${interlace})`);
  }

  const channels = { 0: 1, 2: 3, 4: 2, 6: 4 }[colorType];
  if (!channels) {
    throw new Error(`unsupported PNG color type ${colorType}`);
  }

  const raw = zlib.inflateSync(Buffer.concat(chunks));
  const stride = width * channels;
  const pixels = Buffer.alloc(width * height * 4);
  let previous = Buffer.alloc(stride);
  let cursor = 0;

  for (let y = 0; y < height; y += 1) {
    const filter = raw[cursor];
    cursor += 1;
    const row = Buffer.from(raw.subarray(cursor, cursor + stride));
    cursor += stride;

    for (let x = 0; x < stride; x += 1) {
      const left = x >= channels ? row[x - channels] : 0;
      const up = previous[x];
      const upLeft = x >= channels ? previous[x - channels] : 0;
      let value = row[x];

      if (filter === 1) value = (value + left) & 0xff;
      else if (filter === 2) value = (value + up) & 0xff;
      else if (filter === 3) value = (value + ((left + up) >> 1)) & 0xff;
      else if (filter === 4) {
        const p = left + up - upLeft;
        const pa = Math.abs(p - left);
        const pb = Math.abs(p - up);
        const pc = Math.abs(p - upLeft);
        const predictor = pa <= pb && pa <= pc ? left : pb <= pc ? up : upLeft;
        value = (value + predictor) & 0xff;
      } else if (filter !== 0) {
        throw new Error(`unsupported PNG filter ${filter}`);
      }

      row[x] = value;
    }

    for (let x = 0; x < width; x += 1) {
      const source = x * channels;
      const target = (y * width + x) * 4;

      if (channels === 4) {
        pixels[target] = row[source];
        pixels[target + 1] = row[source + 1];
        pixels[target + 2] = row[source + 2];
        pixels[target + 3] = row[source + 3];
      } else if (channels === 3) {
        pixels[target] = row[source];
        pixels[target + 1] = row[source + 1];
        pixels[target + 2] = row[source + 2];
        pixels[target + 3] = 0xff;
      } else if (channels === 2) {
        pixels[target] = row[source];
        pixels[target + 1] = row[source];
        pixels[target + 2] = row[source];
        pixels[target + 3] = row[source + 1];
      } else {
        pixels[target] = row[source];
        pixels[target + 1] = row[source];
        pixels[target + 2] = row[source];
        pixels[target + 3] = 0xff;
      }
    }

    previous = row;
  }

  return { width, height, pixels };
}

function resize(image, size) {
  if (image.width === size && image.height === size) {
    return { width: size, height: size, pixels: Buffer.from(image.pixels) };
  }

  const out = Buffer.alloc(size * size * 4);
  const scale = image.width / size;

  const sample = (x, y) => {
    const sourceX = Math.min(image.width - 1, Math.max(0, x));
    const sourceY = Math.min(image.height - 1, Math.max(0, y));
    const index = (sourceY * image.width + sourceX) * 4;
    return [
      image.pixels[index],
      image.pixels[index + 1],
      image.pixels[index + 2],
      image.pixels[index + 3],
    ];
  };

  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const sourceX = (x + 0.5) * scale - 0.5;
      const sourceY = (y + 0.5) * scale - 0.5;
      const x0 = Math.floor(sourceX);
      const y0 = Math.floor(sourceY);
      const fx = sourceX - x0;
      const fy = sourceY - y0;

      const a = sample(x0, y0);
      const b = sample(x0 + 1, y0);
      const c = sample(x0, y0 + 1);
      const d = sample(x0 + 1, y0 + 1);

      const blend = (channel) => {
        const top = a[channel] * (1 - fx) + b[channel] * fx;
        const bottom = c[channel] * (1 - fx) + d[channel] * fx;
        return top * (1 - fy) + bottom * fy;
      };

      const alpha = blend(3);
      const target = (y * size + x) * 4;

      if (alpha > 0) {
        // Interpolate premultiplied colour so transparent edges stay clean.
        const premultiplied = (channel) => {
          const top = a[channel] * a[3] * (1 - fx) + b[channel] * b[3] * fx;
          const bottom = c[channel] * c[3] * (1 - fx) + d[channel] * d[3] * fx;
          return (top * (1 - fy) + bottom * fy) / 255;
        };
        out[target] = Math.round(premultiplied(0) / (alpha / 255));
        out[target + 1] = Math.round(premultiplied(1) / (alpha / 255));
        out[target + 2] = Math.round(premultiplied(2) / (alpha / 255));
      }

      out[target + 3] = Math.round(alpha);
    }
  }

  return { width: size, height: size, pixels: out };
}

function icoEntry(image) {
  const { width, height, pixels } = image;
  const header = Buffer.alloc(40);
  header.writeUInt32LE(40, 0);
  header.writeInt32LE(width, 4);
  header.writeInt32LE(height * 2, 8);
  header.writeUInt16LE(1, 12);
  header.writeUInt16LE(32, 14);
  header.writeUInt32LE(0, 16);
  header.writeUInt32LE(Math.ceil(width / 32) * 4 * height + width * height * 4, 20);

  const xor = Buffer.alloc(width * height * 4);
  const maskStride = Math.ceil(width / 32) * 4;
  const mask = Buffer.alloc(maskStride * height);
  let target = 0;

  for (let row = 0; row < height; row += 1) {
    const sourceY = height - 1 - row;
    for (let x = 0; x < width; x += 1) {
      const source = (sourceY * width + x) * 4;
      xor[target] = pixels[source + 2];
      xor[target + 1] = pixels[source + 1];
      xor[target + 2] = pixels[source];
      xor[target + 3] = pixels[source + 3];
      target += 4;

      if (pixels[source + 3] === 0) {
        mask[row * maskStride + (x >> 3)] |= 0x80 >> (x & 7);
      }
    }
  }

  return Buffer.concat([header, xor, mask]);
}

const crcTable = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32(buffer) {
  let crc = 0xffffffff;
  for (const byte of buffer) {
    crc = crcTable[(crc ^ byte) & 0xff] ^ (crc >>> 8);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const head = Buffer.alloc(8);
  head.writeUInt32BE(data.length, 0);
  head.write(type, 4, "ascii");
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([Buffer.from(type, "ascii"), data])), 0);
  return Buffer.concat([head, data, crc]);
}

function encodePng(image) {
  const { width, height, pixels } = image;
  const raw = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y += 1) {
    const rowStart = y * (width * 4 + 1);
    raw[rowStart] = 0;
    pixels.copy(raw, rowStart + 1, y * width * 4, (y + 1) * width * 4);
  }

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  return Buffer.concat([
    Buffer.from("89504e470d0a1a0a", "hex"),
    pngChunk("IHDR", ihdr),
    pngChunk("IDAT", zlib.deflateSync(raw, { level: 9 })),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);
}

function writeIco(file, images) {
  const datas = images.map(icoEntry);
  const header = Buffer.alloc(6 + images.length * 16);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(images.length, 4);

  let offset = header.length;
  images.forEach((image, index) => {
    const entry = 6 + index * 16;
    header[entry] = image.width === 256 ? 0 : image.width;
    header[entry + 1] = image.height === 256 ? 0 : image.height;
    header[entry + 2] = 0;
    header[entry + 3] = 0;
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(datas[index].length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += datas[index].length;
  });

  fs.writeFileSync(file, Buffer.concat([header, ...datas]));
}

fs.mkdirSync(outDir, { recursive: true });

const logo16 = decodePng(fs.readFileSync(path.join(renders, "logo-16.png")));
const logo32 = decodePng(fs.readFileSync(path.join(renders, "logo-32.png")));
const logo256 = decodePng(fs.readFileSync(path.join(renders, "logo-256.png")));
const logo48 = resize(logo256, 48);
const logo128 = resize(logo256, 128);
const logo300 = resize(logo256, 300);

const ico = path.join(outDir, "icon.ico");
writeIco(ico, [logo16, logo32, logo48, logo256]);
writeIco(path.join(renders, "favicon.ico"), [logo16, logo32, logo48]);

fs.writeFileSync(path.join(outDir, "32x32.png"), encodePng(logo32));
fs.writeFileSync(path.join(outDir, "128x128.png"), encodePng(logo128));
fs.writeFileSync(path.join(outDir, "icon.png"), encodePng(logo256));
fs.writeFileSync(path.join(renders, "logo-48.png"), encodePng(logo48));
fs.writeFileSync(path.join(renders, "logo-128.png"), encodePng(logo128));
fs.writeFileSync(path.join(renders, "logo-300.png"), encodePng(logo300));

console.log(`Wrote ${ico} (${fs.statSync(ico).size} bytes) and PNG sizes 32/128/256.`);
