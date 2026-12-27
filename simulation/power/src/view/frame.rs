use super::encode::seconds_per_ms;
use super::*;

/// When 3V3 comes up or how low it falls, the peak out of the cell, and what goes into the cell.
fn numbers(s: &Scene) -> [String; 3] {
    let t = &s.trace;
    let b = t.t_ms.partition_point(|&ms| ms <= s.window.1) - 1;
    let a = t.at(s.from).min(b);
    let least = |v: &[f64]| (a..=b).fold(a, |m, k| pick(v[k] < v[m], k, m));
    let (low, into) = (least(&t.vdd_v), least(&t.cell_ma));
    let out = (a..=b).fold(a, |m, k| pick(t.cell_ma[k] > t.cell_ma[m], k, m));
    let uc: f64 = (a + 1..=b)
        .map(|k| (-t.cell_ma[k]).max(0.) * (t.t_ms[k] - t.t_ms[k - 1]))
        .sum();
    let into = if t.cell_ma[into] > -5e-5 {
        "Into cell  nothing".into()
    } else if uc < 0.05 {
        "Into cell  under 0.1 uC".into()
    } else {
        format!(
            "Into cell  {uc:.1} uC, {:.2} mA at {:.1} ms",
            -t.cell_ma[into], t.t_ms[into]
        )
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
        let ua = pick(ma.abs() < 5e-5, 0., ma * 1000.);
        format!("{ua:+.1} uA")
    } else {
        format!("{ma:+.2} mA")
    }
}

