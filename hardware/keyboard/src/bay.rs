//! The bay of a coin cell in the base and the plate: holder, door with its screw and the post of its nut.
use crate::{fasteners::*, *};
use bought::holder::{DEPTH, END, RADIUS, SEAT, SHELF};

/// Middle of a holder in y.
const YC: f64 = 13.30;
/// Largest height of a holder.
const TALL: f64 = 5.5;
/// Heights of the bearing face of a door screw and of its nut, and the screw's y.
pub const DOOR_HEAD: f64 = 1.60;
pub const DOOR_NUT: f64 = 4.39;
pub const DOOR_AXIS: f64 = 5.28;

/// The nut post of the plate, which follows from the cap beside it.
pub struct Post {
    /// Top of the cheek.
    pub cheek: f64,
    /// Front and bottom of the cut in the cheek of an end bay.
    pub cut: [f64; 2],
    /// Top of the nut pocket.
    pub pocket: f64,
    /// The plate is high enough to open the wall behind the bore up to the roof.
    pub open: bool,
}

/// What differs between the bays.
pub struct Place {
    /// Middle of the holder.
    pub x: f64,
    /// Side of the positive tab: -1 to the left, 1 to the right.
    pub side: f64,
    /// The holder and the disc of its door lie this much further to the rear.
    pub back: f64,
    /// x of the door screw.
    pub screw: f64,
    /// At an end of the case.
    pub end: bool,
    /// Extra room in x between the nut post of the plate and the base, for the length errors of a long print.
    pub play: f64,
    pub post: Post,
}

#[derive(Clone)]
pub struct Bay {
    /// Door with its screw seat.
    pub door: M,
    /// Opening in the base for the door.
    pub opening: M,
    pub ledge: M,
    pub notch: M,
    pub rear: M,
    /// What the base gets inside the opening.
    pub stand: M,
    /// Nut post of the plate.
    pub post: M,
    pub nut_pocket: M,
    pub socket_cut: M,
    pub screw: M,
    /// The bought holder, hollow for the cell.
    pub holder: M,
    /// Its lugs, which grip over the edge of the cell. The cell passes them by pushing the contact back.
    pub lugs: M,
    /// Its outline at the largest height.
    pub high: M,
    pub wire: M,
    pub coin: M,
    pub nut: M,
    /// Place of the door screw.
    pub xy: [f64; 2],
}

/// Contacts of a holder at x.
pub fn tabs(x: f64) -> M {
    &block(x - 11.85, x - 8.0, YC - 0.90, YC + 0.90, 0., 0.2)
        + &block(x + 11.0, x + 14.25, YC - 1.40, YC + 1.40, 0., 0.2)
}

/// The bought holder lying on its back, `height` high.
pub fn holder(x: f64, height: f64) -> M {
    let (half, shelf) = (DEPTH / 2., SHELF / 2.);
    let arc = M::cylinder(height, RADIUS, RADIUS, 128, false).translate(x, YC, 0.);
    let mut middle = &arc ^ &block(x - 12., x + 12., YC - half, YC + half, -1., height + 1.);
    // The shoulder at the positive tab has the full depth.
    middle.add(&block(x, x + 9.20, YC - half, YC + half, 0., height));
    let shelf = block(x, x + END, YC - shelf, YC + shelf, 0., height);
    &(&middle + &shelf) + &tabs(x)
}

fn pad(x: f64, w: f64, y: f64, rear: f64, z: f64, top: f64, r: f64) -> M {
    let ring = rr(x - w / 2., x + w / 2., y, rear, [r; 4]);
    loft(&[(&ring, z), (&ring, top)])
}

