// When the 3D viewer computes and draws its next picture: with every frame of the browser.
//
// Trial for Safari, which gives a page 60 frames a second on a screen of 120 Hz. With "?fps=120" in the address the
// canvas is drawn offscreen, which Safari shows without waiting for its next frame, and there is one more picture
// halfway between two frames. "?fps" alone counts the pictures of the usual way. See https://rida.dev/blog/bypassing-ios-safari-60-fps-limit
const trial = new URLSearchParams(location.search).get('fps');
export const rapid = trial === '120' && 'transferControlToOffscreen' in HTMLCanvasElement.prototype;
const HALF = 1000 / 120;

const waiting = new Map<number, FrameRequestCallback>();
let picture: (() => void) | undefined;
let last = 0;
let asked = false;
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
  run(time);
  if (!waiting.size) return;
  ask();
  if (rapid) between = window.setTimeout(() => run(time + HALF), Math.max(0, HALF - (performance.now() - time)));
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

/** For the trial: how many pictures a second the last movement had, and the longest time without a new one. */
export const count = trial === null ? undefined : (() => {
  const box = document.createElement('p');
  box.style.cssText = 'position:absolute;top:0;left:1rem;margin:0.75rem 0;color:black;font-variant-numeric:tabular-nums';
  const text = document.createElement('span');
  box.append(...['', '120'].map(way => {
    const link = document.createElement(way === trial ? 'b' : 'a');
    link.textContent = way || '60';
    if (link instanceof HTMLAnchorElement) link.href = way ? '?fps=120' : '?fps';
    link.style.marginRight = '0.75rem';
    return link;
  }));
  box.append(text);
  document.querySelector('.stage')!.append(box);
  let times: number[] = [];
  return () => {
    const now = performance.now();
    if (now - (times.at(-1) ?? 0) > 100) times = [];
    times.push(now);
    const gaps = times.slice(1).map((time, i) => time - times[i]);
    if (gaps.length > 5) text.textContent = `${Math.round(1000 * gaps.length / (now - times[0]))} fps, ${Math.round(Math.max(...gaps))} ms`;
  };
})();
