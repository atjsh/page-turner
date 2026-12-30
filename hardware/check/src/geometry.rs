//! Read the two copper layers from KiCad 10's IPC-2581 export.
//! Run `cargo run -p pcb-check`. Both products use mm with +Y toward USB.
mod port;
use super::{Board, Mount, Nets, net_name};
use anyhow::{Context, Result, bail, ensure};
use geo::{
    Distance, Euclidean, Geometry, Line, LineString, MultiLineString, Point, Polygon, Rect, Rotate,
};
pub(crate) use port::{WIRE_END, drill};
use roxmltree::{Document, Node};
use std::collections::HashMap;

fn child<'a>(node: Node<'a, 'a>, tag: &str) -> Result<Node<'a, 'a>> {
    node.children()
        .find(|n| n.has_tag_name(tag))
        .with_context(|| format!("Expected {tag} in {}", node.tag_name().name()))
}
fn attr(n: Node, key: &str) -> Result<f64> {
    Ok(n.attribute(key)
        .with_context(|| format!("Missing {key}"))?
        .parse()?)
}
#[derive(Clone, Copy)]
struct Frame(f64, f64);
impl Frame {
    fn point(self, n: Node, x: &str, y: &str) -> Result<Point> {
        Ok(Point::new(attr(n, x)? - self.0, attr(n, y)? + self.1))
    }
    fn xy(self, n: Node) -> Result<Point> {
        self.point(n, "x", "y")
    }
}
fn ring(node: Node, frame: Frame) -> Result<LineString> {
    let mut points = Vec::new();
    for n in node.children().filter(Node::is_element) {
        ensure!(
            matches!(n.tag_name().name(), "PolyBegin" | "PolyStepSegment"),
            "Expected straight contour segments"
        );
        points.push(frame.xy(n)?);
    }
    ensure!(points.len() >= 3, "Empty contour");
    Ok(LineString::from(points))
}
fn rect(x: f64, y: f64, u: f64, v: f64) -> Polygon {
    Rect::new((x, y), (u, v)).to_polygon()
}

// The IPC profile chords cut up to 0.003 mm off these corners. Use the
// actual Edge.Cuts lines and quarter arcs, at most 0.000002 mm chord error.
fn outline(edges: Node, frame: Frame) -> Result<MultiLineString> {
    let mut lines = Vec::new();
    for edge in edges.descendants().filter(|n| n.has_attribute("startX")) {
        let point = |x, y| frame.point(edge, x, y);
        let a = point("startX", "startY")?;
        let b = point("endX", "endY")?;
        match edge.tag_name().name() {
            "Line" => lines.push(LineString::from(vec![a, b])),
            "Arc" => {
                let centre = point("centerX", "centerY")?;
                let u = a - centre;
                let v = b - centre;
                ensure!(
                    u.dot(v).abs() < 1e-5 && u.x().hypot(u.y()) <= 0.6,
                    "Unexpected board corner"
                );
                let arc = (0..=360).map(|i| {
                    let (sin, cos) = (f64::from(i) * std::f64::consts::FRAC_PI_2 / 360.).sin_cos();
                    centre + u * cos + v * sin
                });
                lines.push(LineString::from_iter(arc));
            }
            _ => bail!("Unexpected board edge"),
        }
    }
    ensure!(!lines.is_empty(), "No board edges");
    Ok(MultiLineString(lines))
}

// A rounded pad is a smaller rectangle expanded by its corner radius.
// Tracks and round pads use the same distance formula with a line or a point.
struct Shape(Geometry, f64);
impl Shape {
    fn gap(&self, other: &Shape) -> f64 {
        Euclidean.distance(&self.0, &other.0) - self.1 - other.1
    }

