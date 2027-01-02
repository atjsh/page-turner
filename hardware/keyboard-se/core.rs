//! Electronics of both SE keyboards. As seen from above, y to the rear, fitted underneath.
pub type P = [f64; 2];
#[derive(Clone, Debug)]
pub struct Pad {
    pub n: &'static str,
    pub at: P, // relative to Part.at
    pub size: P,
    pub drill: Option<P>,  // NPTH if n is empty, otherwise plated
    pub net: &'static str, // empty for unconnected
}
#[derive(Clone, Debug)]
pub struct Part {
    pub id: String,
    pub value: &'static str,
    pub foot: &'static str,
    pub lcsc: &'static str,
    pub mpn: &'static str,
    pub at: P,
    pub body: [f64; 3], // centred on at, width, depth, height
    pub pads: Vec<Pad>,
}

/// Whether a part is on the other side of the board than the controller. None is on the keyboards.
#[allow(dead_code)]
pub fn front(_: &Part) -> bool {
    false
}

type S = &'static str;

fn pad(n: S, net: S, at: P, size: P) -> Pad {
    Pad {
        n,
        net,
        at,
        size,
        drill: None,
    }
}
fn shift([x, y]: P, dx: f64, dy: f64) -> P {
    [x + dx, y + dy]
}
const NUM: [S; 57] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31", "32", "33",
    "34", "35", "36", "37", "38", "39", "40", "41", "42", "43", "44", "45", "46", "47", "48", "49",
    "50", "51", "52", "53", "54", "55", "56", "57",
];

fn chip(id: S, mpn: S, foot: S, lcsc: S, at: P, body: [f64; 3], pads: Vec<Pad>) -> Part {
    Part {
        id: id.into(),
        value: mpn,
        mpn,
        foot,
        lcsc,
        at,
        body,
        pads,
    }
}
// Two banks of terminals. Pin 1 on the right at the rear, seen through the board.
fn banks(nets: &[S], x: f64, pitch: f64, size: P) -> Vec<Pad> {
    let half = nets.len().div_ceil(2);
    nets.iter()
        .enumerate()
        .map(|(i, &net)| {
            let (x, j) = if i < half {
                (x, i)
            } else {
                (-x, nets.len() - 1 - i)
            };
            let y = if nets.len() == 5 && i == 3 {
                -pitch
            } else {
                ((half - 1) as f64 / 2. - j as f64) * pitch
            };
            pad(NUM[i], net, [x, y], size)
        })
        .collect()
}

fn passive(id: S, v: S, a: S, b: S, at: P) -> Part {
    let (mpn, lcsc) = match v {
        "100n" => ("CL05B104KO5NNNC", "C1525"),
        "1u" => ("CL05A105KA5NQNC", "C52923"),
        "15p" => ("0402CG150J500NT", "C1548"),
        "27R" => ("0402WGF270JTCE", "C25100"),
        "1k5" => ("0402WGF1501TCE", "C25867"),
        "1k" => ("0402WGF1001TCE", "C11702"),
        "5k1" => ("0402WGF5101TCE", "C25905"),
        "10k" => ("0402WGF1002TCE", "C25744"),
        "47k" => ("0402WGF4702TCE", "C25792"),
        "100k" => ("0402WGF1003TCE", "C25741"),
        "200k" => ("0402WGF2003TCE", "C25764"),
        _ => unreachable!(),
    };
    let foot = if id.starts_with('C') {
        "C_0402"
    } else {
        "R_0402"
    };
    Part {
        value: v,
        ..chip(
            id,
            mpn,
            foot,
            lcsc,
            at,
            [1., 0.5, 0.6],
            banks(&[a, b], 0.5, 0., [0.56, 0.62]),
        )
    }
}