pub fn bay(case: &Case, place: &Place) -> Bay {
    let &Place {
        x,
        side: pos,
        back,
        screw: sx,
        end,
        play,
        ref post,
    } = place;
    let (frame, pocket) = (&case.frame, case.frame.pocket);
    let low = |q: &M| frame.low(q);
    let sy = 5.60;
    let inverted = |q: M| {
        let mut q = q.translate(-x, -13.30, 0.).rotate(180., 0., 0.);
        if pos < 0. {
            q = q.rotate(0., 0., 180.);
        }
        low(&q.translate(x, 13.30 + back, 6.86))
    };

    let high = inverted(holder(x, TALL));
    let lugs = prism(&leaded::lugs(), leaded::LUGS, TALL).translate(x, YC, 0.);
    let lugs = inverted(lugs);
    let wire = inverted(
        &block(x - 11.85, x - 10.0, 12.9, 13.7, -0.85, 0.01)
            + &block(x + 12.95, x + 14.25, 12.9, 13.7, -0.85, 0.01),
    );
    let coin = inverted(cyl(x, 13.3, 10.0, 1.15, 4.35));
    let hollow = &high - &inverted(cyl(x, 13.3, SEAT / 2., 1.15, 7.0));
    // The screw stands 0.32 in front of the middle of its head recess.
    let mut door =
        &pad(x, 23.20, 2.22, 24.60, -pocket, 1.0, 1.3) + &cyl(sx, sy, 3.32, -pocket, 2.60);
    door.cut(
        &(&cyl(sx, sy, 2.30, -pocket - 0.1, DOOR_HEAD) + &cyl(sx, DOOR_AXIS, 1.04, -0.1, 3.0)),
    );
    if end {
        // Full lower ring and screw seat. Open the two knife edges where the
        // holder flat grazes the counterbore between the ring and the seat.
        let a = (13.3 - sy).atan2(x - sx).to_degrees();
        let mut flat = block(2.22, 6.0, -4.0, 4.0, 1.0, 3.0);
        flat.add(&block(0., 3.32, -2., 2., 1.0, DOOR_HEAD));
        door.cut(&flat.rotate(0., 0., a).translate(sx, sy, 0.));
    }
    // A disc under the cell stiffens the door against a thumb. It ends 0.40 before the lugs of the holder and
    // stays whole beside the ring, where the stress is highest.
    door.add(&cyl(x, YC + back, 8.70, 0.5, 1.50));
    let lips: Vec<_> = [-7., 7.]
        .into_iter()
        .map(|a| {
            &block(x + a - 1.8, x + a + 1.8, 23.55, 26.50, 1.36, 2.36)
                + &block(x + a - 1.8, x + a + 1.8, 23.48, 24.60, 0.5, 2.36)
        })
        .collect();
    door.add(&union(&lips));
    let opening = &pad(x, 23.90, 1.87, 24.95, -2.0, 1.3, 1.65) + &cyl(sx, sy, 3.67, -1.0, 3.20);

    let at = |q: &M| {
        let q = if pos > 0. {
            q.mirror([1., 0., 0.])
        } else {
            q.clone()
        };
        q.translate(sx, DOOR_AXIS, 0.)
    };

    // Slide the nut in from the rear before fitting the holder and wires.
    let foot = cyl(0., 0., 2.31, 2.90, DOOR_NUT);
    let mut cheek = block(-2.80, 2.80, -3.20, 1.10, 3.94, post.cheek);
    if end {
        // Clear Option at the outside doors and follow the holder arc.
        let [front, bottom] = post.cut;
        cheek.cut(&block(1.78, 4., front, 3., bottom, 8.));
        // Square off the thin end of the chamfer beside the nut.
        cheek.cut(&block(-3., -1.78, 0.43, 2., 3.94, 6.04));
        let points: Vec<_> = [3.94, 7.2]
            .into_iter()
            .flat_map(|h| [[-2.88, 0.35], [-1.75, 1.48], [-2.88, 1.48]].map(|[u, v]| [u, v, h]))
            .collect();
        cheek.cut(&M::hull_pts(&points));
    }
    let anchor = &foot + &cheek;

    // The door rim bears against the base on both sides of the screw axis.
    // The post stays 0.30 clear. The rear bearing also traps the nut.
    let wide = 3.73 + play;
    let mut ledge =
        &block(-wide, wide, -3.70, 0.79, 2.60, 3.62) - &along(cyl(0., 0., 2.64, 2., 4.), play);
    let points: Vec<_> = [2., 4.]
        .into_iter()
        .flat_map(|h| {
            [[-4. - play, -0.80 - play], [-1.8, 1.40], [-4. - play, 1.40]].map(|[u, v]| [u, v, h])
        })
        .collect();
    ledge.cut(&M::hull_pts(&points));
    let mut rear = block(0.52, 1.62, 4.15, 5.90, 0.52, 2.60);
    rear.add(&block(-0.10 + 0.25 * play, 1.62, 4.12, 5.90, 1.36, 4.00));
    rear.add(&block(0.50, 1.62, 4.15, 5.35, 2.60, 5.72));
    rear.add(&block(0.30, 1.62, 2.72, 5.32, 2.60, 5.72));
    let inner = if end { -0.52 } else { -1.31 };
    rear.add(&block(inner, 1.62, 2.65, 3.76, 2.60, 5.72));
    #[allow(clippy::approx_constant)] // a width
    let wide = 3.14 + play;
    let notch = at(&block(-wide, wide, -3.54, -1.20, 3.65, 8.00));
    let mut socket_cut = cyl(sx, sy, 3.67, 0., 3.16);
    let wide = 4.07 + 2. * play;
    socket_cut.add(&at(&block(-wide, wide, -4.1, 1.13, 2.40, 3.95)));
    socket_cut.add(&at(&block(-1.65, 1.97 + play, 2.30, 6.54, 2.30, 6.12)));

    let top = post.pocket;
    let mut nut_pocket = cyl(sx, DOOR_AXIS, 1., 2.40, top);
    // Open the wall behind the bore up to the roof. At the ends take out the narrow
    // walls beside the key there as well.
    if end && post.open {
        let mut q = block(-1., 1.78, -1.03, 2.35, 6.04, top);
        q.add(&block(1.70, 2.10, -1.03, 2.35, 6.25, top));
        q.add(&block(0., 2.10, 2.30, 6.54, 2.30, top - 0.10));
        nut_pocket.add(&at(&(&q - &foot)));
    } else if end {
        let q = block(0., 2.10 + play, 2.30, 6.54, 2.30, 6.04);
        nut_pocket.add(&at(&(&q - &foot)));
        nut_pocket.add(&at(&block(-1., 1., 0., 1.10, 6.04, top)));
    } else if post.open {
        nut_pocket.add(&at(&block(-1., 1., 0., 1.10, 6.04, top)));
    }
    nut_pocket.add(&at(&block(-1.78, 1.78, -1.03, 6.55, DOOR_NUT, 6.04)));
    nut_pocket.add(&at(
        &(&block(-1.78, 1.78, 1.10, 6.55, 2.4, DOOR_NUT) - &foot)
    ));
    nut_pocket.add(&at(&nut(ACROSS, 1.65)
        .rotate(0., 0., 30.)
        .translate(0., 0., DOOR_NUT)));

    // Two stops by the positive shelf, lower capture on the uncut floor.
    let beside = |a: f64, b: f64, y: f64, rear: f64, z: f64, top: f64| {
        let (p, q) = (x + pos * a, x + pos * b);
        block(p.min(q), p.max(q), y, rear, z, top)
    };
    let stops: Vec<_> = [7.1, 17.5]
        .into_iter()
        .map(|y| {
            &beside(12.03, 13.46, y, y + 2., 0.40, 1.36)
                + &beside(13.36, 14.39, y, y + 2., 0.40, 2.80)
        })
        .collect();
    let stops = union(&stops);
    Bay {
        door: low(&door),
        opening: low(&opening),
        ledge: low(&at(&ledge)),
        notch: low(&notch),
        rear: low(&at(&rear)),
        stand: low(&(&stops + &at(&(&ledge + &rear)))),
        post: low(&at(&anchor)),
        nut_pocket: low(&nut_pocket),
        socket_cut: low(&socket_cut),
        screw: low(&screw(sx, DOOR_AXIS, DOOR_HEAD)),
        holder: hollow,
        lugs,
        high,
        wire,
        coin,
        nut: low(&at(&nut(3.2, 1.30)
            .rotate(0., 0., 30.)
            .translate(0., 0., DOOR_NUT))),
        xy: [sx, DOOR_AXIS],
    }
}