    fn pad(pad: Node, defs: &HashMap<&str, Node>, frame: Frame) -> Result<Self> {
        let at = frame.xy(child(pad, "Location")?)?;
        let key = child(pad, "StandardPrimitiveRef")?
            .attribute("id")
            .context("Missing pad id")?;
        let def = defs.get(key).context("Unknown pad")?;
        match def.tag_name().name() {
            "Circle" => Ok(Self(at.into(), attr(*def, "diameter")? / 2.)),
            "RectCenter" | "RectRound" => {
                let r = def.attribute("radius").unwrap_or("0").parse::<f64>()?;
                let dx = attr(*def, "width")? / 2. - r;
                let dy = attr(*def, "height")? / 2. - r;
                let rotation = pad
                    .children()
                    .find(|n| n.has_tag_name("Xform"))
                    .and_then(|n| n.attribute("rotation"))
                    .unwrap_or("0")
                    .parse()?;
                let p = rect(at.x() - dx, at.y() - dy, at.x() + dx, at.y() + dy);
                Ok(Self(p.rotate_around_point(rotation, at).into(), r))
            }
            other => bail!("Unsupported pad {other}"),
        }
    }
}

fn min_gap<'a>(shapes: impl IntoIterator<Item = &'a Shape>, target: &Shape) -> f64 {
    shapes
        .into_iter()
        .map(|s| s.gap(target))
        .fold(f64::INFINITY, f64::min)
}

pub struct Copper {
    pub pins: Nets,
    tracks_and_fills: Vec<Shape>,
    pads: Vec<Shape>,
    vias: Vec<Shape>,
    holes: Vec<(Point, f64)>,
    outline: MultiLineString,
}

impl Copper {
    pub fn read(doc: &Document, board: Board, drawing: &pcb_check::Board) -> Result<Self> {
        let is_port = matches!(board, Board::Port);
        // Page Turner coordinates are centred between the keys. The port
        // uses the enclosure's desk datum at the front left of the right half.
        let [ox, oy] = drawing.origin;
        let frame = Frame(ox, oy);
        let nodes = |tag: &'static str| doc.descendants().filter(move |n| n.has_tag_name(tag));
        let defs = nodes("EntryStandard")
            .filter_map(|n| Some((n.attribute("id")?, n.first_element_child()?)))
            .collect();
        for component in nodes("Component") {
            let name = component.attribute("refDes").context("Missing reference")?;
            let part = drawing
                .parts
                .get(name)
                .with_context(|| format!("No footprint for {name}"))?;
            let centre = frame.xy(child(component, "Location")?)?;
            ensure!(
                component.attribute("layerRef") == Some(&part.side)
                    && Euclidean.distance(centre, Point::new(part.x, part.y)) < 1e-5,
                "{name}: placement disagrees with IPC"
            );
        }
        if !is_port {
            let a1 = nodes("Component")
                .find(|n| n.attribute("refDes") == Some("A1"))
                .context("Missing A1")?;
            let centre = frame.xy(child(a1, "Location")?)?;
            ensure!(
                a1.attribute("layerRef") == Some("B.Cu")
                    && Euclidean.distance(centre, Point::new(10.26, 8.7455)) < 1e-5,
                "XIAO placement changed"
            );
        }
        let layer = |name: &str| {
            nodes("LayerFeature")
                .find(|n| n.attribute("layerRef") == Some(name))
                .with_context(|| format!("Missing {name}"))
        };
        let outline = outline(layer("Edge.Cuts")?, frame)?;
        if is_port {
            port::outline_and_stackup(doc, &outline)?;
        }
        let mut c = Self {
            pins: Nets::new(),
            tracks_and_fills: Vec::new(),
            pads: Vec::new(),
            vias: Vec::new(),
            holes: Vec::new(),
            outline,
        };
        for hole in nodes("Hole") {
            match hole.attribute("platingStatus") {
                Some("VIA") => c
                    .vias
                    .push(Shape(frame.xy(hole)?.into(), attr(hole, "diameter")? / 2.)),
                Some("PLATED") => c.holes.push((frame.xy(hole)?, attr(hole, "diameter")?)),
                _ => (),
            }
        }
        for side in ["F.Cu", "B.Cu"] {
            let mut filled = false;
            for item in layer(side)?.descendants().filter(Node::is_element) {
                match item.tag_name().name() {
                    "Pad" => c.read_pad(item, &defs, frame, side, board)?,
                    "Line" => {
                        let line = Line::new(
                            frame.point(item, "startX", "startY")?,
                            frame.point(item, "endX", "endY")?,
                        );
                        let width = attr(child(item, "LineDesc")?, "lineWidth")?;
                        c.tracks_and_fills.push(Shape(line.into(), width / 2.));
                    }
                    "Contour" => {
                        filled |= item
                            .ancestors()
                            .any(|n| n.has_tag_name("Set") && n.attribute("net") == Some("GND"));
                        let exterior = ring(child(item, "Polygon")?, frame)?;
                        let holes = item
                            .children()
                            .filter(|n| n.has_tag_name("Cutout"))
                            .map(|n| ring(n, frame))
                            .collect::<Result<_>>()?;
                        c.tracks_and_fills
                            .push(Shape(Polygon::new(exterior, holes).into(), 0.));
                    }
                    "Arc" | "Polyline" | "UserPrimitiveRef" => {
                        bail!("Unsupported copper primitive on {side}")
                    }
                    _ => (),
                }
            }
            ensure!(!is_port || filled, "No ground fill on {side}");
        }
        Ok(c)
    }

