import type { Key, Point, Product, Track, View } from '../sequence';

const OFF = 1.7; // travel of the power slider
const PITCH = 0.35; // M1.6 thread

// The base moves a little to the front, turns on its two hooks on the right, then leaves them.
// Checked against the case by calculation.
const base: Key[] = [
  [0, 0, 0, 0, 0], [0.16, 0, 0, -1.2, 0], [0.19, 0, 0.35, -1.2, 0], [0.26, 3, 0.35, -1.2, -0.05],
  [0.33, 6, 0.35, -1.2, -0.08], [0.4, 9, 0.35, -1.2, -0.11], [0.46, 12, 0.25, -1.2, -0.13], [0.53, 16, 0.13, -1.2, -0.14],
  [0.6, 20, 0, -1.2, -0.14], [0.68, 30, -0.07, -1.2, -0.05], [0.74, 37, -0.12, -1.2, 0], [0.83, 37, -2.92, -1.2, -2.11],
  [1, 37, -2.92, -1.2, -14],
].map(([at, ...rest]) => [2.2 + at * 0.8, ...rest] as Key);

// The soldered board tips out past the USB opening, then hangs level below the frame.
const tip = { pivot: [0, 19.7, -1.6] as Point, axis: [1, 0, 0] as Point };
const board: Key[] = [
  [4.3, 0, 0, 0, 0], [4.35, 12, 0, -1.35, -0.3], [4.4, 17, 0, -3.3, -0.75], [4.47, 31, 0, -4.65, -1.65],
  [4.48, 31, 0, -4.95, -1.8], [4.53, 31, 0, -5.4, -4.2], [4.63, 31, 0, -5.4, -11.2], [4.76, 0, 0, 0, -18],
];
const switches: Track = { keys: [[4.08, 0, 0, 0, 0], [4.35, 0, 0, 0, 9]] };
const caps: Track = { keys: [[4, 0, 0, 0, 0], [4.35, 0, 0, 0, 19]] };

const tracks: Record<string, Track> = {
  'Left keycap': caps,
  'Right keycap': caps,
  'Left switch': switches,
  'Right switch': switches,
  Frame: { keys: [[0, 0, 0, 0, 0]] },
  // Its thumb sits in the opening of the frame, so it leaves inwards first.
  Slider: {
    keys: [
      [0.55, 0, 0, 0, 0], [1, 0, -OFF, 0, 0], [4.76, 0, -OFF, 0, 0],
      [4.82, 0, -OFF, -4.5, 0], [4.89, 0, -OFF, -4.5, -7], [5, 0, -OFF - 18, -4.5, -7],
    ],
  },
  Board: { ...tip, keys: board },
  // The switch lever has 0.2 mm of play in the slider and leaves with the board.
  'Switch lever': { ...tip, keys: [[0.6, 0, 0, 0, 0], ...[[1, 0, 0, 0, 0] as Key, ...board].map(([at, turn, x, y, z]) => [at, turn, x - 1.5, y, z] as Key)] },
  // Straight down until it is clear of the frame, then tipped to show its + side.
  CR2032: {
    pivot: [-7, -9.64, -6.35], axis: [0, 1, 0],
    keys: [[3.25, 0, 0, 0, 0], [3.65, 0, 0, 0, -7], [4, 20, -5, 0, -13], [4.05, 20, -5, 0, -13], [4.4, 0, 0, 0, -36], [4.65, 0, 0, 0, -36], [4.85, 0, 0, 0, -27]],
  },
  Base: { pivot: [20.6, 0, -6.65], axis: [0, -1, 0], keys: [...base, [3.25, 37, -2.92, -1.2, -16], [4, 37, -2.92, -1.2, -16], [4.35, 0, 0, 0, -39]] },
  // Anticlockwise until the thread leaves the nut, then straight out.
  'Rear screw': {
    pivot: [-1.6, 0, -6.75], axis: [0, 1, 0],
    keys: [[1.45, 0, 0, 0, 0], [1.8, 360 * 2.1 / PITCH, 0, 2.1, 0], [2, 360 * 2.4 / PITCH, 0, 11, 0], [4, 360 * 2.4 / PITCH, 0, 11, 0], [4.35, 360 * 2.4 / PITCH, 0, 9, -39]],
  },
};

// Camera: place, degrees from the USB side (180 is the front), degrees above the desk, radius in view,
// point in view. It stays on the front side and goes round to the back only for the screw.
const views: View[] = [
  [0, -180, 14, 27.5, 0, 0, 0.35],
  [0.4, -152, 14, 9.5, -10.4, 16.5, -7.2],
  [1, -152, 14, 9.5, -10.4, 16.5, -7.2],
  [1.5, -35, 12, 27, -2, 6, -3],
  [2.05, -35, 12, 30, -2, 8, -3],
  [2.5, -120, -4, 36, 0, 0, -7],
  [2.75, -154, -9, 40, -1, 0, -13],
  [3, -154, -20, 42, -1, 0, -15],
  [4, -154, -20, 42, -1, 0, -15],
  [4.3, -152, 5, 51, 0, 0, -10],
  [4.7, -150, 15, 52, 0, 0, -10],
];

