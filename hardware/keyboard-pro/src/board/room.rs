//! Room of the parts on both sides of the board.
use super::{
    Board, far,
    foot::{self, Kind},
};
use crate::case::POST;

impl Board<'_> {
    /// What the rules of KiCad do not know: joints under switches, and parts on the underside in each other's way.
    pub fn conflicts(&self) -> Vec<String> {
        [self.joints(), self.underside()].concat()
    }

    /// Joints that would meet a switch or the sleeve of a case screw on the upper side.
    fn joints(&self) -> Vec<String> {
        let mut out = vec![];
        for q in &self.parts {
            let holes = q.foot.pads.iter();
            for pad in holes.filter(|p| matches!(p.kind, Kind::Hole(..))) {
                let at = q.place([pad.x, pad.y]);
                for p in &self.parts {
                    if let Some(top) = p.foot.top {
                        let gap = far(&p.rect(top), at) - pad.w / 2.;
                        if gap < 0.15 {
                            out.push(format!(
                                "joint {}.{} is {gap:.2} from the switch {}",
                                q.id, pad.n, p.id
                            ));
                        }
                    }
                    if p.foot.name == foot::SCREW {
                        let gap = (at[0] - p.at[0]).hypot(at[1] - p.at[1]) - 3.1 - pad.w / 2.;
                        if gap < 0. {
                            out.push(format!(
                                "joint {}.{} is {gap:.2} from the sleeve {}",
                                q.id, pad.n, p.id
                            ));
                        }
                    }
                }
            }
        }
        out
    }

    fn underside(&self) -> Vec<String> {
        let mut out = vec![];
        let boxes: Vec<_> = self
            .parts
            .iter()
            .flat_map(|p| {
                p.foot
                    .under
                    .iter()
                    .map(move |u| (p, p.rect([u[0], u[1], u[2], u[3]])))
            })
            .collect();
        let mut hard = vec![];
        for p in &self.parts {
            let mx = p.foot.top.is_some();
            for pad in &p.foot.pads {
                // Pegs of the switches stand 1.7 out below, joints about 1.
                let peg = mx && pad.w != 3.0 || pad.w >= 3.0 && !mx;
                if !matches!(pad.kind, Kind::Smd) && (!pad.n.is_empty() || peg) {
                    hard.push((p, p.rect(pad.rect())));
                }
            }
            // Posts of the case screws, and heads of the screws of the stabilisers.
            let post = [[0., 0., POST]];
            let round = if p.foot.name == foot::SCREW {
                &post
            } else {
                &p.foot.free[..]
            };
            for &[x, y, r] in round {
                for (q, body) in &boxes {
                    let d = far(body, p.place([x, y])) - r;
                    if d < 0.05 {
                        out.push(format!(
                            "under the board {} is {d:.2} from the round place of {}",
                            q.id, p.id
                        ));
                    }
                }
            }
        }
        for (i, (p, a)) in boxes.iter().enumerate() {
            let others = boxes[i + 1..].iter().chain(&hard);
            for (q, c) in others.filter(|(q, _)| q.id != p.id && q.id != "A1") {
                let gap = (a[0] - c[1])
                    .max(c[0] - a[1])
                    .max((a[2] - c[3]).max(c[2] - a[3]));
                if gap < 0.1 {
                    out.push(format!("under the board {} and {}: {gap:.2}", p.id, q.id));
                }
            }
        }
        out
    }
}