fn cpu(at: P, right: bool) -> Vec<Part> {
    let xy = |x, y| shift(at, x, y);
    let mut nets = [
        "3V3", "TX", "RX", "S0", "S1", "S2", "S3", "S4", "S5", "3V3", "C0", "C1", "C2", "C3", "C4",
        "C5", "TX_OFF", "ENABLE", "GND", "XIN", "XOUT", "3V3", "1V1", "SWCLK", "SWDIO", "RUN", "",
        "", "", "", "", "", "3V3", "", "", "", "", "ADC0", "ADC1", "", "", "3V3", "3V3", "3V3",
        "1V1", "DM", "DP", "3V3", "3V3", "1V1", "IO3", "CLK", "IO0", "IO2", "IO1", "CS", "GND",
    ];
    if right {
        nets[26] = "PROBE";
    } else {
        for n in [9, 18, 38, 39, 46, 47] {
            nets[n - 1] = "";
        }
    }
    // QFN rotated to put QSPI by the flash and the USB pair toward the jack.
    let mut pads = vec![];
    for (i, net) in nets.into_iter().enumerate() {
        let t = 2.6 - 0.4 * (i % 14) as f64;
        let x = 3.4375;
        let (p, size) = match i / 14 {
            0 => ([t, -x], [0.2, 0.875]),
            1 => ([-x, -t], [0.875, 0.2]),
            2 => ([-t, x], [0.2, 0.875]),
            3 => ([x, t], [0.875, 0.2]),
            _ => ([0., 0.], [3.2, 3.2]),
        };
        pads.push(pad(NUM[i], net, p, size));
    }
    let mut mem = banks(
        &["CS", "IO1", "IO2", "GND", "IO0", "CLK", "IO3", "3V3"],
        1.425,
        0.5,
        [0.9, 0.25],
    );
    mem.push(pad("9", "GND", [0., 0.], [0.2, 1.6]));
    let mut p = vec![
        chip("U1", "RP2040", "QFN56", "C2040", at, [7., 7., 1.], pads),
        chip(
            "U2",
            "W25Q16JVUXIQ",
            "USON8",
            "C2843335",
            xy(8., -2.3),
            [3., 2., 0.7],
            mem,
        ),
        chip(
            "U3",
            "ME6211C33M5G-N",
            "SOT23-5",
            "C82942",
            xy(13.4, 1.3),
            [3., 3., 1.45],
            banks(&["5V", "GND", "5V", "", "3V3"], 1.14, 0.95, [1., 0.6]),
        ),
        chip(
            "Y1",
            "ABM8-272-T3",
            "Crystal3225",
            "C20625731",
            xy(-8.4, -1.),
            [3.2, 2.5, 0.9],
            vec![
                pad("1", "XIN", [1.1, -0.85], [1.3, 1.1]),
                pad("2", "GND", [-1.1, -0.85], [1.3, 1.1]),
                pad("3", "XTAL", [-1.1, 0.85], [1.3, 1.1]),
                pad("4", "GND", [1.1, 0.85], [1.3, 1.1]),
            ],
        ),
    ];
    for (id, v, a, b, x, y) in [
        ("R1", "1k", "XOUT", "XTAL", -5.4, -0.2),
        ("C1", "15p", "XIN", "GND", -7.3, -3.3),
        ("C2", "15p", "XTAL", "GND", -9.5, 1.3),
        ("R2", "10k", "CS", "3V3", 8., -4.3),
        ("R3", "10k", "RUN", "3V3", -5.4, 3.),
        ("C3", "100n", "3V3", "GND", 2.6, -4.8),
        ("C4", "100n", "3V3", "GND", -1.3, -4.8),
        ("C5", "100n", "3V3", "GND", -5.4, 0.9),
        ("C6", "100n", "3V3", "GND", -1.3, 4.8),
        ("C7", "100n", "3V3", "GND", 2.7, 4.8),
        ("C8", "100n", "3V3", "GND", 5.2, -0.4),
        ("C9", "100n", "1V1", "GND", -5.4, 1.9),
        ("C10", "100n", "1V1", "GND", 5.2, -1.5),
        ("C11", "100n", "3V3", "GND", 5.2, 4.9),
        ("C12", "100n", "3V3", "GND", 7.6, 0.),
        ("C13", "1u", "3V3", "GND", 5.2, 3.9),
        ("C14", "1u", "1V1", "GND", 5.2, 2.9),
        ("C15", "1u", "5V", "GND", 16.1, 2.3),
        ("C16", "1u", "3V3", "GND", 10.7, 2.3),
        ("C17", "100n", "3V3", "GND", 5.2, -2.6),
    ] {
        p.push(passive(id, v, a, b, xy(x, y)));
    }
    if right {
        p.push(passive("R4", "27R", "DM", "USB_M", xy(5.2, 1.8)));
        p.push(passive("R5", "27R", "DP", "USB_P", xy(5.2, 0.75)));
    }
    for (i, net) in ["GND", "3V3", "SWCLK", "SWDIO", "RUN", "CS"]
        .into_iter()
        .enumerate()
    {
        let mut test = chip(
            "TP",
            "Probe",
            "TestPad",
            "",
            xy(-15.6 + 1.8 * i as f64, 4.6),
            [1., 1., 0.],
            vec![pad("1", net, [0., 0.], [1., 1.])],
        );
        test.id.push_str(NUM[i]);
        p.push(test);
    }
    p
}