const order = [['Slider'], ['Rear screw'], ['Base'], ['CR2032']];
const LAST = 5;

const product: Product = {
  slug: 'page-turner',
  name: ['페이지 터너', 'Page Turner'],
  line: '전자책 리더기용 두 키 키보드',
  description: '전자책 리더기용 두 키 키보드. 왼쪽과 오른쪽 방향키로 페이지를 넘깁니다. A two-key keyboard for e-readers with Bluetooth LE and optional USB-C.',
  picture: '앞에서 본 흰색 페이지 터너와 키 두 개',
  usage: [
    '왼쪽·오른쪽 화살표 키로 키캡을 누릅니다. Shift와 함께 누르면 돌아가고, 위·아래 화살표로 기울이고, +, −로 확대·축소합니다.',
    'Left and right arrows press the keycaps. With Shift they turn the model. Up and down tilt it, + and − zoom.',
  ],
  specs: [{
    photo: ['white', '앞에서 본 흰색 페이지 터너와 키 두 개'],
    rows: [
      ['크기', 'Size', '44 × 42.5 × 22.9 mm'],
      ['무게', 'Weight', '약 33 g'],
      ['연결', 'Connection', 'Bluetooth LE · USB-C'],
      ['배터리', 'Battery', 'CR2032'],
      ['케이스', 'Case', '흰색 나일론', 'White nylon'],
      ['스위치', 'Switches', 'Kailh Islet'],
    ],
  }],
  back: ['back', '뒤에서 본 페이지 터너. 왼쪽부터 USB-C, 나사, 전원 슬라이더'],
  viewer: {
    steps: [
      '닫힘 · Closed', '전원 끄기 · Power off', '나사 풀기 · Undo the screw',
      '바닥판 열기 · Open the base', '배터리 꺼내기 · Take out the battery', '모두 펼치기 · Spread apart',
    ],
    details: {
      'Left keycap': ['왼쪽 키캡 · Left keycap', ''],
      'Right keycap': ['오른쪽 키캡 · Right keycap', ''],
      'Left switch': ['왼쪽 스위치 · Left switch', 'Kailh Islet 키 key'],
      'Right switch': ['오른쪽 스위치 · Right switch', 'Kailh Islet 키 key'],
      Frame: ['프레임 · Frame', '케이스 case 나일론 nylon'],
      Slider: ['전원 슬라이더 · Power slider', 'on off 잠금 lock'],
      Board: ['기판 · Board', 'XIAO nRF52840 PCB USB-C 블루투스 Bluetooth 배터리 홀더 battery holder 전원 스위치 power switch'],
      CR2032: ['배터리 · Battery', 'CR2032 전지 coin cell'],
      Base: ['바닥판 · Base', '케이스 case 받침 feet 고무 rubber 너트 nut 걸쇠 hook'],
      'Rear screw': ['뒤 나사 · Rear screw', 'M1.6'],
    },
    // The lever of the power switch sits on the board.
    belongs: { 'Switch lever': 'Board' },
    order,
    // While the case is shut, its body stands for the base.
    stop(name, goal) {
      const stop = order.flat().indexOf(name === 'Switch lever' && goal < LAST ? 'Slider' : name) + 1 || LAST;
      return stop === LAST && goal < 3 ? 3 : stop;
    },
    loose: [2],
    nudges: { Slider: [0.55, 0.6], 'Rear screw': [1.45, 1.458], CR2032: [3.25, 3.31] },
    // The locked base has no play of its own.
    tug: { 3: 0.7 },
    small: goal => ['Slider', 'Rear screw', ...goal > 2 ? ['CR2032'] : []],
    track: ({ name }) => tracks[name],
    views,
    still: { width: 68, middle: 0.35, elevation: 14 },
    caps: ['Left keycap', 'Right keycap'],
    switches: ['Left switch', 'Right switch'],
    travel: 2.8,
    capsOff: LAST,
    key: ({ name }) => /^(Left|Right) (keycap|switch)$/.exec(name)?.[1],
    codes: { ArrowLeft: ['Left'], ArrowRight: ['Right'] },
    // The case fades so that the lock behind it shows.
    inside: {
      fade: [[0.05, 0], [0.35, 1], [1.02, 1], [1.3, 0]],
      parts: ['Slider', 'Switch lever'], materials: ['Base hook'], half: { 'Rear screw': 0.6 }, body: 'Frame',
    },
  },
};
export default product;
