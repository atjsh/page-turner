//! The parts of the Pro keyboards under the names that those of Air have.
use super::*;
use std::collections::HashMap;

/// `table` is the list of keys of the product. In one piece all parts are in "S".
/// The keys of a product by their ids, from its list. In one piece a key that both sides have begins with its side.
pub fn keys(table: &str, one: bool) -> Result<HashMap<&str, String>> {
    let rows: Vec<Vec<&str>> = (table.lines())
        .map(|l| l.split(',').collect::<Vec<_>>())
        .collect();
    let (head, rows) = rows.split_first().context("no keys")?;
    let column = |name: &str| {
        let at = head.iter().position(|h| *h == name);
        at.with_context(|| format!("no column {name}"))
    };
    let (side, key, id) = (column("side")?, column("key")?, column("id")?);
    Ok(rows
        .iter()
        .map(|r| {
            let twice = one && rows.iter().filter(|o| o[key] == r[key]).count() > 1;
            let before = if twice { r[side] } else { "" };
            (r[id], format!("{before}{}", r[key]))
        })
        .collect())
}

/// `table` is the list of keys of the product. In one piece all parts are in "S".
pub fn named(m: Model, table: &str) -> Result<Model> {
    let one = !m.pick(&["base-S/*"]).is_empty();
    let keys = keys(table, one)?;
    let wired = !m.pick(&["usb-*"]).is_empty();
    Ok(m.renamed(|name| {
        let (place, stuff) = name.split_once('/')?;
        let (kind, id) = place.rsplit_once('-')?;
        let half = if one { "S" } else { id.get(..1)? };
        let board = if half == "R" { "Port" } else { "Power" };
        let key = || keys.get(id).cloned();
        let number = || Some(id.get(1..)?.parse::<u8>().ok()? + 1);
        Some(match (kind, stuff) {
            ("base", _) => format!("{half}/Base"),
            ("deck", _) => format!("{half}/Deck"),
            ("knob", _) => format!("{half}/Knob"),
            ("keycap", _) => format!("{half}/Cap/{}", key()?),
            ("switch", "Switch stem") => format!("{half}/Switch/{}/Base", key()?),
            ("switch", "Switch top") => format!("{half}/Switch/{}/Cover", key()?),
            ("switch", "Pink stem") => format!("{half}/Switch/{}/Stem", key()?),
            ("socket", "Socket plastic") => format!("{half}/Socket/{}/Body", key()?),
            ("stabiliser", _) => format!("{half}/Stab/{}/{stuff}", key()?),
            ("door", _) => format!("{half}/Door/{}", number()?),
            ("door-screw", _) => format!("{half}/Door screw/{}", number()?),
            ("door-nut", _) => format!("{half}/Nut/{}", number()?),
            ("screw", _) => format!("{half}/Screw/{}", number()?),
            ("nut", _) => format!("{half}/Case nut/{}", number()?),
            ("holder", "Brown PPA") => format!("{half}/Holder/{}/Body", number()?),
            ("cell", "Nickel") => format!("{half}/Cell/{}/positive case", number()?),
            ("controller", "XIAO black") => format!("{half}/XIAO/Board"),
            ("controller", "Shield steel") => format!("{half}/XIAO/Shield"),
            ("controller", "Connector shield") => format!("{half}/XIAO/USB-C"),
            ("controller", "Package") => format!("{half}/XIAO/fine/USB-C tongue"),
            ("usb", "Connector shield") => format!("{half}/PCB/USB"),
            ("usb", "Package") => format!("{half}/PCB/Tongue"),
            ("jack", "Package") => format!("{half}/PCB/Jack"),
            ("board", "Green resist") if wired => format!("{half}/PCB/Board"),
            ("board", "Package") => format!("{half}/PCB/Components"),
            ("board", "Green resist") => format!("{board}/Board"),
            ("power-switch", "Nickel") => format!("{board}/SW1/Body"),
            ("power-switch", "Package") => format!("{board}/SW1/Lever"),
            ("outlet", "Connector shield") => "Outlet/Shell".into(),
            ("outlet", "Package") => "Outlet/Tongue".into(),
            _ => return None,
        })
    }))
}
