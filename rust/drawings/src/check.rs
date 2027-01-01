//! Holds every figure of a drawing against the lines that the model itself gives, and adds up the chains.
use crate::figure::{Figure, Mark, mm};
use crate::model::P2;
use anyhow::{Result, ensure};

const NEAR: f64 = 0.006;

/// How far a place is from a line.
pub fn off(p: P2, [a, b]: [P2; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1])
        / (d[0] * d[0] + d[1] * d[1]).max(1e-12))
    .clamp(0., 1.);
    (a[0] + d[0] * t - p[0]).hypot(a[1] + d[1] * t - p[1])
}

/// The chains of all drawings: the figures in a row, and last their sum.
pub fn all(figures: &[Figure]) -> Result<Vec<Vec<String>>> {
    let (mut chains, mut wrong) = (Vec::new(), Vec::new());
    for f in figures {
        match figure(f) {
            Ok(c) => chains.extend(c),
            Err(e) => wrong.push(e.to_string()),
        }
        // Rows for a phone say nothing new, but their ends have to be on lines too.
        wrong.extend((f.rows.iter()).filter_map(|r| figure(r).err().map(|e| e.to_string())));
    }
    ensure!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(chains)
}

fn figure(f: &Figure) -> Result<Vec<Vec<String>>> {
    let closed: Vec<Vec<P2>> = f
        .seen
        .faces
        .iter()
        .map(|l| [&l.points[..], &l.points[..1]].concat())
        .collect();
    let mut lines: Vec<&[P2]> = f.seen.lines.iter().chain(&closed).map(|l| &l[..]).collect();
    for m in &f.marks {
        match m {
            Mark::Steps { at, .. } => {
                for &p in at {
                    let far = lines
                        .iter()
                        .flat_map(|l| l.windows(2))
                        .map(|w| off(p, [w[0], w[1]]))
                        .fold(f64::MAX, f64::min);
                    ensure!(
                        far < 0.04,
                        "{}: {p:.2?} is {far:.3} from every line",
                        f.name
                    );
                }
            }
            Mark::Ghost(l) | Mark::Area(l) => lines.push(l),
            _ => {}
        }
    }
    let points: Vec<P2> = lines.into_iter().flatten().copied().collect();
    let mut wrong = Vec::new();
    for d in &f.dims {
        let (i, _) = d.side.axis();
        for (end, middle) in d.ends.into_iter().zip(d.middle) {
            let held = if middle {
                // Something has its two sides at the same distance from there.
                let close: Vec<&P2> = points
                    .iter()
                    .filter(|p| (p[1 - i] - end[1 - i]).abs() < 15. && (p[i] - end[i]).abs() < 30.)
                    .collect();
                close.iter().filter(|p| p[i] < end[i] - 0.2).any(|p| {
                    close.iter().any(|q| {
                        (p[i] + q[i] - 2. * end[i]).abs() < 2. * NEAR
                            && (p[1 - i] - q[1 - i]).abs() < 0.1
                    })
                })
            } else {
                points.iter().any(|p| (p[i] - end[i]).abs() < NEAR)
            };
            let close = points
                .iter()
                .map(|p| p[i] - end[i])
                .min_by(|a, b| a.abs().total_cmp(&b.abs()))
                .unwrap_or(f64::MAX);
            if !held {
                wrong.push(format!(
                    "{}: nothing is at the end {end:.3?} of {}, the next place is {close:.3} away",
                    f.name, d.text
                ));
            }
        }
    }
    ensure!(wrong.is_empty(), "{}", wrong.join("\n"));
    chains(f)
}

fn chains(f: &Figure) -> Result<Vec<Vec<String>>> {
    let mut out = Vec::new();
    for upright in [0, 1] {
        let mut all: Vec<(f64, f64, &str)> = (f.dims.iter().filter(|d| d.side.axis().0 == upright))
            .map(|d| {
                (
                    d.ends[0][upright].min(d.ends[1][upright]),
                    d.ends[0][upright].max(d.ends[1][upright]),
                    &d.text[..],
                )
            })
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(low, high, sum) in &all {
            let (mut at, mut row) = (low, Vec::new());
            while at < high - NEAR {
                let next = all.iter().filter(|d| {
                    (d.0 - at).abs() < NEAR && d.1 < high + NEAR && (d.0, d.1) != (low, high)
                });
                let Some(&(_, end, text)) = next.max_by(|a, b| a.1.total_cmp(&b.1)) else {
                    break;
                };
                row.push(text.to_string());
                at = end;
            }
            if row.len() > 1 && at > high - NEAR {
                let total: f64 = row
                    .iter()
                    .map(|t| t.parse::<f64>().unwrap_or(f64::NAN))
                    .sum();
                ensure!(
                    mm(total) == sum,
                    "{}: {row:?} are {total:.2}, not {sum}",
                    f.name
                );
                row.push(sum.into());
                out.push(row);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure::{Side::*, words};
    use crate::model::{Model, Part};
    use crate::view::TOP;
    use std::sync::Arc;

    /// A box of 30 x 20 x 10, seen from above.
    fn plate() -> Figure {
        let points = (0..8).map(|i| {
            [
                30. * (i & 1) as f64,
                10. * (i & 2) as f64,
                2.5 * (i & 4) as f64,
            ]
        });
        let corners = [
            0, 2, 1, 1, 2, 3, 4, 5, 6, 5, 7, 6, 0, 1, 4, 1, 5, 4, 2, 6, 3, 3, 6, 7, 0, 4, 2, 2, 4,
            6, 1, 3, 5, 3, 7, 5,
        ];
        let part = Part::new("Plate".into(), points.collect(), corners.to_vec());
        let m = Model {
            parts: vec![Arc::new(part)],
        };
        let f = Figure::view(&m, "plate", words("Top", "윗면"), 1., TOP, &["Plate"]).unwrap();
        f.draw().unwrap()
    }

    #[test]
    fn a_length_ends_on_lines_of_the_model() {
        let mut f = plate();
        f.dim(Below, [0., 0., 0.], [30., 0., 0.]);
        f.middle(Left, [0., 0., 0.], [0., 10., 0.], 1.);
        assert!(figure(&f).is_ok());
        f.dim(Above, [0., 20., 0.], [29.98, 20., 0.]);
        assert!(figure(&f).is_err());
    }

    #[test]
    fn a_middle_has_two_sides() {
        let mut f = plate();
        f.middle(Left, [0., 0., 0.], [0., 10.1, 0.], 1.);
        assert!(figure(&f).is_err());
    }

    #[test]
    fn chains_add_up() {
        let mut f = plate();
        f.dim(Below, [0., 0., 0.], [10.004, 0., 0.]);
        f.dim(Below, [10.004, 0., 0.], [30., 0., 0.]);
        f.dim(Below, [0., 0., 0.], [30., 0., 0.]);
        assert_eq!(chains(&f).unwrap(), [["10.00", "20.00", "30.00"]]);
        // Each is rounded rightly, but together they are 30.01.
        f.dims[0].ends[1][0] = 10.006;
        f.dims[1].ends[0][0] = 10.006;
        f.dims[0].text = "10.01".into();
        assert!(chains(&f).is_err());
    }
}
