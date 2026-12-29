// When the 3D viewer computes and draws its next picture: with every frame of the browser, and in Safari twice as often.
//
// Safari gives a page 60 frames a second, also on a screen of 120 Hz. It shows an offscreen canvas without waiting for
// the next of them, so one more picture fits halfway. See https://rida.dev/blog/bypassing-ios-safari-60-fps-limit
export const rapid = navigator.vendor.startsWith('Apple') && offscreen();
const HALF = 1000 / 120;

/** Whether WebGL 2 works on an offscreen canvas. The first versions of Safari that have one cannot do it. */
function offscreen() {
  const gl = 'OffscreenCanvas' in window && new OffscreenCanvas(1, 1).getContext('webgl2');
  if (gl) gl.getExtension('WEBGL_lose_context')?.loseContext();
  return Boolean(gl);
}

const waiting = new Map<number, FrameRequestCallback>();
let picture: (() => void) | undefined;
let last = 0;
let asked = false;
let before = 0;
let pace = 1000 / 60;
let between = 0;

function run(time: number) {
  const now = [...waiting.values()];
  waiting.clear();
  for (const callback of now) callback(time);
  // Drawn last, so that every movement is already in this picture.
  const drawn = picture;
  picture = undefined;
  drawn?.();
}

function frame(time: number) {
  asked = false;
  // One that comes too late is left out.
  clearTimeout(between);
  // The usual time between two frames. Single ones come early or late, and after a rest there is none before.
  if (time - before < 100) pace += (time - before - pace) / 8;
  before = time;
  run(time);
  if (!waiting.size) return;
  ask();
  // Only between frames of 60 Hz: a phone that saves power has 30, and other settings of Safari give 120.
  if (rapid && pace > 12 && pace < 24) between = window.setTimeout(() => run(time + HALF), Math.max(0, HALF - (performance.now() - time)));
}

function ask() {
  if (!asked) requestAnimationFrame(frame);
  asked = true;
}

/** Like requestAnimationFrame. */
export function request(callback: FrameRequestCallback) {
  waiting.set(++last, callback);
  ask();
  return last;
}
export const cancel = (id: number) => { waiting.delete(id); };

/** Draw once at the end of this frame, or of the next one. */
export function paint(callback: () => void) {
  picture = callback;
  ask();
}
