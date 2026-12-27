//! Days until the cell must be replaced: 2.5 h in use, 400 key presses and 4 wake-ups a day.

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
/// Blocker and capacitors. XC8110 p. 5. Ceramics at 500 megohm x uF, 100 uF Rubycon TWL at 0.002 CV,
/// LP0701 at 0.1 uA at most.
const BOARDS: [(&str, f64, f64); 2] = [
    ("prod2: XC8110, 2 x 47 uF", 2.6 + 0.3, 6.5 + 2.8),
    (
        "prod2-th: LP0701, 100 uF, 22 uF",
        1.26 + 0.1,
        0.1 + 1.26 + 0.7,
    ),
];
/// Chip asleep with its clock and memory on, uA: nRF52840 PS v1.1 p. 57. No limit is published: 35 is our estimate.
const ASLEEP: [f64; 2] = [3.16, 35.];
/// Charge per radio event: 6.4 mA at 0 dBm (PS v1.1 p. 58). User measurements on Nordic DevZone 78918 give 5.5 for an
/// empty event and 9.7 with 20 bytes. Zephyr's own radio code has no published figure, so it is swept.
const EVENT_UC: [f64; 6] = [5.5, 9.7, 10.1, 13.1, 16.2, 20.2];

pub fn run() {
    let rest = [
        REST.iter().map(|r| r.1).sum::<f64>(),
        REST.iter().map(|r| r.2).sum(),
    ];
    for (name, typical, limit) in REST.into_iter().chain(BOARDS) {
        println!("{name:58} {typical:6.3} {limit:6.3} uA");
    }
    println!(
        "\ndays at a 45 ms interval with every event used{:12}{}",
        "uC:",
        EVENT_UC.map(|uc| format!("{uc:7}")).concat()
    );
    for (name, typical, limit) in BOARDS {
        for (case, mah, asleep, supply) in [
            ("typical, 180 mAh", 180., ASLEEP[0], rest[0] + typical),
            ("limits, 110 mAh", 110., ASLEEP[1], rest[1] + limit),
        ] {
            // Each key press adds 100 ms at 0.23 mA through the pull-up and one more event.
            let day = |uc: f64| {
                2.5 * (uc / 45. + 0.022)
                    + 21.5 * asleep / 1000.
                    + 400. * (100. * 0.23 + uc) / 3.6e6
                    + 4. * 5. / 3600.
                    + 24. * supply / 1000.
            };
            println!(
                "{name:36} {case:21}{}",
                EVENT_UC.map(|uc| format!("{:7.0}", mah / day(uc))).concat()
            );
        }
    }
}
