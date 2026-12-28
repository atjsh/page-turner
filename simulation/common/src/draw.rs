//! Plotters primitives and the FFmpeg RGB stream. Run power view split-pair or radio view <run>.
use anyhow::{Context, Result, bail};
use ffmpeg_sidecar::command::FfmpegCommand;
use std::io::{self, Write};
use std::path::Path;

use plotters::style::text_anchor::{HPos, Pos, VPos};
use plotters::{coord::Shift, prelude::*};

pub type Area<'a> = DrawingArea<BitMapBackend<'a>, Shift>;
pub const HD: (u32, u32) = (1920, 1080);

pub fn st(sz: i32, col: RGBColor, h: HPos, v: VPos) -> TextStyle<'static> {
    let font = FontDesc::new(FontFamily::SansSerif, f64::from(sz), FontStyle::Bold);
    TextStyle {
        font,
        color: col.to_backend_color(),
        pos: Pos::new(h, v),
    }
}

pub fn tf(sz: u32, c: RGBColor, h: HPos) -> TextStyle<'static> {
    st(sz as i32, c, h, VPos::Center)
}
pub fn put(a: &Area<'_>, s: &str, p: (i32, i32), sz: u32, c: RGBColor, h: HPos) -> Result<()> {
    a.draw(&Text::new(s, p, tf(sz, c, h)))?;
    Ok(())
}

pub fn bx(a: &Area<'_>, p: (i32, i32), q: (i32, i32), bg: RGBAColor, bd: ShapeStyle) -> Result<()> {
    a.draw(&Rectangle::new([p, q], bg.filled()))?;
    a.draw(&Rectangle::new([p, q], bd))?;
    Ok(())
}

/// Pixel-column min/max reduction so spikes survive downsampling.
pub fn decimate(
    t: &[f64],
    y: &[f64],
    (t0, t1): (f64, f64),
    sc: f64,
    bins: usize,
) -> Vec<(f64, f64)> {
    let lo = t.partition_point(|&v| v < t0).saturating_sub(1);
    let hi = t.partition_point(|&v| v <= t1).min(t.len());
    if hi.saturating_sub(lo) <= bins * 2 {
        return (lo..hi).map(|i| (t[i] * sc, y[i])).collect();
    }
    let (step, mut out, mut i) = ((t1 - t0).max(1e-9) / bins as f64, Vec::new(), lo);
    for b in 0..bins {
        let end = t0 + (b + 1) as f64 * step;
        let (mut mn, mut mx) = ((0., f64::INFINITY), (0., f64::NEG_INFINITY));
        while i < hi && t[i] <= end {
            let p = (t[i] * sc, y[i]);
            (mn, mx) = (
                if p.1 < mn.1 { p } else { mn },
                if p.1 > mx.1 { p } else { mx },
            );
            i += 1;
        }
        if mn.1.is_finite() {
            out.extend(if mn.0 <= mx.0 { [mn, mx] } else { [mx, mn] });
        }
    }
    out
}

pub fn sample(t: &[f64], y: &[f64], q: f64) -> f64 {
    let i = t.partition_point(|&v| v < q).clamp(1, t.len() - 1);
    let f = ((q - t[i - 1]) / (t[i] - t[i - 1]).max(1e-12)).clamp(0., 1.);
    y[i - 1] + f * (y[i] - y[i - 1])
}

/// Stream RGB frames in order. Drain diagnostics concurrently and always reap the encoder.
pub fn video(
    out: &Path,
    size: (u32, u32),
    fps: u32,
    frames: usize,
    mut frame: impl FnMut(&mut [u8], usize) -> Result<()>,
) -> Result<()> {
    anyhow::ensure!(frames > 0 && fps > 0, "empty movie");
    let flags = format!(
        "-v error -f rawvideo -pix_fmt rgb24 -s {}x{} -r {fps} -i pipe:0 -an -c:v libx264 -threads 2 -pix_fmt yuv420p -preset:v fast -crf:v 20 -movflags +faststart",
        size.0, size.1
    );
    let mut cmd = FfmpegCommand::new_with_path("ffmpeg");
    cmd.hide_banner()
        .overwrite()
        .args(flags.split_whitespace())
        .output(out);
    let mut child = cmd
        .spawn()
        .with_context(|| format!("ffmpeg failed: {}", out.display()))?;
    let (mut stdin, stderr) = (
        child.take_stdin().context("ffmpeg stdin")?,
        child.take_stderr().context("ffmpeg stderr")?,
    );
    let err_t = std::thread::spawn(move || io::read_to_string(stderr).unwrap_or_default());
    let mut buf = vec![0u8; (size.0 * size.1) as usize * 3];
    let rendered = (0..frames).try_for_each(|f| -> Result<()> {
        frame(&mut buf, f)?;
        stdin.write_all(&buf)?;
        Ok(())
    });
    drop(stdin);
    let (log, st) = (err_t.join().unwrap_or_default(), child.wait()?);
    if !st.success() {
        bail!("ffmpeg failed for {} ({st}): {log}", out.display());
    }
    rendered
}

pub fn folder(name: &str, fault: bool) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../var/view")
        .join(if fault {
            format!("{name}-fault")
        } else {
            name.to_owned()
        })
}
