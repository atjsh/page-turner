import table from '../../../../hardware/split-keyboard/enclosure/keys.csv?raw';
import type { Cable, Key, Part, Photo, Point, Product, Track } from '../sequence';

// The key table of the enclosure says which key sits where; here it only gets the visitor's own keys.
const [head, ...rows] = table.trim().split(/\r?\n/).map(line => line.split(','));
const column = (name: string) => head.indexOf(name);
const codes: Record<string, string[]> = {};
const sided: Record<string, string> = { Control: 'Control', Shift: 'Shift', Option: 'Alt', Command: 'Meta' };
const single: Record<string, string> = { Esc: 'Escape', Del: 'Delete', LeftBracket: 'BracketLeft', RightBracket: 'BracketRight' };
for (const row of rows) {
  const [key, id, side] = [row[column('key')], row[column('id')], row[column('side')]];
  if (key === 'cover') continue;
  const code = sided[key] ? sided[key] + (side === 'L' ? 'Left' : 'Right')
    : single[key] ?? (/^[A-Z]$/.test(key) ? 'Key' : /^\d$/.test(key) ? 'Digit' : '') + key;
  (codes[code] ??= []).push(id);
}

// From the top: caps and covers, switches, deck, electronics, cells, base, doors, screws. Each stop lifts
// what is on top, or lets down what is below, and the last one spreads all layers evenly.
const DOOR = 12; // half its depth
const tilt = (degrees: number) => DOOR * Math.sin(degrees * Math.PI / 180);

const tracks: Record<string, Track> = {
  Keycap: { keys: [[0.05, 0, 0, 0, 0], [0.8, 0, 0, 0, 42], [1.1, 0, 0, 0, 42], [1.9, 0, 0, 0, 62], [3.4, 0, 0, 0, 62], [3.95, 0, 0, 0, 92], [4.1, 0, 0, 0, 92], [5, 0, 0, 0, 132]] },
  Switch: { keys: [[1.15, 0, 0, 0, 0], [1.95, 0, 0, 0, 30], [3.4, 0, 0, 0, 30], [3.95, 0, 0, 0, 60], [4.1, 0, 0, 0, 60], [5, 0, 0, 0, 98]] },
  Deck: { keys: [[3.4, 0, 0, 0, 0], [3.95, 0, 0, 0, 30], [4.1, 0, 0, 0, 30], [5, 0, 0, 0, 66]] },
  Base: { keys: [[0, 0, 0, 0, 0]] },
  Electronics: { keys: [[4.1, 0, 0, 0, 0], [5, 0, 0, 0, 28]] },
  // Their screws leave first, then the doors tip open at the front and slide off their two toes at the rear.
  'Door screw': { keys: [[2.05, 0, 0, 0, 0], [2.4, -1080, 0, 0, -8], [2.75, -1080, 0, 0, -46], [3.1, -1080, 0, 0, -46], [3.6, -1080, 0, 0, -64], [5, -1080, 0, 0, -64]] },
  'Battery door': {
    axis: [1, 0, 0],
    keys: [[2.4, 0, 0, 0, 0], [2.55, 10, 0, 0, -tilt(10)], [2.62, 10, 0, -2, -tilt(10) - 0.6], [2.9, 0, 0, 0, -32], [3.1, 0, 0, 0, -32], [3.6, 0, 0, 0, -51], [5, 0, 0, 0, -51]],
  },
  Battery: { keys: [[2.65, 0, 0, 0, 0], [3, 0, 0, 0, -18], [3.1, 0, 0, 0, -18], [3.6, 0, 0, 0, -38], [5, 0, 0, 0, -38]] },
  // Those of the base hold the deck. They stay between the base and the batteries.
  Screw: { keys: [[3.05, 0, 0, 0, 0], [3.3, -1080, 0, 0, -8], [3.6, -1080, 0, 0, -33], [5, -1080, 0, 0, -33]] },
};
tracks.Stabiliser = tracks.Switch;
tracks.Socket = tracks['Battery holder'] = tracks.Deck;
for (const name of ['Controller', 'Power board', 'USB-C outlet', 'Power switch', 'Power knob']) tracks[name] = tracks.Electronics;

