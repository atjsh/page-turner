//! Run power life prod2-th.
//! Days until the cell must be replaced: 2.5 h in use, 400 key presses and 4 wake-ups a day. After each use the slider
//! goes OFF, or the firmware switches off by itself after a pause.

use crate::cells::{START_MC, WAIT_MC};
use sim_core::cli::Product;

/// Constant draw besides the blocker and its capacitors, typical and at the datasheet limit, uA.
const REST: [(&str, f64, f64); 6] = [
    ("U6 supply through 3V3, SGM2040 p. 5", 1.0, 1.5),
    (
        "U6 reverse leakage, SGM2040 p. 5, limit is our estimate",
        0.4,
        0.8,
    ),
    ("QSPI flash in deep power-down, P25Q16H p. 9", 0.6, 3.0),
    ("BQ25101 into BAT, SLUSBV8C p. 5", 0.075, 0.075),
    ("D1 backwards, DS30393 p. 2", 0.08, 1.0),
    ("U6 enable pin, SGM2040 p. 5", 0.025, 0.5),
];
/// Chip asleep with its clock and memory on, uA: nRF52840 PS v1.1 p. 57. No limit is published: 35 is our estimate.
const ASLEEP: [f64; 2] = [3.16, 35.];
/// Chip switched off until a key is pressed, same page. 5 is our estimate.
const SWITCHED_OFF: [f64; 2] = [0.4, 5.];
/// Charge per radio event: 6.4 mA at 0 dBm (PS v1.1 p. 58). User measurements on Nordic DevZone 78918 give 5.5 for an
/// empty event and 9.7 with 20 bytes. ZMK's 490 uA on Zephyr's radio code are 3.7 at 3.3 V, see event.rs, so the lowest
/// column is the likely one and the others are reserve.
const EVENT_UC: [f64; 6] = [5.5, 9.7, 10.1, 13.1, 16.2, 20.2];

/// The firmware's own setting, in ms.
const DEFCONFIG: &str =
    include_str!("../../../firmware/page-turner/boards/page_turner/page_turner_defconfig");
const PAUSE: &str = "CONFIG_ZMK_IDLE_SLEEP_TIMEOUT=";
/// Behind the slider: XC8110 p. 5, or the LP0701 at 0.1 uA at most and 4.7 uF of 106 megohm at least.
const BOARDS: [(&str, f64, f64); 2] = [
    ("prod2-sm: XC8110", 2.6, 6.5),
    ("prod2-th: LP0701, 4.7 uF", 0.1, 0.1 + 0.03),
];
/// Across the cell, so also with the slider OFF: ceramics at 500 megohm x uF, 100 uF Rubycon TWL at 0.002 CV.
const CELL_SIDE: [(&str, f64, f64); 2] = [
    ("prod2-sm: 2 x 47 uF", 0.3, 2.8),
    ("prod2-th: 100 uF", 1.26, 1.26),
];
/// An advertising event sends 3 x 0.34 ms, 2.6 uC more than a connection event with a key. ZMK asks for 100 to 150 ms
/// without an end. Zephyr takes the lower value and adds 0 to 10 ms.
const ADVERTISING: (f64, f64) = (2.6, 105.);
/// 45 ms and a latency of 4: with nothing to send every fifth event is used.
const LINK_MS: f64 = 5. * 45.;

/// What the slider and the reader do after each use.
#[derive(Clone, Copy)]
enum Left {
    Off,
    Connected,
    Alone,
}

pub fn run(product: Option<Product>) {
    let pause_h = DEFCONFIG
        .lines()
        .find_map(|l| l.strip_prefix(PAUSE)?.parse::<f64>().ok())
        .expect(PAUSE)
        / 3.6e6;
    let rest = [
        REST.iter().map(|r| r.1).sum::<f64>(),
        REST.iter().map(|r| r.2).sum(),
    ];
    for (name, typical, limit) in REST.into_iter().chain(BOARDS).chain(CELL_SIDE) {
        println!("{name:58} {typical:6.3} {limit:6.3} uA");
    }
    println!(
        "\nleft ON, it switches off {:.0} minutes after the last key",
        60. * pause_h
    );
    println!(
        "days at a 45 ms interval with every event used{:>7}{}",
        "uC:",
        EVENT_UC.map(|uc| format!("{uc:7}")).concat()
    );
    for (board, cell) in BOARDS.into_iter().zip(CELL_SIDE) {
        if product.is_some_and(|p| (p == Product::Prod2Sm) != board.0.starts_with("prod2-sm")) {
            continue;
        }
        for (k, case, mah, supply, cell) in [
            (0, "typical, 180 mAh", 180., rest[0] + board.1, cell.1),
            (1, "limits, 110 mAh", 110., rest[1] + board.2, cell.2),
        ] {
            for (state, left) in [
                ("slider OFF after reading", Left::Off),
                ("left ON, reader connected", Left::Connected),
                ("left ON, reader gone", Left::Alone),
            ] {
                // Each key press adds 100 ms at 0.23 mA through the pull-up and one more event.
                let day = |uc: f64| {
                    let radio = match left {
                        Left::Off => 0.,
                        Left::Connected => uc / LINK_MS,
                        Left::Alone => (uc + ADVERTISING.0) / ADVERTISING.1,
                    };
                    let (pause, on, start) = match left {
                        Left::Off => (0., 2.5, WAIT_MC + START_MC),
                        _ => (4. * pause_h, 24., START_MC),
                    };
                    2.5 * (uc / 45. + 0.022)
                        + pause * (radio + ASLEEP[k] / 1000.)
                        + (on - 2.5 - pause) * SWITCHED_OFF[k] / 1000.
                        + on * supply / 1000.
                        + 400. * (100. * 0.23 + uc) / 3.6e6
                        + 4. * start / 3600.
                        + 24. * cell / 1000.
                };
                let name = board.0.split(':').next().unwrap();
                println!(
                    "{name:9} {case:17} {state:25}{}",
                    EVENT_UC.map(|uc| format!("{:7.0}", mah / day(uc))).concat()
                );
            }
        }
    }
}
