//! Simple 3D models of the parts under the board that KiCad has none of, out of blocks, in mm as one looks at the part.
use super::foot::socket::{SOCKET, socket};

type Color = [f64; 3];
const METAL: Color = [0.8, 0.8, 0.82];
const DARK: Color = [0.06, 0.06, 0.06];

/// x, x, y, y, z, z.
fn block(color: Color, [a, b, c, d, z, t]: [f64; 6]) -> String {
    let inch = |v: [f64; 3]| {
        let [x, y, z] = v.map(|v| v / 2.54);
        format!("{x:.4} {y:.4} {z:.4}")
    };
    let middle = inch([(a + b) / 2., (c + d) / 2., (z + t) / 2.]);
    let size = inch([b - a, d - c, t - z]);
    let [red, green, blue] = color;
    format!(
        "Transform {{ translation {middle} children Shape {{ appearance Appearance {{ material Material {{ diffuseColor {red} {green} {blue} }} }} geometry Box {{ size {size} }} }} }}\n"
    )
}

pub fn models() -> [(&'static str, String); 3] {
    let build = |blocks: &[(Color, [f64; 6])]| {
        let blocks = blocks.iter().map(|(c, b)| block(*c, *b));
        "#VRML V2.0 utf8\n".to_owned() + &blocks.collect::<String>()
    };
    let ([a, b, c, d], deep) = socket().body.expect("a body");
    let port = 1.6;
    [
        (
            "xiao-flat",
            build(&[
                (DARK, [-8.89, 8.89, -10.4775, 10.4775, 0., 1.25]),
                (METAL, [-6.3, 6.3, -5., 5.6, 1.25, 3.25]),
                (METAL, [-4.47, 4.47, 4.7, 12.0, 1.25, 4.46]),
                (METAL, [-1.6, 1.6, -9.9, -8.3, 1.25, 2.2]),
            ]),
        ),
        (
            "GT-USB-7040C",
            build(&[
                (DARK, [a, b, c, d, 0.02, deep]),
                (
                    METAL,
                    [a + 0.1, b - 0.1, c + 1.2, d - 1.4, 0.03, deep + 0.02],
                ),
                (
                    METAL,
                    [-4.47, 4.47, d, d + 1.2, SOCKET - port, SOCKET + port],
                ),
            ]),
        ),
        (
            "slide",
            build(&[
                (DARK, [-3.5, 3.5, -1.3, 1.7, 0.05, 1.4]),
                (METAL, [-1.4, -0.1, 1.63, 3.13, 0.1, 1.2]),
            ]),
        ),
    ]
}