/** A cover slides out of its catches once the caps are off, then follows them. */
function cover({ out: [x, y, z] = [0, 0, 0] }: Part): Track {
  const above = tracks.Keycap.keys.filter(([at]) => at >= 1.1).map(([at, , , , height]) => [at, 0, x, y, height] as Key);
  return { keys: [[0.4, 0, 0, 0, 0], [0.55, 0, x, y, z], [1, 0, x, y, 42], ...above] };
}

// The three USB-C openings, all at the rear: one on each controller, and the outlet that feeds the left half.
const port = (x: number, y = 47.2): Point => [x, y, 4.33];
const [LEFT, OUTLET, RIGHT] = [port(-144.03), port(-0.96), port(144.03)];
const cables: Record<string, Cable> = {
  'computer right': { ports: [RIGHT], by: [port(144.03, 200)] },
  'computer left': { ports: [LEFT], by: [port(-144.03, 200)] },
  halves: { ports: [OUTLET, LEFT], by: [port(-0.96, 112), port(-144.03, 112)] },
};

/** The halves differ in these; the rest is the same. */
const half = (name: [string, string], photo: Photo, keys: string, width: string, weight: string, ports: string): Product['specs'][number] => ({
  name,
  photo,
  rows: [
    ['키', 'Keys', keys],
    ['크기', 'Size', `${width} × 94.7 × 21.4 mm`],
    ['무게', 'Weight', `${weight} g`],
    ['연결', 'Connection', `Bluetooth LE · ${ports}`],
    ['배터리', 'Battery', 'CR2032 × 2'],
    ['케이스', 'Case', '흰색 나일론', 'White nylon'],
    ['스위치', 'Switches', 'Kailh Islet'],
  ],
});