fn damper(id: S, a: S, b: S, at: P) -> Part {
    Part {
        value: "3R3",
        ..chip(
            id,
            "RC0805FR-073R3L",
            "R_0805",
            "C137531",
            at,
            [2., 1.25, 0.7],
            banks(&[a, b], 0.95, 0., [1., 1.4]),
        )
    }
}

fn esd(id: S, at: P, a: S, b: S, supply: S) -> Part {
    chip(
        id,
        "USBLC6-2SC6",
        "SOT23-6",
        "C7519",
        at,
        [3., 3., 1.45],
        banks(&[a, "GND", b, b, supply, a], 1.14, 0.95, [1., 0.6]),
    )
}

fn usb(p: &mut Vec<Part>, mouth: P) {
    let (id, supply, c1, c2, plus, minus) = ("J1", "VBUS1", "IN1", "IN2", "USB_P", "USB_M");
    let xy = |x, y| shift(mouth, x, y);
    p.push(damper("R22", supply, "5V", xy(-3.5, -21.)));
    // HRO Type-C-31-M-12, KiCad land pattern turned to the rear then reflected onto B.Cu.
    let mut pads = vec![];
    for (n, x, net) in [
        ("A1", -3.25, "GND"),
        ("A4", -2.45, supply),
        ("B8", -1.75, ""),
        ("A5", -1.25, c1),
        ("B7", -0.75, minus),
        ("A6", -0.25, plus),
        ("A7", 0.25, minus),
        ("B6", 0.75, plus),
        ("A8", 1.25, ""),
        ("B5", 1.75, c2),
        ("A9", 2.45, supply),
        ("A12", 3.25, "GND"),
    ] {
        pads.push(pad(
            n,
            net,
            [x, -4.045],
            [if f64::abs(x) > 2. { 0.6 } else { 0.3 }, 1.45],
        ));
    }
    for s in [-1., 1.] {
        pads.push(Pad {
            drill: Some([0.65; 2]),
            ..pad("", "", [2.89 * s, -2.6], [0.65; 2])
        });
        for (y, h) in [(-3.13, 1.7), (1.05, 1.2)] {
            pads.push(Pad {
                drill: Some([0.6, h]),
                ..pad("SH", "GND", [4.32 * s, y], [1., h + 0.4])
            });
        }
    }
    p.push(chip(
        id,
        "TYPE-C-31-M-12",
        "HRO16",
        "C165948",
        xy(0., -3.65),
        [8.94, 7.3, 3.5],
        pads,
    ));
    p.push(esd("U5", xy(0., -12.7), plus, minus, supply));
    p.push(esd("U7", xy(4.5, -14.3), c1, c2, supply));
    p.push(passive("R6", "5k1", c1, "GND", xy(-3.5, -13.3)));
    p.push(passive("R7", "5k1", c2, "GND", xy(-3.5, -14.4)));
}

// Air has room for the deeper, switchless socket.
fn hro(jack: S, mouth: P) -> Part {
    let mut pads = vec![];
    for (n, net, x, d) in [
        ("1", "GND", 3.25, 13.3),
        ("2", "TIP", -3.25, 12.2),
        ("3", "RING1", -3.25, 8.2),
        ("4", "RING2", -3.25, 5.2),
    ] {
        pads.push(pad(n, net, [x, 8.05 - d], [2.5, 1.2]));
    }
    for d in [3.6, 10.6] {
        pads.push(Pad {
            drill: Some([1.; 2]),
            ..pad("", "", [0., 8.05 - d], [1.; 2])
        });
    }
    chip(
        jack,
        "PJ-320D-4A",
        "PJ320D",
        "C95562",
        shift(mouth, 0., -8.05),
        [6.1, 12.1, 5.],
        pads,
    )
}

// 120 clears the floor with a 3.7 mm body. Nose centre is 0.2 mm off the body centre.
fn xkb(jack: S, mouth: P) -> Part {
    let mut pads = vec![];
    for (n, net, x, d) in [
        ("1", "RING2", 3.25, 4.),
        ("2", "GND", -3.25, 4.),
        ("3", "RING1", 3.25, 7.5),
        ("4", "TIP", -3.25, 13.1),
        ("5", "", 3.25, 13.1),
    ] {
        pads.push(pad(n, net, [x + 0.2, 7.95 - d], [2.5, 1.2]));
    }
    pads.push(Pad {
        drill: Some([1.4; 2]),
        ..pad("", "", [0.2, 7.95 - 12.4], [1.4; 2])
    });
    chip(
        jack,
        "PJ-3585-SMT",
        "PJ3585",
        "C400329",
        shift(mouth, -0.2, -7.95),
        [6.3, 12.1, 3.7],
        pads,
    )
}