pub(super) fn frame(buf: &mut [u8], s: &Scene, t_now: f64) -> Result<()> {
    let root = BitMapBackend::with_buffer(buf, (1920, 1080)).into_drawing_area();
    root.fill(&WHITE)?;
    let (tr, w) = (&s.trace, s.window);
    let cz = |v: f64, e: f64| if v.abs() < e { 0. } else { v };
    let now = |v: &[f64]| sample(&tr.t_ms, v, t_now);
    let vdd = cz(now(&tr.vdd_v), 1e-4);
    let (ic, vb, vin) = (now(&tr.cell_ma), cz(now(&tr.vbus_v), 0.005), now(&tr.vin_v));
    let (ir, drain) = (cz(now(&tr.reg_ma), 0.005), now(&tr.discharge_ma));
    let slow = seconds_per_ms(w) * 1000.;
    let speed = if slow < 1.05 {
        "real time".into()
    } else {
        pick(
            slow >= 10.,
            format!("{slow:.0}x slower"),
            format!("{slow:.1}x slower"),
        )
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
    draw_panels(&left, &[(tr, "", BLUE)], "", w, Some(t_now), 3, s.input)?;

    let (lx, rx, mx) = (170, 495, 332);
    let slide = now(&tr.slide_ma);
    let sign = |ma: f64| {
        [MUTED, BLUE, RED][if ma < -0.001 {
            2
        } else {
            usize::from(ma > 0.001)
        }]
    };
    let wide = |on: bool| pick(on, 9, 4);
    let (c_col, s_col) = (sign(ic), sign(slide));
    let (s_on, u_on, dr) = (slide > 0.001, ir > 0., drain > 0.05);
    // The XC8110 takes its own 3 uA from the cell while it keeps 3V3 off it.
    let blocks = s_on && vdd > s.volt + 0.01;
    // After the plug is out the regulator lives on the capacitor at its input for a while.
    let fed = u_on && vb > vin;
    let u_col = pick(dr, RED, pick(u_on, GREEN, MUTED));
    let f_col = pick(fed, GREEN, MUTED);

    let (bg, bd) = (PBG.to_rgba(), GRID.stroke_width(3));
    bx(&right, (16, 8), (668, 816), bg, bd)?;
    put(&right, "Current path", (mx, 40), 40, DARK, Center)?;
    let out = pick(blocks, MUTED, s_col);
    let wires: [Wire<'_>; 6] = [
        (&[(lx, 172), (lx, 212)], c_col, wide(c_col != MUTED)),
        (&[(lx, 268), (lx, 308)], s_col, wide(s_col != MUTED)),
        (
            &[(lx, 418), (lx, 580), (mx, 580), (mx, 640)],
            out,
            wide(out != MUTED),
        ),
        (&[(rx, 172), (rx, 212)], f_col, wide(fed)),
        (
            &[(rx, 268), (rx, 308)],
            pick(u_on, GREEN, MUTED),
            wide(u_on),
        ),
        (
            &[(rx, 418), (rx, 580), (mx, 580), (mx, 640)],
            u_col,
            wide(u_on || dr),
        ),
    ];
    for (pts, col, sw) in wires {
        right.draw(&PathElement::new(pts.to_vec(), col.stroke_width(sw)))?;
    }
    let arrows = [
        (lx, [204, 180], c_col),
        (lx, [300, 276], s_col),
        (lx, [456, 430], out),
        (rx, [204, 180], f_col),
        (rx, [300, 276], pick(u_on, GREEN, MUTED)),
        (rx, [456, 430], u_col),
    ];
    for (x, [down, up], col) in arrows.into_iter().filter(|a| a.2 != MUTED) {
        let (y, d) = pick(col == RED, (up, -1), (down, 1));
        let tri = vec![(x, y), (x - 13, y - d * 20), (x + 13, y - d * 20)];
        right.draw(&Polygon::new(tri, col.filled()))?;
    }

    // Until the MOSFET's gate has fallen far enough, the current takes its body diode.
    let (circuit, diode) = match s.board.blocker {
        Blocker::Lp0701 { vth, .. } => ("MOSFET", vdd.max(s.volt) - vb < vth),
        _ => ("XC8110", false),
    };
    let state = pick(blocks, "BLOCKS", pick(diode, "BODY DIODE", "ON"));
    let state = pick(s_col == RED, "REVERSE", pick(s_on, state, "OFF"));
    let reg = pick(dr, "DRAINS", pick(u_on, "SUPPLY", "OFF"));
    let store = match slide - ic {
        c if c.abs() < 5e-5 => "Capacitor idle".into(),
        c if c > 0. => format!("Cap. gives {}", &current(c)[1..]),
        c => format!("Cap. takes {}", &current(c)[1..]),
    };
    let texts = [
        current(ic),
        format!("{vb:.2} V"),
        format!("{vdd:.2} V"),
        current(slide),
        pick(dr, current(-drain), current(ir)),
        format!("Its input {vin:.2} V"),
    ];
    let cell = format!("Cell {:.2} V", s.volt);
    let ch_c = pick(vdd < POF, RED, DARK);
    let boxes = [
        (lx, 68, 290, 104, &*cell, &*texts[0], c_col, c_col != MUTED),
        (lx, 212, 290, 56, "", &*store, DARK, false),
        (lx, 308, 290, 110, circuit, state, s_col, s_col != MUTED),
        (lx, 464, 290, 58, "", &*texts[3], s_col, false),
        (rx, 68, 310, 104, "5V pad", &*texts[1], f_col, fed),
        (rx, 212, 310, 56, "", &*texts[5], DARK, false),
        (rx, 308, 310, 110, "XIAO regulator", reg, u_col, u_on || dr),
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
        bx(&right, p, q, fill, col.stroke_width(pick(act, 5, 2)))?;
        if name.is_empty() {
            let size = pick(col == DARK, 30, 40);
            put(&right, sub, (cx, y0 + bh / 2), size, col, Center)?;
        } else {
            put(&right, name, (cx, y0 + bh / 2 - 24), 36, DARK, Center)?;
            put(&right, sub, (cx, y0 + bh / 2 + 22), 40, col, Center)?;
        }
    }
    Ok(root.present()?)
}
