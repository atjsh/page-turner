// Tell what lies around the part in hand from the openings in it, as the drawings do. Run pnpm --filter @things/assembly-guide test.

let next = new Int32Array();

/** From the red of RGBA samples, how much of each the part covers: 255 around it with a rim of one sample, 0 elsewhere. */
export function around(hand: Uint8Array, width: number, out: Uint8Array) {
  const size = out.length, last = width - 1, end = size - width;
  if (next.length < size) next = new Int32Array(size);
  let count = 0;
  out.fill(0);
  // Runs for each frame that plays, so without any list of its own.
  function visit(i: number) {
    if (out[i]) return;
    out[i] = 255;
    // Gaps narrower than a sample stay open, or parts side by side would close round one.
    if (hand[4 * i] < 200) next[count++] = i;
  }
  for (let x = 0; x < width; x++) { visit(x); visit(end + x); }
  for (let i = 0; i < size; i += width) { visit(i); visit(i + last); }
  while (count) {
    const i = next[--count], x = i % width;
    if (x > 0) visit(i - 1);
    if (x < last) visit(i + 1);
    if (i >= width) visit(i - width);
    if (i < end) visit(i + width);
  }
}