fn link(p: &mut Vec<Part>, mouth: P, out: bool, air: bool) {
    let xy = |x, y| shift(mouth, x, y);
    let jack = if out { "J2" } else { "J1" };
    p.push(if air {
        hro(jack, mouth)
    } else {
        xkb(jack, mouth)
    });
    let (tx, rx) = if out {
        ("TIP", "RING1")
    } else {
        ("RING1", "TIP")
    };
    // The cable and series resistors make the edge too slow for a plain LVC receiver.
    for (id, mpn, code, y, nets) in [
        (
            "U4",
            "SN74LVC1G125DCKR",
            "C7833",
            -17.6,
            ["TX_OFF", "TX", "GND", "DRIVE", "3V3"],
        ),
        (
            "U8",
            "SN74LVC1G17DCKR",
            "C10425",
            -20.,
            ["", "SENSE", "GND", "RX", "3V3"],
        ),
    ] {
        p.push(chip(
            id,
            mpn,
            "SC70-5",
            code,
            xy(0., y),
            [2.5, 2.1, 1.1],
            banks(&nets, 1.08, 0.65, [0.9, 0.4]),
        ));
    }
    for (id, v, a, b, x, y) in [
        ("R8", "1k5", "DRIVE", tx, -3.5, -17.6),
        ("R9", "1k5", "SENSE", rx, -3.5, -18.8),
        ("R10", "5k1", "TX_OFF", "3V3", 3.5, -17.6),
        ("C18", "100n", "3V3", "GND", -1.2, -16.),
        ("C23", "100n", "3V3", "GND", -2.8, -20.),
        ("R11", "10k", "TX", "3V3", 3.5, -18.8),
    ] {
        p.push(passive(id, v, a, b, xy(x, y)));
    }
    // Clamp behind the series resistors. The ESD rail floats to avoid feeding an unpowered half.
    p.push(esd("U6", xy(0., -22.8), "DRIVE", "SENSE", ""));
    let diode = |id, a, b, x, y| {
        chip(
            id,
            "BAT54W",
            "SOD123",
            "C7502705",
            xy(x, y),
            [3.8, 1.8, 1.35],
            banks(&[a, b], 1.65, 0., [0.95, 1.2]),
        )
    };
    p.push(diode("D91", "DRIVE", "GND", -6.5, -21.));
    p.push(diode("D92", "SENSE", "GND", -6.5, -23.5));
    if !out {
        p.push(passive("R24", "5k1", "TIP", "GND", xy(3.5, -21.)));
        p.push(passive("R25", "47k", "RING1", "GND", xy(3.5, -22.)));
        p.push(chip(
            "D93",
            "1N5819WS",
            "SOD323",
            "C191023",
            xy(4., -24.),
            [2.7, 1.35, 1.2],
            banks(&["5V", "RING2"], 1.17, 0., [0.9, 1.]),
        ));
        return;
    }
    p.push(chip(
        "U9",
        "TPS2553DBVR-1",
        "SOT23-6",
        "C111738",
        xy(20., -18.),
        [3., 3., 1.45],
        banks(
            &["5V", "GND", "ENABLE", "", "LIMIT", "OUT"],
            1.14,
            0.95,
            [1., 0.6],
        ),
    ));
    // Drain towards the jack: reject negative audio while the high side is off.
    p.push(chip(
        "Q1",
        "SI2301CDS-T1-GE3",
        "SOT23",
        "C10487",
        xy(9., -17.),
        [3., 3., 1.4],
        vec![
            pad("1", "GND", [1.1, 0.95], [1., 0.6]),
            pad("2", "OUT", [1.1, -0.95], [1., 0.6]),
            pad("3", "FEED", [-1.1, 0.], [1., 0.6]),
        ],
    ));
    p.push(damper("R23", "RING2", "FEED", xy(5., -15.)));
    p.push(diode("D90", "PULL", "PROBE", 15.5, -20.));
    for (id, v, a, b, x, y) in [
        ("R12", "10k", "PULL", "TIP", 14., -14.),
        ("R13", "10k", "PULL", "RING1", 14., -15.),
        ("R14", "100k", "DRIVE", "ADC0", 16.5, -14.),
        ("R15", "100k", "SENSE", "ADC1", 16.5, -15.),
        ("R16", "100k", "ADC0", "GND", 19., -14.),
        ("R17", "100k", "ADC1", "GND", 19., -15.),
        ("C19", "100n", "ADC0", "GND", 21.5, -14.),
        ("C20", "100n", "ADC1", "GND", 21.5, -15.),
        ("R18", "10k", "ENABLE", "GND", 23., -19.),
        ("R19", "200k", "LIMIT", "GND", 16.5, -17.),
        ("R20", "10k", "OUT", "GND", 16.5, -18.),
        ("C21", "100n", "5V", "GND", 23., -17.),
        ("C22", "1u", "OUT", "GND", 19., -20.5),
        ("R21", "10k", "3V3", "GND", 23., -18.),
    ] {
        p.push(passive(id, v, a, b, xy(x, y)));
    }
}

