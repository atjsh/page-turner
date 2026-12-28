//! Run power view prod2-th --part 8/10.
//! The cases that `view` turns into videos.
use crate::circuit::{AGAIN, Case, PAIR, PLUG, PULL, Supply, pwl, visit};
use crate::judge::min_supply;
use crate::parts::{Blocker, Board, Discharge, TH_LOW, U6};
use crate::restart::{chip, runs};
use crate::solve::{Trace, solve};
use crate::usb::{AT, plug_cases, pull_cases, worst, xc8110};
use anyhow::Result;
use std::fmt::Write;

pub struct Scene {
    pub file: &'static str,
    pub title: String,
    pub board: Board,
    pub volt: f64,
    pub ohm: f64,
    pub trace: Trace,
    /// Shown part of the run, ms.
    pub window: (f64, f64),
    /// The key numbers count from here on, ms.
    pub from: f64,
    /// The third curve is the input of the XIAO's regulator instead of the 5V pad.
    pub input: bool,
    /// What holds from a time in ms on.
    pub now: Vec<(f64, &'static str)>,
    /// Added to the line that names the case.
    pub about: &'static str,
    /// When USB is in and settled, for the leakage into the cell. ms.
    pub steady: Option<f64>,
    /// When the settled current of the cell is printed, instead of the lowest 3V3 and the peak.
    pub settled: Vec<(f64, &'static str)>,
}

/// One of the nine behaviours of U6 that agree with the published readings and go wrong at a cold start.
const FAULTY: U6 = U6 {
    discharge: Discharge::Gate {
        from_out: true,
        vth: 0.5,
    },
    dis_ohm: 40.,
    body_v: 0.75,
    block_v: 0.8,
    block_us: 10.,
    en_v: 0.9,
    out_v: 3.3,
};
/// The slider: first ON, OFF, ON again, end of the picture, and P0.31 high after each ON. ms.
const START: f64 = 200.;
const OFF: f64 = 8000.;
const ON: f64 = 9000.;
const LAST: f64 = 16000.;
const RULE: f64 = 100.;

fn scene(file: &'static str, title: &str, case: &Case, trace: Trace, window: (f64, f64)) -> Scene {
    Scene {
        file,
        title: title.into(),
        board: case.board,
        volt: case.volt,
        ohm: case.ohm,
        trace,
        window,
        from: window.0,
        input: false,
        now: Vec::new(),
        about: "",
        steady: None,
        settled: Vec::new(),
    }
}

fn visits(board: Board) -> Result<Vec<Scene>> {
    let show = |volt, ohm| -> Result<(Case, Trace)> {
        let c = Case {
            board,
            volt,
            ohm,
            ..visit()
        };
        let t = solve(&c.netlist()?, c.end, 0.1)?;
        Ok((c, t))
    };
    let (fresh, (weak, empty)) = rayon::join(
        || show(3., 15.),
        || rayon::join(|| show(2.9, 21.), || show(2.7, 36.)),
    );
    let ((fresh, a), (weak, b), (empty, c)) = (fresh?, weak?, empty?);
    let (low, _) = min_supply(&b, PAIR, AGAIN);
    let mut on = scene("power-on.mp4", "Power-on", &fresh, a.clone(), (9., 19.));
    on.now = vec![(0., "slider OFF"), (10., "slider ON")];
    let title = "Pairing on a weak cell, lowest point";
    let pair = scene("pairing.mp4", title, &weak, b, (low - 4., low + 4.));
    let mut into = scene(
        "usb-in.mp4",
        "USB plugged in during use",
        &fresh,
        a,
        (PLUG - 2., PLUG + 8.),
    );
    into.now = vec![(0., "on the cell"), (PLUG, "USB in")];
    into.steady = Some(PULL - 1.);
    let title = "USB pulled out in use, nearly empty cell";
    let mut out = scene("usb-out.mp4", title, &empty, c, (PULL - 5., PULL + SETTLE));
    out.now = vec![(0., "USB in"), (PULL, "USB out")];
    out.steady = Some(PULL - 1.);
    Ok(vec![on, pair, into, out])
}

/// How long after USB is pulled the supply needs to settle, ms: the firmware reads the cell 250 ms after the pull.
pub const SETTLE: f64 = 600.;

/// The most charge into the cell when USB comes and when it goes.
fn charge(board: Board) -> Result<Vec<Scene>> {
    let (part, title) = match board.blocker {
        Blocker::Lp0701 { .. } => (TH_LOW, "USB plugged in just after a load, worst cell"),
        _ => (
            xc8110(&board, 2.),
            "USB plugged in just after a load, slow XC8110",
        ),
    };
    let (case, trace) = worst(&plug_cases(&part))?;
    let mut into = scene("usb-in-charge.mp4", title, &case, trace, (99., 130.));
    into.now = vec![(0., "on the cell"), (100., "USB in")];
    into.steady = Some(159.);
    let (case, trace) = worst(&pull_cases(&part))?;
    let title = "USB pulled out asleep, worst cell";
    let mut out = scene(
        "usb-out-charge.mp4",
        title,
        &case,
        trace,
        (AT - 20., AT + 1.5 * SETTLE),
    );
    out.now = vec![(0., "USB in"), (AT, "USB out")];
    out.steady = Some(AT - 1.);
    Ok(vec![into, out])
}

/// A cold start, asleep on the cell, OFF for a second, ON again.
fn restart(board: Board, rule: bool) -> Result<Scene> {
    let (volt, ohm) = (3., 20.);
    let supply = Supply {
        board: &board,
        u6: FAULTY,
        volt,
        ohm,
        slider: &[
            (0., 0.),
            (START, 0.),
            (START + 0.01, 1.),
            (OFF, 1.),
            (OFF + 0.01, 0.),
            (ON, 0.),
            (ON + 0.01, 1.),
        ],
        contact: &[],
        usb: &[(0., 0.)],
        rail_v: 0.,
    };
    let mut o = supply.netlist() + &chip(0.004, 0);
    if rule {
        // P0.31 feeds U6's input through R16, 1 Mohm, while the firmware runs.
        let high = pwl(&[
            (0., 0.),
            (START + RULE, 0.),
            (START + RULE + 1., 1.),
            (OFF + 500., 1.),
            (OFF + 501., 0.),
            (ON + RULE, 0.),
            (ON + RULE + 1., 1.),
        ]);
        writeln!(
            o,
            "Vrule rule 0 {high}\nBrule vdd vbat I=v(rule)*{}*max(0,v(vdd,vbat))/1meg",
            runs()
        )?;
    }
    let trace = solve(&o, LAST, 0.5)?;
    let (file, title, asleep) = if rule {
        (
            "restart-rule-on.mp4",
            "Cold start and OFF for 1 s, with the P0.31 rule",
            "slider ON, P0.31 high",
        )
    } else {
        (
            "restart-rule-off.mp4",
            "Cold start and OFF for 1 s, without the P0.31 rule",
            "slider ON",
        )
    };
    Ok(Scene {
        file,
        title: title.into(),
        board,
        volt,
        ohm,
        trace,
        window: (0., LAST),
        from: START + RULE,
        input: true,
        now: vec![
            (0., "slider OFF"),
            (START, "slider ON"),
            (START + RULE, asleep),
            (OFF, "slider OFF"),
            (ON, "slider ON"),
            (ON + RULE, asleep),
        ],
        about: "one of the regulator models that fail",
        steady: None,
        settled: vec![(OFF - 10., "before OFF"), (LAST, "at the end")],
    })
}

/// A fresh cell pushed in while the slider stands at ON, every capacitor empty. The contact chatters for 2 ms.
fn insert(board: Board) -> Result<Scene> {
    let (volt, ohm, at) = (3.2, 10., 10.);
    let mut contact = vec![(0., 0.)];
    for n in 0..10 {
        let t = at + 0.2 * n as f64;
        contact.extend([(t, (n % 2) as f64), (t + 0.01, ((n + 1) % 2) as f64)]);
    }
    contact.extend([(at + 2., 0.), (at + 2.01, 1.)]);
    let supply = Supply {
        board: &board,
        u6: visit().u6,
        volt,
        ohm,
        slider: &[(0., 1.)],
        contact: &contact,
        usb: &[(0., 0.)],
        rail_v: 0.,
    };
    let trace = solve(&(supply.netlist() + &chip(0.7, 0)), 40., 0.1)?;
    Ok(Scene {
        file: "cell-in.mp4",
        title: "Cell pushed in with the slider ON".into(),
        board,
        volt,
        ohm,
        trace,
        window: (at - 1., at + 15.),
        from: at,
        input: true,
        now: vec![
            (0., "no cell"),
            (at, "contact chatters"),
            (at + 2., "cell in"),
        ],
        about: "",
        steady: None,
        settled: Vec::new(),
    })
}

/// Job zero produces the three stills. The next nine are one movie each.
/// Related movies share a solve when selected together.
pub fn movies(board: Board, jobs: std::ops::Range<usize>) -> Result<Vec<Scene>> {
    let mut out = Vec::new();
    let selected = |i: usize| jobs.contains(&i);
    if (1..=4).any(selected) {
        for (i, s) in visits(board)?.into_iter().enumerate() {
            if selected(i + 1) {
                out.push(s);
            }
        }
    }
    if (5..=6).any(selected) {
        for (i, s) in charge(board)?.into_iter().enumerate() {
            if selected(i + 5) {
                out.push(s);
            }
        }
    }
    for (i, rule) in [(7, false), (8, true)] {
        if selected(i) {
            out.push(restart(board, rule)?);
        }
    }
    if selected(9) {
        out.push(insert(board)?);
    }
    Ok(out)
}
