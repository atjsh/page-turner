//! Animated trace and readouts. Run power view prod2-sm --part 2/10.
use super::*;
use sim_core::draw::{HD, video};

/// When 3V3 comes up or how low it falls, the peak out of the cell, and what goes into the cell.
fn numbers(s: &Scene) -> [String; 3] {
    let t = &s.trace;
    let b = t.t_ms.partition_point(|&ms| ms <= s.window.1) - 1;
    let a = t.at(s.from).min(b);
    let least = |v: &[f64]| (a..=b).fold(a, |m, k| if v[k] < v[m] { k } else { m });
    let (low, into) = (least(&t.vdd_v), least(&t.cell_ma));
    let out = (a..=b).fold(a, |m, k| if t.cell_ma[k] > t.cell_ma[m] { k } else { m });
    // Leakage is far below a microampere, a pulse far above.
    let uc: f64 = (a + 1..=b)
        .filter(|&k| t.cell_ma[k] < -0.001)
        .map(|k| -t.cell_ma[k] * (t.t_ms[k] - t.t_ms[k - 1]))
        .sum();
    let pulse = if t.cell_ma[into] > -0.001 {
        "no pulse".into()
    } else if uc < 0.05 {
        "under 0.1 uC".into()
    } else {
        format!("{uc:.1} uC pulse")
    };
    let steady = s.steady.map_or(0., |ms| -1000. * t.cell_ma[t.at(ms)]);
    let into = if steady > 0.05 {
        format!("Into cell  {pulse}, {steady:.1} uA leaks in on USB")
    } else {
        format!("Into cell  {pulse}")
    };
    if let [one, two] = s.settled[..] {
        let at = |(ms, when): (f64, &str)| format!("Cell {when}  {}", current(t.cell_ma[t.at(ms)]));
        return [at(one), at(two), into];
    }
    let first = if t.vdd_v[a] < 0.5 {
        let up = (a..=b).find(|&k| t.vdd_v[k] > POF).unwrap_or(b);
        format!("3V3 above {POF} V  at {:.2} ms", t.t_ms[up])
    } else {
        format!("Lowest 3V3  {:.2} V at {:.1} ms", t.vdd_v[low], t.t_ms[low])
    };
    let peak = format!(
        "Most out of cell  {} at {:.1} ms",
        current(t.cell_ma[out]),
        t.t_ms[out]
    );
    [first, peak, into]
}

fn current(ma: f64) -> String {
    if ma.abs() < 0.1 {
        let ua = if ma.abs() < 5e-5 { 0. } else { ma * 1000. };
        format!("{ua:+.1} uA")
    } else {
        format!("{ma:+.2} mA")
    }
}

