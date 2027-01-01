// Placement shared by the interactive explorer and the guide. Test with pnpm -r test.
import { MathUtils, Quaternion, Vector3 } from 'three';

// Millimetres and degrees as in the STL files: +x right, +y to the rear, +z to the keys.
export type Point = [number, number, number];
/** Place on the sequence, turn around the axis through the pivot, then a shift. */
export type Key = [at: number, turn: number, ...shift: Point];
/** Without a pivot a part turns around its own middle. Before all this comes what it does in the part that holds it, as seen from
 * its own origin and axes. */
export type Track = { pivot?: Point; axis?: Point; keys: Key[]; own?: Track };
export function between<T extends [number, ...number[]]>(rows: T[], at: number, ease = (t: number) => t): number[] {
  const next = rows.findIndex(row => row[0] > at);
  if (next < 0) return rows[rows.length - 1].slice(1);
  if (next === 0) return rows[0].slice(1);
  const [a, b] = [rows[next - 1], rows[next]];
  const t = ease((at - a[0]) / (b[0] - a[0]));
  return a.slice(1).map((value, i) => MathUtils.lerp(value, b[i + 1], t));
}

export const smooth = (t: number) => t * t * (3 - 2 * t);

/** STL millimetres to the model's metres with y up. */
export const place = ([x, y, z]: number[]) => new Vector3(x, z, -y).multiplyScalar(0.001);

/** Where a part that rests at a place stands on the sequence. */
export function pose({ pivot, axis = [0, 0, 1], keys, own }: Track, rest: { position: Vector3; quaternion: Quaternion; middle: Vector3 }, at: number): { position: Vector3; quaternion: Quaternion } {
  if (own) {
    const { position, quaternion } = pose(own, { position: new Vector3(), quaternion: new Quaternion(), middle: new Vector3() }, at);
    position.applyQuaternion(rest.quaternion).add(rest.position);
    return pose({ pivot, axis, keys }, { position, quaternion: quaternion.premultiply(rest.quaternion), middle: rest.middle }, at);
  }
  const [turn, ...shift] = between(keys, at);
  const quaternion = new Quaternion().setFromAxisAngle(place(axis).normalize(), MathUtils.degToRad(turn));
  const centre = pivot ? place(pivot) : rest.middle;
  const position = rest.position.clone().sub(centre).applyQuaternion(quaternion).add(centre).add(place(shift));
  return { position, quaternion: quaternion.multiply(rest.quaternion) };
}