const product: Product = {
  slug: 'split-keyboard',
  name: ['스플릿 키보드', 'Split Keyboard'],
  line: '좌우로 나뉜 63키 무선 키보드',
  description: '좌우로 나뉜 63키 무선 키보드. 두 쪽은 서로 블루투스로 이어집니다. A 63-key wireless keyboard in two halves with Bluetooth LE and USB-C.',
  picture: '앞에서 본 흰색 스플릿 키보드의 왼쪽과 오른쪽',
  usage: [
    '키보드의 키를 누르면 같은 키캡이 눌립니다. 화살표 키로 돌리고 기울입니다. 확대와 축소는 아래 버튼으로 합니다.',
    'Keys on your keyboard press the same keycaps. The arrow keys turn and tilt the model. The buttons below zoom.',
  ],
  specs: [
    half(['왼쪽', 'Left'], ['left', '앞에서 본 왼쪽 절반'], '29', '137.1', '145', 'USB-C'),
    half(['오른쪽', 'Right'], ['right', '앞에서 본 오른쪽 절반'], '34', '165.6', '175', 'USB-C\u00a0×\u00a02'),
  ],
  whole: [
    ['전체 크기', 'Overall size', '302.7 × 94.7 × 21.4 mm'],
    ['전체 무게', 'Overall weight', '320 g'],
  ],
  viewer: {
    steps: [
      '닫힘 · Closed', '키캡과 덮개 빼기 · Take off the keycaps and covers', '스위치 빼기 · Take out the switches',
      '배터리 꺼내기 · Take out the batteries', '상판 들기 · Lift the deck', '모두 펼치기 · Spread apart',
    ],
    details: {
      Keycap: ['키캡 · Keycaps', '키 key 나일론 nylon'],
      Cover: ['덮개 · Covers', '빈자리 blank 나일론 nylon'],
      Switch: ['스위치 · Switches', 'Kailh Islet 키 key'],
      Stabiliser: ['스태빌라이저 · Stabilisers', '스페이스 space shift 철심 wire'],
      Socket: ['스위치 소켓 · Switch sockets', 'Kailh 핫스왑 hot-swap'],
      Deck: ['상판 · Decks', '케이스 case 나일론 nylon 프레임 frame'],
      Base: ['바닥판 · Bases', '케이스 case 나일론 nylon 하판 bottom'],
      Controller: ['컨트롤러 · Controllers', 'XIAO nRF52840 기판 board USB-C 블루투스 Bluetooth'],
      'Power board': ['전원 기판 · Power board', 'PCB 5 V'],
      'USB-C outlet': ['USB-C 출력 단자 · USB-C outlet', '5 V 전원 power 왼쪽 left'],
      'Power switch': ['전원 스위치 · Power switches', 'EG1218 on off'],
      'Power knob': ['전원 슬라이더 · Power sliders', 'on off 손잡이 knob'],
      'Battery holder': ['배터리 홀더 · Battery holders', 'CR2032 전지'],
      Battery: ['배터리 · Batteries', 'CR2032 전지 coin cell'],
      'Battery door': ['배터리 문 · Battery doors', '뚜껑 lid 나일론 nylon'],
      Screw: ['나사 · Screws', 'M2'],
    },
    order: [['Keycap', 'Cover'], ['Switch', 'Stabiliser'], ['Battery door', 'Screw', 'Battery'], ['Deck', 'Socket', 'Battery holder']],
    // From below, the closed base stands for the doors.
    stop: (name, goal) => name === 'Base' && goal < 3 ? 3 : undefined,
    // The batteries come out from below, whatever is still on top.
    loose: [3],
    nudges: { Keycap: [0.05, 0.12], Switch: [1.15, 1.25], Stabiliser: [1.15, 1.25], Deck: [3.4, 3.5], Socket: [3.4, 3.5], 'Battery holder': [3.4, 3.5] },
    track: part => part.name === 'Cover' ? cover(part) : tracks[part.id.startsWith('door-screw') ? 'Door screw' : part.name],
    views: [
      [0, -180, 48, 170, 0, 0, 8],
      [1, -180, 42, 178, 0, 0, 24],
      [2, -168, 32, 178, 0, 0, 30],
      [2.4, -160, -14, 172, 0, 0, 14],
      [3, -160, -18, 172, 0, 0, 14],
      [3.9, -160, 20, 188, 0, 0, 20],
      [5, -156, 16, 194, 0, 0, 38],
    ],
    flat: 0.71,
    connections: [
      {
        name: ['완전 무선', 'Wireless'], cables: [],
        text: ['양쪽 모두 배터리로 작동하고, 컴퓨터와는 블루투스로 연결합니다.', 'Both halves run on batteries. Bluetooth to the computer.'],
      },
      {
        name: ['오른쪽만 USB', 'USB on the right'], cables: ['computer right'],
        text: ['오른쪽은 컴퓨터에 USB로 연결합니다. 왼쪽은 배터리로 작동합니다.', 'The right half connects to the computer by USB. The left half runs on batteries.'],
      },
      {
        name: ['전원 공유', 'Shared power'], cables: ['computer right', 'halves'],
        text: ['오른쪽이 받은 USB 전원을 왼쪽에 나눠 줍니다. 좌우는 그대로 무선으로 통신합니다.', 'The right half passes USB power on to the left. The halves still talk by radio.'],
      },
      {
        name: ['양쪽 따로 USB', 'USB on both'], cables: ['computer right', 'computer left'],
        text: ['양쪽이 USB 전원을 따로 받습니다. 좌우는 그대로 무선으로 통신합니다.', 'Each half has its own USB power. The halves still talk by radio.'],
      },
    ],
    cables,
    room: [1.14, 0, 26, 0],
    still: { width: 367.5, middle: 17.3, elevation: 24 },
    caps: ['Keycap'],
    switches: ['Switch'],
    travel: 2.8,
    capsOff: 1,
    key: ({ key }) => key,
    codes,
  },
};
export default product;
