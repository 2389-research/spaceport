// The kit's player, run outside a browser, to say what the ten modules sound
// like: `reference.json` beside this script is its output, and the Rust decoder
// is held to it.
//
// This is `reference/tracker.js` from the About kit with Web Audio removed.
// `playModule` there fills two `Float32Array`s of a `ctx.createBuffer`; here
// the same arithmetic fills two arrays this script allocates, in the same
// order, so the result is the numbers the browser would hold.
//
//   node crates/spaceport-sound/src/tracker/tests/reference.mjs > \
//     crates/spaceport-sound/src/tracker/tests/reference.json
//
// Only the kit can regenerate the modules, so this is run by hand when the
// scores or the player change, and never by a test.

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const MUSIC = new URL("../../../../../assets/about/music/", import.meta.url);
const RATE = 32000;
// The window each score is compared over, taken at this row of the song.
const WINDOW_ROW = 40;
const WINDOW_FRAMES = 64;

function playModule(bytes) {
  const word = (i) => bytes[i] * 256 + bytes[i + 1];
  const samples = new Int8Array(bytes.buffer, bytes.byteOffset, bytes.length);
  const length = bytes[950];
  const bpm = bytes[1087];
  const row = (RATE * 15) / bpm;
  const frames = Math.round(row * 64 * length);
  const left = new Float32Array(frames);
  const right = new Float32Array(frames);
  let start = 1084 + 1024 * (1 + Math.max(...bytes.slice(952, 952 + length)));
  const instruments = [null];
  for (let i = 20; i < 950; i += 30) {
    const size = word(i + 22) * 2;
    const repeat = word(i + 28) * 2;
    instruments.push({ start, size, repeat, vol: bytes[i + 25] });
    start += size;
  }
  for (let ch = 0; ch < 4; ch++) {
    let inst;
    let pos = 0;
    let step = 0;
    let vol = 0;
    let smooth = 0;
    const pan = [0.47, 0.53, 0.69, 0.31][ch];
    for (let r = 0; r < length * 64; r++) {
      const adr = 1084 + 1024 * bytes[952 + (r >> 6)] + 16 * (r % 64) + 4 * ch;
      const id = (bytes[adr] & 240) + (bytes[adr + 2] >> 4);
      const period = word(adr) & 4095;
      const effect = bytes[adr + 2] & 15;
      const param = bytes[adr + 3];
      if (id) {
        inst = instruments[id];
        vol = inst.vol;
      }
      if (period) {
        pos = 0;
        step = 3546895 / period / RATE;
      }
      if (effect === 12) vol = param;
      for (let tick = 0; tick < 6; tick++) {
        if (tick && effect === 10)
          vol = Math.max(0, Math.min(64, vol + (param >> 4) - (param & 15)));
        const stop = Math.round((r + (tick + 1) / 6) * row);
        for (let i = Math.round((r + tick / 6) * row); i < stop; i++) {
          if (inst && pos >= inst.size && inst.repeat > 2) pos %= inst.repeat;
          const amp =
            inst && pos < inst.size
              ? (samples[inst.start + (pos | 0)] * vol) / 8192
              : 0;
          smooth += 0.62 * (amp - smooth);
          left[i] += smooth * (1 - pan) * 0.76;
          right[i] += smooth * pan * 0.76;
          pos += step;
        }
      }
    }
  }
  // The mixed loop is kept as it stands: the headroom curve below is the only
  // step whose last bit is the platform's maths library, so the Rust test
  // compares against `mixed` sample for sample and against `level` after.
  const mixedLeft = Float32Array.from(left);
  const mixedRight = Float32Array.from(right);
  for (const channel of [left, right]) {
    for (let i = 0; i < channel.length; i++) {
      channel[i] = Math.tanh(channel[i] * 1.45) * 0.9;
    }
    for (let j = 0; j < 128; j++) {
      channel[j] *= j / 128;
      channel[channel.length - 1 - j] *= j / 128;
    }
  }
  return { frames, row, mixedLeft, mixedRight, left, right };
}

function bits(samples, from, count) {
  const view = new DataView(samples.buffer, samples.byteOffset);
  const out = [];
  for (let i = from; i < from + count; i++) {
    out.push("0x" + view.getUint32(i * 4, true).toString(16).padStart(8, "0"));
  }
  return out;
}

function level(samples) {
  let peak = 0;
  let sum = 0;
  for (const sample of samples) {
    peak = Math.max(peak, Math.abs(sample));
    sum += sample * sample;
  }
  return { peak, rms: Math.sqrt(sum / samples.length) };
}

const scores = [];
for (const file of readdirSync(MUSIC)
  .filter((name) => name.endsWith(".mod"))
  .sort()) {
  const bytes = readFileSync(new URL(file, MUSIC));
  const title = bytes
    .subarray(0, 20)
    .toString("latin1")
    .replace(/\0.*$/s, "");
  const played = playModule(bytes);
  const offset = Math.round(played.row * WINDOW_ROW);
  const window = bits(played.mixedLeft, offset, WINDOW_FRAMES);
  if (window.every((sample) => sample === "0x00000000")) {
    throw new Error(`${file} is silent at row ${WINDOW_ROW}`);
  }
  const left = level(played.left);
  const right = level(played.right);
  scores.push({
    module: file,
    title,
    frames: played.frames,
    window: offset,
    window_frames: WINDOW_FRAMES,
    mixed_left: window,
    mixed_right: bits(played.mixedRight, offset, WINDOW_FRAMES),
    level: {
      peak_left: left.peak,
      peak_right: right.peak,
      rms_left: left.rms,
      rms_right: right.rms,
    },
  });
}

process.stdout.write(JSON.stringify({ rate: RATE, scores }, null, 1) + "\n");
