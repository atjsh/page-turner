use super::{day::day, *};
use clap::Parser;

#[derive(Parser)]
struct Options {
    #[command(flatten)]
    firmware: Firmware,
}
fn with(options: &str) -> Firmware {
    Options::parse_from([""].into_iter().chain(options.split_whitespace())).firmware
}
const NO_REST: &str = "--halves 15/465";
fn heavy(options: &str) -> ([f64; 2], Uses, Lived) {
    one(&with(options), Pattern::Heavy, &typical(), &[])
}

/// Richter 2009: 5.8 % of the working day with pauses up to 1 s counted as use, 11.0 % up to 10 s, 25.3 % up to 120 s.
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
    assert!((f64::from(presses as u32) / 200. / 8_200. - 1.).abs() < 0.03);
}

#[test]
fn a_heavy_day_is_eight_hours_on_and_then_off() {
    let l = heavy("").2;
    for h in 0..2 {
        assert!((8. * 3600. ..8.8 * 3600.).contains(&l.on[h]), "{l:?}");
        assert!((9_000. ..11_000.).contains(&l.keys[h]), "{l:?}");
    }
    let linked: f64 = l.linked.iter().sum();
    assert!((linked + l.search[0] + l.search[1] - l.on[1]).abs() < 1.);
    assert!((linked + l.calling - l.on[0]).abs() < 1.);
}

#[test]
fn resting_halves_the_use_of_the_right_half() {
    let (always, used, _) = heavy(NO_REST);
    // By hand: 8.3 h at one event of 2.8 uC times 1.34 measured and 1.1 for the voltage every 15 ms is 2.3 mAh.
    assert!((2.1..2.5).contains(&used[1][0]), "{}", used[1][0]);
    let (rests, ..) = heavy("");
    assert!(rests[1] > 2. * always[1] && rests[0] > rests[1]);
    // The present figures. A change here changes what the owner has been told.
    assert!(
        (650. ..760.).contains(&rests[0]) && (285. ..330.).contains(&rests[1]),
        "{rests:?}"
    );
    assert!((rests[0] / always[0] - 1.).abs() < 0.03);
    let slow = heavy("--halves 15/465,100/500@5").0[1];
    assert!(always[1] < slow && slow < rests[1]);
    assert!(heavy("--computer 15/15").0[1] < 0.5 * rests[1]);
    assert!(heavy("--event 1.48").0[1] < rests[1]);
    assert!("5/5".parse::<Pace>().is_err() && "15/10".parse::<Pace>().is_err());
}

#[test]
fn a_missing_left_half_costs_little_after_ten_seconds() {
    let mut l = heavy("").2;
    let normal = uses(&with(""), &typical(), &l, &[])[1];
    // 100 absences of 5 minutes: 10 s at half of 6.3 mA and the rest at 0.11 mA are 1.8 mAh.
    l.search = [1_000., 29_000.];
    let searching = uses(&with(""), &typical(), &l, &[])[1];
    let extra = searching[2] - normal[2];
    assert!((1.7..2.1).contains(&extra), "{extra}");
}

#[test]
fn recorded_radio_replaces_the_formula() {
    let formula = heavy(NO_REST).1[1];
    let ma = UNANSWERED.charge() / 15. + answer(465.).charge() / 465.;
    let recorded = one(&with(NO_REST), Pattern::Heavy, &typical(), &[ma]).1[1];
    let links = |used: [f64; PARTS.len()]| used[0] + used[1];
    assert!((links(recorded) / links(formula) - 1.).abs() < 0.01);
}

#[test]
fn studio_load_stops_at_poweroff_and_only_scans_local_keys() {
    let studio = with("--studio-ua 646 --studio-key-us 1000");
    let w = typical();
    let l = Lived {
        on: [3600., 3600.],
        keys: [2000., 1000.],
        linked: vec![0.; studio.halves.len()],
        ..Lived::default()
    };
    let base = uses(&with(""), &w, &l, &[]);
    let after = uses(&studio, &w, &l, &[]);
    assert_eq!(after[0], base[0]);
    let extra = after[1].iter().sum::<f64>() - base[1].iter().sum::<f64>();
    // One hour at 646 uA and one second at CPU current.
    let want = 0.646 + event::CPU * event::at(mean_volt(usable(w[LOWEST]))) / 3600.;
    assert!((extra - want).abs() < 1e-9);
    assert!(days(&w, &after[1]) < days(&w, &base[1]));
}

#[test]
fn ranges_enclose_the_typical_case() {
    let spread = range(&with(""), Pattern::Heavy, &[]);
    for (s, d) in spread.iter().zip(heavy("").0) {
        assert!(
            s[0] < s[1] && s[1] < s[2] && s[0] < d && d < s[2],
            "{s:?} {d}"
        );
    }
}