pub fn parts(centre: P, input: P, output: Option<P>) -> Vec<Part> {
    electronics(centre, input, output, false)
}

fn electronics(centre: P, input: P, output: Option<P>, air: bool) -> Vec<Part> {
    let mut p = cpu(centre, output.is_some());
    if let Some(at) = output {
        usb(&mut p, input);
        link(&mut p, at, true, air);
    } else {
        link(&mut p, input, false, air);
    }
    p
}

/// Air puts the regulator and test points above and below the CPU instead of beside it.
pub fn compact(centre: P, input: P, output: Option<P>) -> Vec<Part> {
    let mut p = electronics(centre, input, output, true);
    pack(&mut p, centre);
    p
}

/// The button that starts the boot ROM when it is held while the power comes on. Beside the processor on the side of
/// the parts, open to a finger or a pen while the board is out of the case.
pub const BUTTON: &str = "SW1";
/// Its body, cover and stem: width and height from the board. The stem moves by 0.2 and is round.
pub const BUTTON_SHAPE: [[f64; 2]; 3] = [[5.1, 0.9], [3.8, 1.2], [2.0, 1.5]];

/// BOOT to ground through the button and a resistor at the chip select of the flash.
pub fn bootsel(parts: &mut Vec<Part>, button: P, resistor: P) {
    parts.retain(|p| p.id != "TP6");
    parts.push(passive("R26", "1k", "BOOT", "CS", resistor));
    let lands = [
        ("1", "BOOT", -3., 1.875),
        ("1", "BOOT", 3., 1.875),
        ("2", "GND", -3., -1.875),
        ("2", "GND", 3., -1.875),
    ];
    let [[wide, _], _, [_, high]] = BUTTON_SHAPE;
    parts.push(chip(
        BUTTON,
        "TS-1187A-B-A-B",
        "TS1187",
        "C318884",
        button,
        [wide, wide, high],
        lands
            .map(|(n, net, x, y)| pad(n, net, [x, y], [1., 0.75]))
            .into(),
    ));
}

/// One USB host connection, GPIO 0–7 for rows and 8–15 for columns.
pub fn solid(centre: P, port: P) -> Vec<Part> {
    let mut p = cpu(centre, true);
    let chip = p.iter_mut().find(|p| p.id == "U1").expect("RP2040");
    for pad in &mut chip.pads {
        pad.net = match pad.n {
            "2" => "S0",
            "3" => "S1",
            "4" => "S2",
            "5" => "S3",
            "6" => "S4",
            "7" => "S5",
            "8" => "S6",
            "9" => "S7",
            "17" => "C6",
            "18" => "C7",
            "27" | "38" | "39" => "",
            _ => pad.net,
        };
    }
    usb(&mut p, port);
    pack(&mut p, centre);
    p
}

fn pack(p: &mut [Part], centre: P) {
    for part in p {
        let (x, y) = match part.id.as_str() {
            "U3" => (8.6, 5.7),
            "C15" => (8.6, 3.45),
            "C16" => (8.6, 1.95),
            id if id.starts_with("TP") => (-5. + 2. * id[2..].parse::<f64>().unwrap(), -7.),
            _ => continue,
        };
        part.at = shift(centre, x, y);
    }
}

/// Two columns of holes for the wires from hand-wired keys.
pub fn wires(foot: S, at: P, nets: [S; 12], holes: [P; 12]) -> Part {
    let pads = (0..12).map(|i| Pad {
        drill: Some([1.0; 2]),
        ..pad(NUM[i], nets[i], holes[i], [1.9; 2])
    });
    chip("J3", "Wires", foot, "", at, [0.; 3], pads.collect())
}
