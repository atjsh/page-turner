use super::{day::day, *};

fn heavy(design: &Design) -> ([f64; 2], [[f64; 6]; 2], Lived) {
    one(design, Pattern::Heavy, &typical(), &[])
}
fn with(halves: &str) -> Design {
    Design {
        halves: halves.split(',').map(|p| p.parse().unwrap()).collect(),
        ..Default::default()
    }
}

/// Richter 2009: 5.8 % of the working day with pauses up to 1 s counted as use, 13.8 % up to 10 s, 25.3 % up to 120 s.
#[test]
fn office_days_have_the_pauses_that_were_counted() {
    let mut dice = Dice(3);
    let (mut used, mut presses) = ([0.; 3], 0);
    for _ in 0..200 {
        let day = day(Pattern::Office, 0.2, 900., &mut dice);
        presses += day.len();
        for w in day.windows(2) {
            for (sum, limit) in used.iter_mut().zip([1., 10., 120.]) {
                let gap = w[1].0 - w[0].0;
                *sum += if gap <= limit { gap } else { 0. };
            }
        }
    }
    for (sum, share) in used.iter().zip([0.058, 0.110, 0.253]) {
        let got = sum / 200. / 28_800.;
        assert!((got / share - 1.).abs() < 0.15, "{got} for {share}");
    }
    assert!((presses as f64 / 200. / 8_200. - 1.).abs() < 0.03);
}

#[test]
fn a_heavy_day_is_eight_hours_on_and_then_off() {
    let (_, _, l) = heavy(&Design::default());
    for h in 0..2 {
        assert!((8. * 3600. ..8.8 * 3600.).contains(&l.on[h]), "{:?}", l.on);
        assert!((9_000. ..11_000.).contains(&l.keys[h]), "{:?}", l.keys);
    }
    let linked: f64 = l.linked[1].iter().sum();
    assert!((linked + l.alone[1] - l.on[1]).abs() < 1.);
}

#[test]
fn the_half_that_keeps_the_link_pays() {
    let (days, used, _) = heavy(&Design::default());
    assert!(days[0] > 1.5 * days[1]);
    // By hand: 8.3 h at one event of 2.8 uC and 1.1 for the voltage every 15 ms is 1.7 mAh.
    assert!((1.5..1.9).contains(&used[1][0]), "{}", used[1][0]);
    let (swapped, ..) = heavy(&Design {
        waits: Waits::Left,
        ..Default::default()
    });
    assert!((swapped[0] / days[1] - 1.).abs() < 0.1 && (swapped[1] / days[0] - 1.).abs() < 0.1);
    let (receiver, ..) = heavy(&Design {
        waits: Waits::Receiver,
        ..Default::default()
    });
    assert!(receiver[1] > days[1] && receiver[0] > 0.9 * days[0]);
}

#[test]
fn slower_links_and_larger_cells_last_longer() {
    let right = |d: &Design| heavy(d).0[1];
    let today = right(&Design::default());
    let slow = right(&with("15/465,100/500@5"));
    let rest = right(&with("15/480,120/480@1.5,240/480@30"));
    assert!(today < slow && slow < rest);
    assert!(right(&with("7.5/232.5")) < today);
    assert!(
        right(&Design {
            cell: Kind::Cr2450,
            ..Default::default()
        }) > 2.4 * today
    );
    assert!(
        right(&Design {
            ldo: true,
            ..Default::default()
        }) < today
    );
    let strict = Design {
        computer: "15/15".parse().unwrap(),
        ..Default::default()
    };
    assert!(right(&strict) < 0.75 * today);
    assert!("5/5".parse::<Pace>().is_err() && "15/10".parse::<Pace>().is_err());
}

#[test]
fn a_left_half_that_is_missing_costs_ten_times_the_link() {
    let mut l = heavy(&Design::default()).2;
    let normal = uses(&Design::default(), &typical(), &l, &[])[1];
    l.alone[1] = l.linked[1][0];
    l.linked[1][0] = 0.;
    let searching = uses(&Design::default(), &typical(), &l, &[])[1];
    assert!(searching[2] > 10. * normal[0]);
}

#[test]
fn recorded_radio_replaces_the_formula() {
    let design = Design::default();
    let formula = heavy(&design).1[1][0];
    let ma = UNANSWERED.charge(&DCDC) / 15.;
    let recorded = one(&design, Pattern::Heavy, &typical(), &[ma]).1[1][0];
    assert!((recorded / formula - 1.).abs() < 0.01);
}

#[test]
fn ranges_enclose_the_typical_case() {
    let spread = range(&Design::default(), Pattern::Heavy, &[]);
    for (s, d) in spread.iter().zip(heavy(&Design::default()).0) {
        assert!(
            s[0] < s[1] && s[1] < s[2] && s[0] < d && d < s[2],
            "{s:?} {d}"
        );
    }
}
