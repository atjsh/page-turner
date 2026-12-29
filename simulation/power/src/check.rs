//! Run power check.
//! Puts each modelled part through its own datasheet test circuit.
use crate::parts::{Blocker, Charger, Discharge, SM, TH_HIGH, TH_TYPICAL, U6, power_tree};
use crate::solve::raw;
use anyhow::Result;

/// Settled value of `what` after 60 ms.
fn settle(body: &str, what: &str) -> Result<f64> {
    let deck = format!(
        "* check\n{body}\n.save all @brev[i] @breg[i] @bdis[i] @bpass[i] @bback[i]
.options method=gear reltol=1e-4 abstol=1p vntol=1u itl4=200\n.tran 10u 60m 0 20u uic\n.end"
    );
    Ok(*raw(&deck)?.values(what)?.last().unwrap())
}

/// True if a part lies outside its datasheet.
pub fn run() -> Result<bool> {
    let u6 = U6 {
        discharge: Discharge::FromIn,
        ..U6::default()
    };
    let reg = |vin: f64, en: f64, load: &str| {
        let part = u6.netlist("en");
        format!("Vin vin 0 {vin}\nVen en 0 {en}\nCo vdd 0 .22u ic=0\n{part}{load}")
    };
    let drain = "Bl vdd 0 I=.1*min(1,max(0,v(vdd)-1))";
    // A blocker from `volt` to a load, with the 5V pad at 0 V, and between two fixed voltages.
    let drop = |b: Blocker, volt: f64, load: &str| -> Result<f64> {
        let body = format!(
            "Vbus vbus 0 0\nVa a 0 {volt}\nCo vdd 0 10u ic=0\n{}{load}",
            b.netlist()
        );
        Ok(volt - settle(&body, "vdd")?)
    };
    let held = |b: Blocker, vbus: f64, volt: f64, out: f64, what: &str| {
        let body = format!(
            "Vbus vbus 0 {vbus}\nVa a 0 {volt}\nVo vdd 0 {out}\n{}",
            b.netlist()
        );
        settle(&body, what).map(f64::abs)
    };
    let q1 = |gs: f64, ma: f64| -> Result<f64> {
        let body = format!(
            "Vb vbus 0 0\nVs vin 0 {gs}\nIl vbat 0 {ma}m\n{}",
            power_tree(Charger::IdealSource)
        );
        Ok((gs - settle(&body, "vbat")?) / ma * 1e3)
    };
    let d1 = |ma: f64| {
        let body = format!(
            "Id 0 vbus {ma}m\nVs vin 0 0\nVb vbat 0 0\n{}",
            power_tree(Charger::IdealSource)
        );
        settle(&body, "vbus")
    };
    let (xc, typical, high) = (SM.blocker, TH_TYPICAL.blocker, TH_HIGH.blocker);
    // Quantity, model, lowest and highest allowed, datasheet.
    let rows = [
        (
            "U6 reverse leakage, IN 1.7 V, OUT 5.5 V (uA)",
            1e6 * settle(&reg(1.7, 5., "Vo vdd 0 5.5"), "@brev")?,
            0.3,
            0.5,
            "0.4 typical, SGM2040 p. 5",
        ),
        (
            "U6 output, IN 4.3 V, 0.1 mA (V)",
            settle(&reg(4.3, 5., "Il vdd 0 .1m"), "vdd")?,
            3.2604,
            3.3396,
            "3.3 +-1.2 %, SGM2040 p. 5",
        ),
        (
            "U6 dropout at 100 mA (mV)",
            1e3 * (3.2 - settle(&reg(3.2, 5., drain), "vdd")?),
            60.,
            90.,
            "70 typical, 90 at most, SGM2040 p. 5",
        ),
        (
            "U6 current into a short (mA)",
            1e3 * settle(&reg(4.3, 5., "Rl vdd 0 .01"), "@breg")?,
            90.,
            110.,
            "100 typical, SGM2040 p. 5",
        ),
        (
            "U6 current limit (mA)",
            1e3 * settle(&reg(4.3, 5., "Vo vdd 0 3"), "@breg")?,
            280.,
            500.,
            "280 at least, 480 typical, SGM2040 p. 5",
        ),
        (
            "U6 discharge, EN 0 V, OUT 0.5 V (ohm)",
            0.5 / settle(&reg(4.3, 0., "Vo vdd 0 .5"), "@bdis")?,
            55.,
            65.,
            "60 typical, SGM2040 p. 5",
        ),
        (
            "XC8110 forward drop at 0.1 mA (mV)",
            1e3 * drop(xc, 3.6, "Il vdd 0 .1m")?,
            0.,
            35.,
            "20 typical, 35 at most, XC8110 p. 5",
        ),
        (
            "XC8110 drop at 100 mA (mV)",
            1e3 * drop(xc, 3.6, drain)?,
            20.,
            67.,
            "0.20 typical, 0.32 ohm at most, XC8110 p. 6",
        ),
        (
            "XC8110 back current, 3.6 V to 3.7 V (uA)",
            1e6 * held(xc, 0., 3.6, 3.7, "@bback")?,
            0.09,
            0.11,
            "0.1 at most, XC8110 p. 5",
        ),
        (
            "XC8110 pass element, OUT = IN (uA)",
            1e6 * held(xc, 0., 3.6, 3.6, "@bpass")?,
            0.,
            0.001,
            "off, XC8110 p. 11",
        ),
        (
            "LP0701 typical, 2 V at the gate (ohm)",
            20. * drop(typical, 2., "Il vdd 0 50m")?,
            1.8,
            2.3,
            "2 typical, DS20005447A p. 2",
        ),
        (
            "LP0701 typical, 3 V at the gate (ohm)",
            20. * drop(typical, 3., "Il vdd 0 50m")?,
            1.5,
            1.9,
            "1.7 typical, DS20005447A p. 2",
        ),
        (
            "LP0701 limit, 2 V at the gate (ohm)",
            20. * drop(high, 2., "Il vdd 0 50m")?,
            3.6,
            4.6,
            "4 at most, kept a little worse, DS20005447A p. 2",
        ),
        (
            "LP0701 limit, 3 V at the gate (ohm)",
            20. * drop(high, 3., "Il vdd 0 50m")?,
            1.8,
            2.3,
            "2 at most, kept a little worse, DS20005447A p. 2",
        ),
        (
            "LP0701 off on USB, 2.7 V to 3.3 V (uA)",
            1e6 * (held(typical, 5., 2.7, 3.3, "@bback")? + held(typical, 5., 2.7, 3.3, "@bpass")?),
            0.05,
            0.11,
            "0.1 at most, DS20005447A p. 2",
        ),
        (
            "Q1 on-resistance at 1.5 V (ohm)",
            q1(1.5, 100.)?,
            0.2,
            2.2,
            "2.2 at most, LP0404 p. 2",
        ),
        (
            "Q1 on-resistance at 1.8 V (ohm)",
            q1(1.8, 100.)?,
            0.2,
            0.95,
            "0.95 at most, LP0404 p. 2",
        ),
        (
            "D1 drop at 10 mA (V)",
            d1(10.)?,
            0.25,
            0.35,
            "0.35 at most, SDM20U40 p. 2",
        ),
        (
            "D1 drop at 20 mA (V)",
            d1(20.)?,
            0.25,
            0.37,
            "0.37 at most, SDM20U40 p. 2",
        ),
        (
            "D1 drop at 200 mA (V)",
            d1(200.)?,
            0.25,
            0.60,
            "0.60 at most, SDM20U40 p. 2",
        ),
    ];
    let mut bad = false;
    for (name, v, lo, hi, source) in rows {
        let ok = (lo..=hi).contains(&v);
        bad |= !ok;
        println!(
            "{name:46} {v:9.4}  {source}{}",
            if ok { "" } else { "  <-- OUTSIDE" }
        );
    }
    Ok(bad)
}