    fn read_pad(
        &mut self,
        item: Node,
        defs: &HashMap<&str, Node>,
        frame: Frame,
        side: &str,
        board: Board,
    ) -> Result<()> {
        let shape = Shape::pad(item, defs, frame)?;
        let Some(pin) = item.children().find(|n| n.has_tag_name("PinRef")) else {
            self.tracks_and_fills.push(shape);
            return Ok(());
        };
        let number = pin.attribute("pin").context("Unnamed pin")?;
        let part = pin.attribute("componentRef").context("Missing reference")?;
        // The power switch lies flat on the front of the shared board.
        let flat = matches!(board, Board::Port) && part == "SW1";
        if side == (if flat { "F.Cu" } else { "B.Cu" }) && !number.starts_with("PAD") {
            let key = format!("{part}.{number}");
            if matches!(board, Board::Port) {
                let at = frame.xy(child(item, "Location")?)?;
                let (pos, dia) = if flat {
                    (port::land(number)?, None)
                } else {
                    port::drill(&key).map(|(pos, dia)| (pos, Some(dia)))?
                };
                ensure!(
                    Euclidean.distance(at, pos) < 1e-5,
                    "Pad {key} moved to {at:?}"
                );
                if let Some(dia) = dia {
                    self.check_hole(pos, dia)?;
                }
            }
            let net = item
                .parent()
                .and_then(|n| n.attribute("net"))
                .context("No pad net")?;
            ensure!(
                self.pins
                    .insert(key.clone(), net_name(net).into())
                    .is_none(),
                "Duplicate {key}"
            );
        }
        self.pads.push(shape);
        Ok(())
    }

    fn copper(&self) -> impl Iterator<Item = &Shape> {
        self.pads.iter().chain(&self.tracks_and_fills)
    }

    fn page_turner_holes(&self, mount: Mount) -> Result<()> {
        let mut drills = vec![
            ((-13.75, 5.), 1.30),
            ((-15.85, 0.), 1.30),
            ((4.95, -3.8), 1.30),
            ((9.95, -5.9), 1.30),
        ];
        if mount == Mount::ThroughHole {
            drills.extend([((8.10, -8.35), 0.90), ((17.60, -8.35), 0.90)]); // R1
        }
        ensure!(
            self.holes.len() == drills.len(),
            "Unexpected plated hole count"
        );
        for (xy, diameter) in drills {
            self.check_hole(xy.into(), diameter)?;
        }
        Ok(())
    }

