//! What a cell gives before the board stops. Run cargo test -p sim-core cells.
//! Points read from published discharge curves with pulses: mAh taken, volts at rest, ohms for the pulse.

pub struct Cell {
    pub name: &'static str,
    points: &'static [(f64, f64, f64)],
}
/// Energizer CR2032 datasheet: 0.29 mA steady, pulses of 6.8 mA for 2 s.
pub static CR2032: Cell = Cell {
    name: "CR2032",
    points: &[
        (0., 2.93, 13.),
        (50., 2.93, 15.),
        (100., 2.93, 19.),
        (125., 2.915, 24.),
        (150., 2.90, 32.),
        (165., 2.885, 38.),
        (175., 2.86, 55.),
        (180., 2.83, 90.),
        (183., 2.81, 120.),
        (193., 2.70, 200.),
        (200., 2.60, 300.),
        (215., 2.00, 500.),
    ],
};
/// Energizer CR2450 datasheet: 0.39 mA steady, pulses of 9 mA for 2 s.
pub static CR2450: Cell = Cell {
    name: "CR2450",
    points: &[
        (0., 2.95, 10.),
        (100., 2.94, 11.),
        (200., 2.94, 13.),
        (300., 2.92, 30.),
        (350., 2.915, 40.),
        (400., 2.90, 58.),
        (450., 2.895, 90.),
        (483., 2.89, 120.),
        (515., 2.83, 172.),
        (560., 2.68, 260.),
        (600., 2.54, 400.),
        (620., 2.00, 600.),
    ],
};
/// Jauch CR2477 datasheet.
pub static CR2477: Cell = Cell {
    name: "CR2477",
    points: &[
        (0., 3.05, 18.),
        (180., 3.05, 18.),
        (360., 3.03, 20.),
        (540., 3.00, 26.),
        (630., 2.98, 37.),
        (720., 2.96, 52.),
        (810., 2.93, 78.),
        (870., 2.90, 97.),
        (950., 2.80, 150.),
        (1000., 2.60, 250.),
        (1060., 2.00, 500.),
    ],
};
/// Two Energizer EN92 AAA in series count as one cell of this kind. Sketched from its 10 mA curve.
pub static AAA: Cell = Cell {
    name: "pair of AAA",
    points: &[
        (0., 3.10, 0.4),
        (120., 2.84, 0.5),
        (240., 2.70, 0.6),
        (480., 2.54, 0.7),
        (720., 2.42, 0.8),
        (960., 2.20, 1.0),
        (1080., 2.04, 1.4),
        (1200., 1.70, 2.5),
    ],
};

/// Equal cells side by side, each behind its own diode (BAT85S) or MOSFET.
#[derive(Clone, Copy)]
pub struct Pack {
    pub cell: &'static Cell,
    pub count: u32,
    pub mosfet: bool,
}
impl Pack {
    /// Volts lost at this current per cell. The diode is the typical one of supply::Pair, the MOSFET has 2 ohm.
    fn lost(&self, ma: f64) -> f64 {
        if self.mosfet {
            0.002 * ma
        } else {
            0.0262 * (1. + ma / 210e-6).ln() + 0.0024 * ma
        }
    }
    /// mAh of each cell until `load_ma` for all of them pulls the board down to `lowest` volts.
    pub fn usable(&self, load_ma: f64, lowest: f64) -> f64 {
        let ma = load_ma / f64::from(self.count);
        let spare = |p: (f64, f64, f64)| p.1 - p.2 * ma / 1e3 - self.lost(ma) - lowest;
        if spare(self.cell.points[0]) <= 0. {
            return 0.;
        }
        for w in self.cell.points.windows(2) {
            let (a, b) = (spare(w[0]), spare(w[1]));
            if b <= 0. {
                return w[0].0 + (w[1].0 - w[0].0) * a / (a - b);
            }
        }
        self.cell.points[self.cell.points.len() - 1].0
    }
    /// Mean volts at the board while the cells give `mah` each at a small current.
    pub fn volt(&self, mah: f64) -> f64 {
        let (mut sum, mut last) = (0., self.cell.points[0]);
        for &p in &self.cell.points[1..] {
            let end = p.0.min(mah);
            if end <= last.0 {
                break;
            }
            let v = last.1 + (p.1 - last.1) * (end - last.0) / (p.0 - last.0);
            sum += (end - last.0) * (last.1 + v) / 2.;
            last = (end, v, 0.);
        }
        sum / last.0.max(1.) - self.lost(0.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PAIR: Pack = Pack {
        cell: &CR2032,
        count: 2,
        mosfet: false,
    };
    /// Nordic and Energizer white paper: 190 to 200 mAh to 2.0 V with 10 mA pulses of 1 ms, 175 to 185 with 30 mA.
    #[test]
    fn a_cr2032_gives_what_nordic_and_energizer_measured() {
        let one = Pack {
            count: 1,
            mosfet: true,
            ..PAIR
        };
        // Our table comes from pulses of 2 s, which strain the cell more than theirs.
        assert!(
            (175. ..200.).contains(&one.usable(10., 2.)),
            "{}",
            one.usable(10., 2.)
        );
        assert!(
            (120. ..185.).contains(&one.usable(30., 2.)),
            "{}",
            one.usable(30., 2.)
        );
        assert!((180. ..200.).contains(&PAIR.usable(6.3, 1.9)));
    }
    #[test]
    fn more_cells_lower_limits_and_mosfets_give_more() {
        let base = PAIR.usable(6.3, 1.9);
        assert!(PAIR.usable(6.3, 2.1) < base && PAIR.usable(6.3, 1.75) > base);
        assert!(
            Pack {
                mosfet: true,
                ..PAIR
            }
            .usable(6.3, 1.9)
                > base
        );
        assert!(Pack { count: 1, ..PAIR }.usable(6.3, 1.9) < base);
        for (cell, least, most) in [(&CR2450, 480., 560.), (&CR2477, 900., 1000.)] {
            let mah = Pack { cell, ..PAIR }.usable(6.3, 1.9);
            assert!((least..most).contains(&mah), "{} {mah}", cell.name);
        }
        let v = PAIR.volt(base);
        assert!((2.65..2.80).contains(&v), "{v}");
    }
}
