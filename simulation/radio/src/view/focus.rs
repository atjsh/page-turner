//! Select the time window around a press. Run radio view <run>.
use super::*;
/// The window around a press and `more` presses on either side.
pub(super) fn focus(
    run: &RunData,
    matched: &[Option<usize>],
    name: &str,
    title: &'static str,
    tap: usize,
    more: usize,
    median: f64,
) -> Focus {
    let (press, key) = run.presses[tap];
    let arrival = |i: usize| matched[i].map(|r| run.reports[r].0);
    let (first, last) = (
        tap.saturating_sub(more),
        (tap + more).min(matched.len() - 1),
    );
    let mut start = run.presses[first].0;
    // Presses that arrive in the window belong into it as well.
    while let Some(i) =
        (0..first).find(|&i| run.presses[i].0 < start && arrival(i).is_some_and(|t| t >= start))
    {
        start = run.presses[i].0;
    }
    let start = (start - 20.0).max(0.0);
    let window = arrival(last).map_or(0.0, |d| d + 20.0).max(start + 120.0);
    // Every arrival in the window shows its delay, and every press inside the window also arrives in it.
    let delays: Vec<(f64, f64)> = (0..matched.len())
        .filter_map(|i| arrival(i).map(|t| (t, run.presses[i].0)))
        .filter(|&(t, p)| t >= start && p <= window)
        .map(|(t, p)| (t, t - p))
        .collect();
    let end = delays.iter().fold(window, |m, d| m.max(d.0 + 20.0));

    // The host reports interval (1.25 ms units), latency and timeout.
    let units = run.param_updates.iter().rfind(|u| u.0 <= press);
    let mut units = units.map_or("", |u| &u.1).split_whitespace();
    let interval = units.next().and_then(|v| v.parse().ok()).unwrap_or(0.0) * 1.25;
    let skips = units.nth(1).unwrap_or("0");
    let heard: Vec<bool> = run
        .events
        .iter()
        .filter(|e| e.address != ADVERTISING)
        .map(|e| e.heard)
        .collect();
    let slowest = (0..matched.len()).filter_map(|i| arrival(i).map(|t| t - run.presses[i].0));
    let lost = matched.iter().filter(|m| m.is_none()).count();
    let unheard = heard.iter().filter(|h| !**h).count();
    Focus {
        title,
        which: if more > 0 { "median press " } else { "" },
        start,
        end,
        press,
        down: arrival(tap),
        key,
        delays,
        case: format!("{name}  |  {interval:.1} ms interval, may skip {skips}"),
        numbers: [
            format!(
                "Median {median:.1} ms, slowest {:.1} ms",
                slowest.fold(0.0, f64::max)
            ),
            format!(
                "{} of {} presses arrived",
                matched.len() - lost,
                matched.len()
            ),
            format!(
                "Keyboard heard nothing in {unheard} of {} events, {:.0} %",
                heard.len(),
                100.0 * unheard as f64 / heard.len().max(1) as f64
            ),
        ],
    }
}

/// Maximum 100x slow motion and a 16 s movie.
pub(super) fn slower(f: &Focus) -> f64 {
    (16_000.0 / (f.end - f.start)).min(100.0)
}

pub(super) fn render_mp4(path: &Path, run: &RunData, f: &Focus) -> Result<()> {
    let per_ms = slower(f) * 0.03;
    video(
        path,
        HD,
        30,
        ((f.end - f.start) * per_ms) as usize,
        |buf, i| {
            let root = BitMapBackend::with_buffer(buf, HD).into_drawing_area();
            draw_window(&root, run, f, Some(f.start + i as f64 / per_ms))?;
            root.present()?;
            Ok(())
        },
    )
}
