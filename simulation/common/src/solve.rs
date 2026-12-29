//! Batch ngspice driver and raw data extraction. Run power check.
use anyhow::{Context, Result, bail, ensure};
use dune_raw::Rawfile;
use std::process::{Command, Stdio};

/// One ngspice run. Times in ms, currents in mA.
#[derive(Clone, Debug)]
pub struct Trace {
    pub t_ms: Vec<f64>,
    /// Positive is out of the cell, negative is into the cell.
    pub cell_ma: Vec<f64>,
    pub other_ma: Option<Vec<f64>>,
    /// Through the slider. The rest of the cell's current goes to the capacitor beside it.
    pub slide_ma: Vec<f64>,
    /// Behind the slider, at the input of the XC8110 or the MOSFET.
    pub feed_v: Vec<f64>,
    /// Through the XC8110 or the MOSFET's channel to 3V3.
    pub pass_ma: Vec<f64>,
    /// Through the MOSFET's body diode to 3V3.
    pub body_ma: Vec<f64>,
    /// Leakage from 3V3 back to the slider.
    pub back_ma: Vec<f64>,
    pub vdd_v: Vec<f64>,
    pub vbus_v: Vec<f64>,
    /// U6's input and enable, which the XIAO ties together.
    pub vin_v: Vec<f64>,
    /// U6 to 3V3.
    pub reg_ma: Vec<f64>,
    /// 3V3 back into U6's input.
    pub reg_back_ma: Vec<f64>,
    /// U6's output discharge.
    pub discharge_ma: Vec<f64>,
}

impl Trace {
    /// First index at or after `ms`.
    pub fn at(&self, ms: f64) -> usize {
        self.t_ms
            .partition_point(|&t| t < ms)
            .min(self.t_ms.len() - 1)
    }

    /// Charge into the cell in uC and peak reverse current in uA.
    pub fn charge_into_cell(&self) -> (f64, f64) {
        crate::charge(&self.t_ms, &self.cell_ma)
    }

    pub fn vdd_min(&self, from: f64, to: f64) -> f64 {
        self.vdd_v[self.at(from)..self.at(to)]
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
    }
}

pub struct RawPlot(dune_raw::Plot);

impl RawPlot {
    pub fn values(&self, name: &str) -> Result<&[f64]> {
        let plot = &self.0;
        let col = plot
            .real_values(name)
            .or_else(|| {
                [
                    format!("v({name})"),
                    format!("i({name})"),
                    format!("{name}#branch"),
                    format!("i({name}[i])"),
                ]
                .iter()
                .find_map(|n| plot.real_values(n))
            })
            .with_context(|| format!("missing column {name}"))?;
        ensure!(col.iter().all(|v| v.is_finite()), "non-finite {name}");
        Ok(col)
    }

    pub fn vec(&self, name: &str) -> Result<Vec<f64>> {
        Ok(self.values(name)?.to_vec())
    }

    pub fn scaled(&self, name: &str, k: f64) -> Result<Vec<f64>> {
        Ok(self.values(name)?.iter().map(|v| k * v).collect())
    }
}

pub fn raw(deck: &str) -> Result<RawPlot> {
    let dir = tempfile::tempdir().context("failed to create temp directory for ngspice")?;
    std::fs::write(dir.path().join("m.cir"), deck)?;
    let out = Command::new("ngspice")
        .args(["-n", "-b", "-r", "t.raw", "m.cir"])
        .env("OMP_NUM_THREADS", "1")
        .current_dir(dir.path())
        .stdin(Stdio::null())
        .output()
        .context("failed to launch ngspice from PATH")?;
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let path = dir.path().join("t.raw");
    if !out.status.success() || !path.exists() || err.contains("non-increasing") {
        bail!("{}", err.chars().take(300).collect::<String>());
    }
    let raw = Rawfile::read_from(&path).map_err(|e| anyhow::anyhow!("rawfile: {e}: {err}"))?;
    Ok(RawPlot(raw.plots.into_iter().next().context("no plots")?))
}

/// Between the slider and 3V3: the element and its current.
const PARTS: [(&str, &str); 3] = [
    ("Bpass", "@bpass[i]"),
    ("Dfet", "@dfet[id]"),
    ("Bback", "@bback[i]"),
];

fn has(circuit: &str, part: &str) -> bool {
    circuit.contains(&format!("\n{part} "))
}

/// Runs a circuit to `end_ms` with steps of at most `step_ms`. A run that the solver gives up is repeated with
/// a shorter step, then with a coarser current limit.
pub fn solve(circuit: &str, end_ms: f64, step_ms: f64) -> Result<Trace> {
    let (fine, coarse) = ("abstol=1n vntol=10u", "abstol=10n vntol=50u");
    let tries = [
        ("gear", fine, 1.),
        ("gear", fine, 0.1),
        ("gear maxord=2", coarse, 0.1),
        ("trap", coarse, 0.1),
    ];
    // Only the parts that this circuit has.
    let parts: String = PARTS
        .iter()
        .filter(|(name, _)| has(circuit, name))
        .map(|(_, current)| format!("{current} "))
        .collect();
    let mut last = Ok(());
    for (method, limits, share) in tries {
        let second = if has(circuit, "Vbat2") {
            " i(vbat2)"
        } else {
            ""
        };
        let deck = format!(
            "{circuit}.save i(vbat){second} @bsw[i] v(a) v(vdd) v(vbus) v(vin) @bdis[i] @breg[i] @brev[i] {parts}
.options method={method} reltol=.001 {limits} itl4=200 gmin=1e-13
.tran 50u {end_ms}m 0 {}m uic
.end",
            step_ms * share
        );
        match once(&deck, end_ms) {
            Ok(trace) => return Ok(trace),
            Err(e) => last = Err(e),
        }
    }
    last.and_then(|()| bail!("no run"))
}

fn once(deck: &str, end_ms: f64) -> Result<Trace> {
    let plot = raw(deck)?;
    let t_ms = plot.scaled("time", 1000.)?;
    let part = |(name, current): (&str, &str)| {
        if has(deck, name) {
            plot.scaled(current, 1000.)
        } else {
            Ok(vec![0.; t_ms.len()])
        }
    };
    let t = Trace {
        feed_v: plot.vec("a")?,
        pass_ma: part(PARTS[0])?,
        body_ma: part(PARTS[1])?,
        back_ma: part(PARTS[2])?,
        other_ma: has(deck, "Vbat2")
            .then(|| plot.scaled("vbat2", -1000.))
            .transpose()?,
        cell_ma: plot.scaled("vbat", -1000.)?,
        slide_ma: plot.scaled("@bsw", 1000.)?,
        vdd_v: plot.vec("vdd")?,
        vbus_v: plot.vec("vbus")?,
        vin_v: plot.vec("vin")?,
        reg_ma: plot.scaled("@breg", 1000.)?,
        reg_back_ma: plot.scaled("@brev", 1000.)?,
        discharge_ma: plot.scaled("@bdis", 1000.)?,
        t_ms,
    };
    if t.t_ms.last().copied().unwrap_or(0.) < end_ms - 0.01 {
        bail!("stopped at {:?} ms", t.t_ms.last());
    }
    Ok(t)
}
