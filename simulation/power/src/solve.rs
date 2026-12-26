use crate::circuit::END;
use anyhow::{Context, Result, bail};
use dune_raw::Rawfile;
use std::process::{Command, Stdio};

#[derive(Clone, Debug)]
pub struct Trace {
    pub t_ms: Vec<f64>,
    /// Cell current in mA; positive is out of the cell, negative is into the cell.
    pub cell_ma: Vec<f64>,
    pub vdd_v: Vec<f64>,
    pub vbus_v: Vec<f64>,
    /// Regulator-to-VDD current in mA (present when solved with extra view saves).
    pub reg_ma: Option<Vec<f64>>,
}

fn find_col<'a>(plot: &'a dune_raw::Plot, names: &[&str]) -> Option<&'a [f64]> {
    names.iter().find_map(|n| plot.real_values(n))
}

pub fn solve(body: &str) -> Result<Trace> {
    let dir = tempfile::tempdir().context("failed to create temp directory for ngspice")?;
    let cir_path = dir.path().join("m.cir");
    let raw_path = dir.path().join("t.raw");
    std::fs::write(&cir_path, body).context("failed to write ngspice deck")?;

    let out = Command::new("ngspice")
        .args(["-n", "-b", "-r", "t.raw", "m.cir"])
        .env("OMP_NUM_THREADS", "1")
        .current_dir(dir.path())
        .stdin(Stdio::null())
        .output()
        .context("failed to launch ngspice from PATH")?;

    let stderr = String::from_utf8_lossy(&out.stderr);
    if !raw_path.exists() || stderr.contains("non-increasing") {
        bail!("{}", stderr.chars().take(300).collect::<String>());
    }

    let raw = Rawfile::read_from(&raw_path)
        .map_err(|e| anyhow::anyhow!("rawfile parse error ({e}): {stderr}"))?;
    let plot = raw
        .plots
        .first()
        .context("ngspice rawfile contained no plots")?;

    let time_s = find_col(plot, &["time"]).context("missing time column in rawfile")?;
    let i_vbat =
        find_col(plot, &["i(vbat)", "vbat#branch"]).context("missing i(vbat) column in rawfile")?;
    let vdd = find_col(plot, &["v(vdd)", "vdd"]).context("missing v(vdd) column in rawfile")?;
    let vbus = find_col(plot, &["v(vbus)", "vbus"]).context("missing v(vbus) column in rawfile")?;

    let t_ms: Vec<f64> = time_s.iter().map(|v| v * 1000.).collect();
    if t_ms.last().copied().unwrap_or(0.) < END - 0.01 {
        bail!("stopped at {:?} ms", t_ms.last());
    }

    let cell_ma: Vec<f64> = i_vbat.iter().map(|v| -1000. * v).collect();
    let vdd_v = vdd.to_vec();
    let vbus_v = vbus.to_vec();

    if cell_ma
        .iter()
        .chain(vdd_v.iter())
        .chain(vbus_v.iter())
        .any(|v| !v.is_finite())
    {
        bail!("non-finite");
    }

    // Exact regulator current (mA) from the Breg equation in circuit.rs.
    let reg_ma = find_col(plot, &["v(reg)", "reg"]).map(|reg| {
        vbus.iter()
            .zip(reg.iter())
            .map(|(&vb, &vr)| {
                let enable = ((vb - 1.1) * 20.0).clamp(0.0, 1.0);
                let i_a = (3.234 - vr).min((vb - vr) / 1.55).clamp(0.0, 0.15) * enable;
                i_a * 1000.0
            })
            .collect()
    });

    Ok(Trace {
        t_ms,
        cell_ma,
        vdd_v,
        vbus_v,
        reg_ma,
    })
}