fn frame(buf: &mut [u8], s: &Scene, t_now: f64) -> Result<()> {
    let root = BitMapBackend::with_buffer(buf, HD).into_drawing_area();
    root.fill(&WHITE)?;
    let (tr, w) = (&s.trace, s.window);
    let cz = |v: f64, e: f64| if v.abs() < e { 0. } else { v };
    let now = |v: &[f64]| sample(&tr.t_ms, v, t_now);
    let vdd = cz(now(&tr.vdd_v), 1e-4);
    let (ic, vb, vin) = (now(&tr.cell_ma), cz(now(&tr.vbus_v), 0.005), now(&tr.vin_v));
    let (ir, back, drain) = (now(&tr.reg_ma), now(&tr.reg_back_ma), now(&tr.discharge_ma));
    let slow = seconds_per_ms(w) * 1000.;
    let speed = if slow < 1.05 {
        "real time".into()
    } else if slow >= 10. {
        format!("{slow:.0}x slower")
    } else {
        format!("{slow:.1}x slower")
    };
    let note = s
        .now
        .iter()
        .rev()
        .find(|n| n.0 <= t_now)
        .map_or("", |n| n.1);
    root.draw(&Rectangle::new([(0, 0), (1920, 176)], PBG.filled()))?;
    put(&root, &s.title, (24, 38), 52, DARK, Left)?;
    put(&root, &speed, (1896, 38), 46, MUTED, Right)?;
    put(
        &root,
        &format!("t = {t_now:.2} ms"),
        (24, 98),
        52,
        BLUE,
        Left,
    )?;
    put(&root, note, (1896, 98), 48, ORANGE, Right)?;
    let mut case = format!("{}  |  cell {:.2} V, {} ohm", s.board.name, s.volt, s.ohm);
    if !s.about.is_empty() {
        case += &format!("  |  {}", s.about);
    }
    put(&root, &case, (24, 150), 36, DARK, Left)?;
    put(
        &root,
        "simulated, not measured",
        (1896, 150),
        34,
        MUTED,
        Right,
    )?;

    root.draw(&Rectangle::new([(0, 1012), (1920, 1080)], PBG.filled()))?;
    for (k, line) in numbers(s).iter().enumerate() {
        let (x, h) = [(24, Left), (900, Center), (1896, Right)][k];
        put(&root, line, (x, 1046), 36, DARK, h)?;
    }

    let (left, right) = root.margin(180, 72, 12, 16).split_horizontally(1210);
    draw_panels(
        &left,
        &[(tr, "", BLUE)],
        "",
        w,
        PanelMode::Video {
            cursor: t_now,
            reg_input: s.input,
        },
    )?;

    let (lx, rx, mx) = (170, 495, 332);
    let slide = now(&tr.slide_ma);
    // What reaches 3V3 through the XC8110 or the MOSFET. Its input capacitor and own current are not part of it.
    let (pass, body) = (now(&tr.pass_ma), now(&tr.body_ma));
    let through = pass + body - now(&tr.back_ma);
    let feed = now(&tr.feed_v);
    let flow_color = |ma: f64, forward: RGBColor| {
        if ma < -0.001 {
            RED
        } else if ma > 0.001 {
            forward
        } else {
            MUTED
        }
    };
    let (c_col, s_col, t_col) = (
        flow_color(ic, BLUE),
        flow_color(slide, BLUE),
        flow_color(through, BLUE),
    );
    // After the plug is out the regulator lives on the capacitor at its input for a while.
    let fed = ir > 0.001 && vb > vin;
    let f_col = if fed { GREEN } else { MUTED };
    let (u_in, u_out) = (ir - back, ir - back - drain);
    let (i_col, u_col) = (flow_color(u_in, GREEN), flow_color(u_out, GREEN));

    let (bg, bd) = (PBG.to_rgba(), GRID.stroke_width(3));
    bx(&right, (16, 8), (668, 816), bg, bd)?;
    put(&right, "Current path", (mx, 40), 40, DARK, Center)?;
    // The last piece belongs to the larger of the two.
    let last = if through.abs() >= u_out.abs() {
        t_col
    } else {
        u_col
    };
    let wires: [(&[(i32, i32)], RGBColor); 7] = [
        (&[(lx, 172), (lx, 212)], c_col),
        (&[(lx, 268), (lx, 308)], s_col),
        (&[(lx, 418), (lx, 580), (mx, 580)], t_col),
        (&[(rx, 172), (rx, 212)], f_col),
        (&[(rx, 268), (rx, 308)], i_col),
        (&[(rx, 418), (rx, 580), (mx, 580)], u_col),
        (&[(mx, 576), (mx, 640)], last),
    ];
    for (pts, col) in wires {
        let sw = if col == MUTED { 4 } else { 9 };
        right.draw(&PathElement::new(pts.to_vec(), col.stroke_width(sw)))?;
    }
    let arrows = [
        (lx, [204, 180], c_col),
        (lx, [300, 276], s_col),
        (lx, [456, 430], t_col),
        (rx, [204, 180], f_col),
        (rx, [300, 276], i_col),
        (rx, [456, 430], u_col),
    ];
    for (x, [down, up], col) in arrows.into_iter().filter(|a| a.2 != MUTED) {
        let (y, d) = if col == RED { (up, -1) } else { (down, 1) };
        let tri = vec![(x, y), (x - 13, y - d * 20), (x + 13, y - d * 20)];
        right.draw(&Polygon::new(tri, col.filled()))?;
    }

    // The MOSFET's channel is on as long as its gate, the 5V pad, is low enough, also without a current. Until then
    // the current takes its body diode.
    let (circuit, on) = match s.board.blocker {
        Blocker::Lp0701 { vth, .. } => ("MOSFET", vdd.max(feed) - vb > vth),
        _ => ("XC8110 + 1 uF", pass > 0.001),
    };
    let state = if t_col == RED {
        "REVERSE"
    } else if body > pass.abs().max(0.001) {
        "BODY DIODE"
    } else if on {
        "ON"
    } else if vdd > feed + 0.01 {
        "BLOCKS"
    } else {
        "OFF"
    };
    // The word goes with the arrow below the box.
    let reg = match u_col {
        RED if back > drain => "BACKWARDS",
        RED => "DRAINS",
        GREEN => "SUPPLY",
        _ => "OFF",
    };
    let store = match slide - ic {
        c if c.abs() < 5e-5 => "Capacitor idle".into(),
        c if c > 0. => format!("Cap. gives {}", &current(c)[1..]),
        c => format!("Cap. takes {}", &current(c)[1..]),
    };
    let texts = [
        current(ic),
        format!("{vb:.2} V"),
        format!("{vdd:.2} V"),
        current(through),
        current(u_out),
        format!("Its input {vin:.2} V"),
    ];
    let cell = format!("Cell {:.2} V", s.volt);
    let ch_c = if vdd < POF { RED } else { DARK };
    let boxes = [
        (
            lx,
            68,
            290,
            104,
            &*cell,
            &*texts[0],
            c_col,
            ic.abs() > 0.001,
        ),
        (lx, 212, 290, 56, "", &*store, DARK, false),
        (
            lx,
            308,
            290,
            110,
            circuit,
            state,
            t_col,
            through.abs() > 0.001,
        ),
        (lx, 464, 290, 58, "", &*texts[3], t_col, false),
        (rx, 68, 310, 104, "5V pad", &*texts[1], f_col, fed),
        (rx, 212, 310, 56, "", &*texts[5], DARK, false),
        (
            rx,
            308,
            310,
            110,
            "XIAO regulator",
            reg,
            u_col,
            u_out.abs() > 0.001,
        ),
        (rx, 464, 310, 58, "", &*texts[4], u_col, false),
        (
            mx,
            640,
            450,
            120,
            "3V3: chip and capacitors",
            &*texts[2],
            ch_c,
            vdd < POF,
        ),
    ];
    for (cx, y0, bw, bh, name, sub, col, act) in boxes {
        let (p, q) = ((cx - bw / 2, y0), (cx + bw / 2, y0 + bh));
        let fill = if act { col.mix(0.12) } else { WHITE.to_rgba() };
        bx(
            &right,
            p,
            q,
            fill,
            col.stroke_width(if act { 5 } else { 2 }),
        )?;
        if name.is_empty() {
            let size = if col == DARK { 30 } else { 40 };
            put(&right, sub, (cx, y0 + bh / 2), size, col, Center)?;
        } else {
            put(&right, name, (cx, y0 + bh / 2 - 24), 36, DARK, Center)?;
            put(&right, sub, (cx, y0 + bh / 2 + 22), 40, col, Center)?;
        }
    }
    Ok(root.present()?)
}

pub(super) fn seconds_per_ms(w: (f64, f64)) -> f64 {
    let span = w.1 - w.0;
    if span > 12.8 { 16. / span } else { 1.25 }
}

pub(super) fn render_video(out: &Path, scene: &Scene) -> Result<()> {
    let w = scene.window;
    let n = ((w.1 - w.0) * seconds_per_ms(w) * 30.).round().max(1.) as usize;
    video(out, HD, 30, n, |buf, f| {
        let frac = f as f64 / n.saturating_sub(1).max(1) as f64;
        frame(buf, scene, w.0 + frac * (w.1 - w.0))
    })
}
