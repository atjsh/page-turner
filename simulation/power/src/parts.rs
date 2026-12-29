//! Power paths and component tolerances. Run power check.
pub use sim_core::parts::*;

/// Prod2-SM: 2 x 47 uF 1210 across the cell, XC8110, 1 uF at its input and output.
pub const SM: Board = Board {
    name: "prod2-sm",
    pair: None,
    blocker: Blocker::Xc8110 {
        slow: 1.,
        drop_v: 0.02,
    },
    cell_uf: 72.,
    cell_esr: 0.02,
    in_uf: 1.,
    rail_uf: 1.,
    rail_esr: 0.01,
    pull_ohm: 0.,
    slide_ohm: 0.1,
    accepted_uc: 10.9,
};

/// Prod2-TH: 100 uF across the cell, LP0701, 4.7 uF on 3V3 and 270 ohm that empty the 5V pad, the MOSFET's gate, when
/// USB is pulled. This is the high end of the MOSFET's threshold, with the other parts at the end that is worse there.
/// LP0701N3-G, DS20005447A p. 2: 2, 1.7 and 1.3 ohm typical at 2, 3 and 5 V, 4 and 2 ohm at most at 2 and 3 V,
/// threshold 0.5 to 1 V, 0.1 uA at most when off at 25 C.
/// FG24X7R1E475KRT06, TDK's data sheet: +-10 %, -6 % at 3.3 V. The resistor is taken at +-5 %.
pub const TH_HIGH: Board = Board {
    name: "prod2-th, high threshold",
    pair: None,
    blocker: Blocker::Lp0701 {
        vth: 1.,
        k: 0.25,
        r0: 0.,
        body_rs: 1.4,
        leak_ua: 0.1,
    },
    cell_uf: 80.,
    cell_esr: 2.9,
    in_uf: 0.01,
    rail_uf: 3.8,
    rail_esr: 0.02,
    pull_ohm: 284.,
    slide_ohm: 0.21,
    accepted_uc: 22.,
};

pub const TH_TYPICAL: Board = Board {
    name: "prod2-th, typical",
    blocker: Blocker::Lp0701 {
        vth: 0.7,
        k: 1.11,
        r0: 1.3,
        body_rs: 0.9,
        leak_ua: 0.1,
    },
    cell_uf: 100.,
    cell_esr: 1.5,
    rail_uf: 4.4,
    pull_ohm: 270.,
    ..TH_HIGH
};

pub const TH_LOW: Board = Board {
    name: "prod2-th, low threshold",
    blocker: low(0.1),
    cell_uf: 120.,
    cell_esr: 0.8,
    rail_uf: 4.9,
    rail_esr: 0.01,
    pull_ohm: 257.,
    ..TH_HIGH
};

pub const PAGE_TURNER: [Board; 4] = [SM, TH_HIGH, TH_TYPICAL, TH_LOW];

/// At 60 C. The leakage is our estimate between the limits at 25 C (0.1 uA) and 125 C (1 mA).
pub const TH_HOT: Board = Board {
    name: "prod2-th, low threshold, 60 C",
    blocker: low(2.5),
    accepted_uc: 25.,
    ..TH_LOW
};

const fn low(leak_ua: f64) -> Blocker {
    Blocker::Lp0701 {
        vth: 0.5,
        k: 1.11,
        r0: 1.1,
        body_rs: 0.9,
        leak_ua,
    }
}

/// The two halves share the power path. C2 is 22 uF nominal, working capacitance
/// 16 / 18 / 24 uF. The EG1218 slider and its copper share the TH contact allowance.
pub fn half(weak: bool, loss_ohm: f64, leak: f64) -> Board {
    let mut board = if weak { TH_HIGH } else { TH_TYPICAL };
    // TH leakage limits belong to Page Turner. Report simulated terminal currents for the pair.
    board.name = if weak {
        "Split Keyboard, high threshold"
    } else {
        "Split Keyboard, typical"
    };
    board.pair = Some(sim_core::supply::Pair { weak, loss_ohm });
    board.pull_ohm = 330.;
    board.rail_uf = if weak { 16. } else { 18. };
    if let Blocker::Lp0701 {
        ref mut leak_ua, ..
    } = board.blocker
    {
        *leak_ua = leak;
    }
    board
}
