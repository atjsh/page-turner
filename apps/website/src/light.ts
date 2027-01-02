import { Vector3 } from 'three';

// The light and the film of the still pictures, for the 3D model that takes their place.

type Triple = number[];
/** Camera and lamps of a still picture, as photo.py writes them into media/stills.json: mm, x to the right, y to the rear, z up. */
export type Still = {
  /** Placement of a closed Split Keyboard, about the two inner rear corners in mm, and how far from the middle between them the
   * shadow on the desk has all its width. */
  split?: { angle: number; left: number[]; right: number[]; apart: number; shift: number; clear: number };
  /** Width of the picture at the model, the height that it looks at, degrees above the desk, and from the rear if not from the front. */
  width: number; middle: number; elevation: number; angle?: number;
  /** Height of the desk, and how far the shadow on it goes. */
  desk: number; contact: number;
  sky: number;
  lamps: { name: string; round: boolean; light: number; middle: Triple; across: Triple; up: Triple }[];
};

/** The paper on the desk: how much light it gives back beside the product, which keeps some away from it, and how bright it is in
 * the picture. */
const PAPER = 0.45;
export const WHITE = 5.58;

const [TOP, BEND, HALF] = [1.0317, 0.8966, 0.2689];
/** How bright a still picture shows a light, from 0 to 1 in sRGB: Blender's AgX with medium high contrast, within 0.015. */
export const print = (light: number) => TOP * light ** BEND / (light ** BEND + HALF);
/** The page shows the pictures a little lighter, so that their paper vanishes, and the 3D model in the same way. */
export const LIFT = 1.08;
export const film = (light: number) => Math.min(1, LIFT * print(light));
export const filmShader = `vec3 CustomToneMapping( vec3 color ) {
  color *= toneMappingExposure;
  float light = max( dot( color, vec3( 0.2126, 0.7152, 0.0722 ) ), 1e-5 );
  float bent = pow( light, ${BEND} );
  float shown = min( 1.0, ${LIFT * TOP} * bent / ( bent + ${HALF} ) );
  // Bright colours fade towards white.
  return mix( color / light, vec3( 1.0 ), pow( shown, 4.0 ) ) * pow( ( shown + 0.055 ) / 1.055, 2.4 );
}`;

/** How dark the paper is where so much of the light around reaches it, as black ink on nothing. */
export const ink = (open: number) => Math.max(0, 1 - film(WHITE * (0.966 * open ** 2.45 + 0.034)));

/** How much of its width the shadow on the desk has at so many metres to the right: less and less towards the middle between two
 * halves. photo.py does the same for the still pictures. */
export const share = ({ split }: Pick<Still, 'split'>, x: number) =>
  split ? Math.min(1, ((1000 * x - (split.left[0] + split.right[0]) / 2) / split.clear) ** 2) : 1;

/** The rays of each lamp: from where they come to the middle, and how much light. */
export function* rays({ lamps }: Still) {
  const COUNT = 12;
  for (const { name, round, light, ...lamp } of lamps) {
    const [middle, across, up] = [lamp.middle, lamp.across, lamp.up].map(([x, y, z]) => new Vector3(x, z, -y));
    const face = new Vector3().crossVectors(across, up).multiplyScalar(4 / COUNT ** 2);
    for (let i = 0; i < COUNT ** 2; i++) {
      const [a, b] = [i % COUNT, Math.floor(i / COUNT)].map(n => (2 * n + 1) / COUNT - 1);
      if (round && a * a + b * b > 1) continue;
      const from = middle.clone().addScaledVector(across, a).addScaledVector(up, b);
      yield { name, from, light: light * Math.abs(face.dot(from)) / from.length() ** 3 };
    }
  }
}

/** What the paper gives back of all this light. */
export function bounce(still: Still) {
  let light = Math.PI * still.sky;
  for (const { from, light: more } of rays(still)) light += more * from.normalize().y;
  return PAPER * light / Math.PI;
}
