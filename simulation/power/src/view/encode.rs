use super::frame;
use crate::circuit::Case;
use crate::solve::Trace;
use anyhow::{Context, Result, bail};
use ffmpeg_sidecar::command::FfmpegCommand;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn seconds_per_ms(w: (f64, f64)) -> f64 {
    let span = w.1 - w.0;
    if span > 50. { 16. / span } else { 1.25 }
}

pub(super) fn render_video(
    out: &Path,
    tr: &Trace,
    case: &Case,
    title: &str,
    w: (f64, f64),
) -> Result<()> {
    let n = ((w.1 - w.0) * seconds_per_ms(w) * 30.).round().max(1.) as usize;
    let flags = "-f rawvideo -pix_fmt rgb24 -s 1920x1080 -r 30 -i pipe:0 -an -c:v libx264 -pix_fmt yuv420p -preset:v fast -crf:v 20 -movflags +faststart";
    let mut cmd = FfmpegCommand::new_with_path("ffmpeg");
    cmd.hide_banner()
        .overwrite()
        .args(flags.split_whitespace())
        .output(out);
    let mut child = cmd
        .spawn()
        .with_context(|| format!("ffmpeg failed: {}", out.display()))?;
    let (mut stdin, stderr) = (child.take_stdin().unwrap(), child.take_stderr().unwrap());
    let err_t = std::thread::spawn(move || io::read_to_string(stderr).unwrap_or_default());
    let mut buf = vec![0u8; 1920 * 1080 * 3];
    for f in 0..n {
        let frac = f as f64 / n.saturating_sub(1).max(1) as f64;
        frame(&mut buf, tr, case, title, w, w.0 + frac * (w.1 - w.0))?;
        stdin.write_all(&buf)?;
    }
    drop(stdin);
    let (log, st) = (err_t.join().unwrap_or_default(), child.wait()?);
    if !st.success() {
        bail!("ffmpeg failed for {} ({st}): {log}", out.display());
    }
    Ok(())
}
