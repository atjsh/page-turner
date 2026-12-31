//! The print files that all keyboards share, in hardware/keyboard/stl, and the check that every print goes through.
use crate::{board, covers, keys::Key};
use anyhow::Result;
use cad::{
    sweep::{Report, high, low},
    walls::{self, Grid},
    *,
};
use std::path::{Path, PathBuf};

/// Name of the print of the power slider.
pub const SLIDER: &str = "power-slider";
/// Name of the print of a shared cover.
pub fn cover(key: &Key) -> String {
    format!("cover-{}", key.cap)
}

pub fn path(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("stl");
    folder.join(format!("{name}.stl"))
}

/// The shared parts by file name, as installed, each resting on z = 0.
pub fn shared() -> Parts {
    let covers = covers::SHARED.map(|(name, ..)| (format!("cover-{name}"), covers::print(name)));
    let slider = (SLIDER.to_owned(), board::slider_print());
    [slider].into_iter().chain(covers).collect()
}

/// A published file is one closed solid without thin walls, large enough to print and the same as `drawn`. The
/// walls are measured along axes that lean by `tilt` degrees about x. Gives the solid if it is sound.
pub fn check(path: &Path, drawn: &M, tilt: f64) -> Result<(Report, Option<M>)> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let mut report = Report::new(name);
    let grid = Grid {
        tilt,
        step: 0.10,
        slope: 0.085,
        least: 0.9999,
    };
    match walls::check(path, &grid) {
        Err(fault) => report.faults.push(fault.to_string()),
        Ok((shell, _)) => {
            let [x, y, z] = shell.size;
            report.what += &format!(
                ": 1 closed oriented shell, {} triangles, {x:.3} x {y:.3} x {z:.3} mm, {:.5} cm3",
                shell.count(),
                shell.volume / 1000.
            );
        }
    }
    let part = match read(path) {
        Ok(part) if part.status().is_ok() && part.decompose().len() == 1 => part,
        Ok(_) => {
            report.expect(false, "not one closed solid");
            return Ok((report, None));
        }
        Err(fault) => {
            report.expect(false, format!("{fault:#}"));
            return Ok((report, None));
        }
    };
    let (from, to) = (low(&part)?, high(&part)?);
    // Every print must fit one of the two smallest sizes of the maker.
    let mut size = [0, 1, 2].map(|k| to[k] - from[k]);
    size.sort_by(f64::total_cmp);
    let [w, _, h] = size;
    report.expect(
        w >= 5. || (w >= 2. && h >= 10.),
        format!("too small: {size:.2?}"),
    );
    let ends = [(from, low(drawn)?), (to, high(drawn)?)];
    let near = ends
        .iter()
        .all(|(a, b)| (0..3).all(|k| (a[k] - b[k]).abs() < 2e-5));
    report.expect(near, "other bounds than drawn");
    let apart = (drawn - &part).volume().abs() + (&part - drawn).volume().abs();
    report.expect(
        apart < 0.02,
        format!("{apart:.3} mm³ apart from the drawn part"),
    );
    Ok((report, Some(part)))
}

/// Checks the shared prints of a case with these keys.
pub fn check_shared<'a>(keys: impl Iterator<Item = &'a Key>) -> Result<Vec<Report>> {
    let covers = keys.filter(|k| k.cover() && !k.cap.is_empty()).map(cover);
    let used: Vec<_> = covers.chain([SLIDER.to_owned()]).collect();
    let parts = shared().into_iter().filter(|(name, _)| used.contains(name));
    let reports = parts.map(|(name, q)| Ok(check(&path(&name), &q, 0.)?.0));
    reports.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_on_the_bed() {
        for (name, q) in shared() {
            assert!(low(&q).unwrap()[2].abs() < 1e-9, "{name}");
        }
    }

    #[test]
    fn notices_an_old_file() {
        let (folder, drawn) = (tempfile::tempdir().unwrap(), board::slider_print());
        let file = folder.path().join("part.stl");
        let faults = |q: &M| {
            write(&file, q).unwrap();
            check(&file, &drawn, 0.).unwrap().0.faults.join(", ")
        };
        assert_eq!(faults(&drawn), "");
        assert!(faults(&drawn.translate(0., 0., 0.001)).contains("other bounds"));
        // The slider before its corner was cut.
        let corner = block(-5.20, -4.60, 0., 1., 5., 5.60);
        assert!(faults(&(&drawn + &corner)).contains("apart from the drawn part"));
    }
}
