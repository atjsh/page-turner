// Turn and scrub gestures for the assembly player. Test with pnpm -r test.
export function startsTurn(dx: number, dy: number) {
  return Math.hypot(dx, dy) >= 5;
}

// A tenth of a second per arrow. Native Page Up/Down, Home and End still work.
export function arrowStep(key: string) {
  if (key === 'ArrowRight' || key === 'ArrowUp') return 100;
  if (key === 'ArrowLeft' || key === 'ArrowDown') return -100;
  return 0;
}