    fn check_hole(&self, point: Point, diameter: f64) -> Result<()> {
        ensure!(
            self.holes
                .iter()
                .any(|&(p, d)| d == diameter && Euclidean.distance(p, point) < 1e-5),
            "Missing {diameter} mm plated hole at {point:?}"
        );
        Ok(())
    }

    pub fn check(&self, board: Board) -> Result<()> {
        ensure!(!self.vias.is_empty(), "Missing vias");
        let via_gap = self
            .vias
            .iter()
            .map(|v| min_gap(&self.pads, v))
            .fold(f64::INFINITY, f64::min);
        ensure!(via_gap > 0., "Via drill on a pad");
        let edge_gap = min_gap(self.copper(), &Shape(self.outline.clone().into(), 0.));
        let min_edge = match board {
            Board::Port => 0.20,
            Board::PageTurner(_) => 0.25,
        };
        ensure!(
            edge_gap >= min_edge - 1e-5,
            "Copper only {edge_gap:.4} mm from profile"
        );
        match board {
            Board::Port => port::check(self, via_gap, edge_gap),
            Board::PageTurner(mount) => self.check_page_turner(mount, via_gap, edge_gap),
        }
    }

    fn check_page_turner(&self, mount: Mount, via_gap: f64, edge_gap: f64) -> Result<()> {
        self.page_turner_holes(mount)?;
        // Seeed XIAO nRF52840 PCB v1.2, ANT1, BAT0/GND0, TP1/2/3/5, NFC and U4.
        // The antenna body needs 3 mm on both layers. The TH board also clears its pads.
        let gap = |p: Polygon| min_gap(self.copper(), &Shape(p.into(), 0.));
        let ant = gap(rect(10.458325, -1.460121, 13.658325, 0.139879));
        ensure!(ant >= 3., "Antenna clearance {ant:.4} mm");
        if mount == Mount::ThroughHole {
            ensure!(
                gap(rect(10.108325, -1.460121, 14.008325, 0.139879)) >= 3.,
                "Antenna pad clearance"
            );
        }
        for (tag, p) in [
            ("BAT", rect(13.689, 8.555, 15.721, 11.476)),
            ("debug", rect(8.4185, 14.2065, 12.1015, 17.8895)),
            ("NFC", rect(4.037, -1.478, 6.958, 0.554)),
        ] {
            ensure!(gap(p) > 0., "Copper under XIAO {tag}");
        }
        // On Q the shell and unused GPIO may lie over masked traces. No pad or
        // via may touch them. USB shell bounds cover both v1.2 and v1.3.
        let th = mount == Mount::ThroughHole;
        let clear = |p: Polygon, all: bool| {
            let area = Shape(p.into(), 0.);
            self.pads
                .iter()
                .chain(&self.vias)
                .all(|s| s.gap(&area) > 0.)
                && (!all || self.tracks_and_fills.iter().all(|s| s.gap(&area) > 0.))
        };
        for x in [5.951, 14.569] {
            for y in [13.931, 18.137] {
                ensure!(
                    clear(rect(x - 0.47, y - 0.915, x + 0.47, y + 0.915), th),
                    "Copper conflict at USB shell"
                );
            }
        }
        for i in 1..=14 {
            if self.pins.contains_key(&format!("A1.{i}")) {
                continue;
            }
            let (x, row) = if i <= 7 {
                (17.118, 4 - i)
            } else {
                (1.37, i - 11)
            };
            let y = 8.7455 + 2.54 * f64::from(row);
            ensure!(
                clear(rect(x, y - 0.813, x + 2.032, y + 0.813), th || i == 14),
                "Copper conflict at unused A1.{i}"
            );
        }
        println!(
            "  Minimum gaps (mm): antenna {ant:.3}, edge {edge_gap:.3}, via drill to pad {via_gap:.3}"
        );
        Ok(())
    }
}
