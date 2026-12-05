//! NIST CTC-03, the sheet-metal bracket, rebuilt piece by piece from numbers read off NIST's STEP.
//!
//! The part is one sheet T = 1.90754 thick (0.0751 in) bent to an inside radius of 6.35 (1/4 in),
//! so an outside radius of 8.25754: a web at z = 76.2, walls bent down off its two long edges with
//! flanges bent out from their feet, walls bent up off its two short edges, and off the right one
//! a tab bent out at 45°. Each flat piece is a prism of its own outline (lines and arcs, its holes
//! and slots inner loops of that outline) swept through the sheet; each bend is a prism of its
//! section, the ring between the inside and the outside arc, swept along the bend's axis; and the
//! pieces are united face to face where the sheet runs on from one into the next.
//!
//! * The web (z 76.2 to 78.10754) spans x −241.3 to 0 and y 59.98972 to 425.45508, and between
//!   x −232.41 and −8.89 runs on to y 58.08726 and 426.38726, into its long bends (centred at
//!   z = 69.85): its corners are relieved 8.89 inward of the long walls' ends. It is pierced by
//!   four holes of 5/8 in at x = −38.1, 1.75 in apart, one of 1 1/2 in, one of 2 in, and two slots
//!   of 3/4 in whose ends are 3.5 in apart.
//! * The long walls (y 49.82972 to 51.73726 and 432.73726 to 434.6448) stand from z = 8.25754 to
//!   69.85, cut back to z = 57.27954 within 8.89 of their ends; the flanges (z 0 to 1.90754) run
//!   out to y = 0 and 485.4448, their corners chamfered 12.7, each notched (the notch's corners
//!   rounded to 6.35) and drilled twice (0.438 in).
//! * The short walls (x 6.35 to 8.25754 and −249.55754 to −247.65) rise from bends centred at
//!   z = 84.45754 over y 59.98972 to 425.45508: the left one to z = 128.90754, its top corners
//!   chamfered 25.4; the right one to z = 116.20754, its top corners rounded to 12.7, stepped down
//!   to 100.96754 by 45° chamfers and, between y 181.12486 and 308.12486 (5 in), carried up to
//!   113.56594, where the tab is bent off it about (14.60754, y, 113.56594).
//! * The tab runs 2.41 in on from its bend, its outer corners rounded to 12.7, and is pierced by a
//!   hole of 1.065 in at 1.21 in out and four of 3/16 in at 0.66 and 1.91 in out, 1.5 in apart.
//!
//! Every feature of the reference is built; nothing is left out. The coplanar faces of pieces
//! united side by side (a wall's end, its bend's and its flange's) stay separate faces, so the
//! solid has 133 faces where the reference has 120 (and the reference's whole circles are two
//! faces each).
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::geom::{Frame, V};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{add, cross, scale};
use std::f64::consts::FRAC_1_SQRT_2;

/// The sheet's thickness (0.0751 in), its bends' inside radius (1/4 in) and their outside one.
const T: f64 = 1.90754;
const R: f64 = 6.35;
const RO: f64 = R + T;

/// The web's ends in x, its floor, and the insets of its corner reliefs.
const X_LEFT: f64 = -241.3;
const X_RIGHT: f64 = 0.;
const WEB: f64 = 76.2;
const RELIEF_LEFT: f64 = -232.41;
const RELIEF_RIGHT: f64 = -8.89;

/// The short walls' bends run over y from `SIDE_FRONT` to `SIDE_BACK`; the long walls' upper bends
/// are centred at y `FRONT_BEND` and `BACK_BEND`, z `LONG_BEND`; their lower bends at z = RO.
const SIDE_FRONT: f64 = 59.98972;
const SIDE_BACK: f64 = 425.45508;
const FRONT_BEND: f64 = 58.08726;
const BACK_BEND: f64 = 426.38726;
const LONG_BEND: f64 = 69.85;
const FRONT_FOOT: f64 = 43.47972;
const BACK_FOOT: f64 = 440.9948;
/// Where the long walls are cut back to, within the corner reliefs.
const RELIEF_FLOOR: f64 = 57.27954;
/// The flanges' outer edges.
const FRONT_EDGE: f64 = 0.;
const BACK_EDGE: f64 = 485.4448;

/// The short walls' bends are centred at z = `SIDE_BEND` (the web's top and R).
const SIDE_BEND: f64 = WEB + T + R;

/// The tab's bend (its axis along y) and its extent in y; how far it runs on from the bend, and
/// its holes' distances out from the bend.
const TAB_BEND: [f64; 2] = [14.60754, 113.56594];
const TAB_FROM: f64 = 181.12486;
const TAB_TO: f64 = 308.12486;
const TAB_LENGTH: f64 = 2.41 * 25.4;
const TAB_ROUND: f64 = 12.7;

/// A plane of sketching: points (a, b) are o + a u + b v, its normal u × v.
struct Plane { o: V, u: V, v: V }

impl Plane {
    /// The plane x = 0, sketched in (y, z), facing +x.
    fn yz() -> Plane { Plane { o: [0.; 3], u: [0., 1., 0.], v: [0., 0., 1.] } }
    /// The plane y = 0, sketched in (x, z), facing −y.
    fn xz() -> Plane { Plane { o: [0.; 3], u: [1., 0., 0.], v: [0., 0., 1.] } }
    /// The plane z = 0, sketched in (x, y), facing +z.
    fn xy() -> Plane { Plane { o: [0.; 3], u: [1., 0., 0.], v: [0., 1., 0.] } }

    fn normal(&self) -> V { cross(self.u, self.v) }
    fn at(&self, p: [f64; 2]) -> V { add(self.o, add(scale(self.u, p[0]), scale(self.v, p[1]))) }
    /// The point at `deg` degrees round the circle of radius `r` about `c`, counted from u to v.
    fn on(c: [f64; 2], r: f64, deg: f64) -> [f64; 2] {
        let a = deg.to_radians();
        [c[0] + r * a.cos(), c[1] + r * a.sin()]
    }
    fn line(&self, a: [f64; 2], b: [f64; 2]) -> ProfileEdge {
        ProfileEdge::Line { a: self.at(a), b: self.at(b) }
    }
    /// The frame about `c` in which the plane's angles are read, from u towards v.
    fn frame(&self, c: [f64; 2]) -> Frame { Frame::new(self.at(c), self.normal(), self.u) }
    /// The arc of radius `r` about `c` between the angles `from` and `to` (degrees, either way).
    fn arc(&self, c: [f64; 2], r: f64, from: f64, to: f64) -> ProfileEdge {
        let span = [from.min(to).to_radians(), from.max(to).to_radians()];
        ProfileEdge::Arc { frame: self.frame(c), r, span: Some(span) }
    }
    /// The whole circle of radius `r` about `c`.
    fn circle(&self, c: [f64; 2], r: f64) -> Vec<ProfileEdge> {
        vec![ProfileEdge::Arc { frame: self.frame(c), r, span: None }]
    }
    /// The closed polygon through `points`.
    fn polygon(&self, points: &[[f64; 2]]) -> Vec<ProfileEdge> {
        (0..points.len()).map(|k| self.line(points[k], points[(k + 1) % points.len()])).collect()
    }
    fn profile(&self, loops: Vec<Vec<ProfileEdge>>) -> Profile {
        Profile { origin: self.o, normal: self.normal(), loops, names: Vec::new() }
    }
    /// The region `loops` bound swept between `lo` and `hi` along the axis the plane faces (the
    /// plane through the origin, square to an axis).
    fn slab(&self, loops: Vec<Vec<ProfileEdge>>, lo: f64, hi: f64) -> Result<Brep, String> {
        let n = self.normal();
        let k = (0..3).max_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs())).unwrap_or(0);
        Ok(prism(&self.profile(loops), lo * n[k], hi * n[k])?)
    }
    /// The bend about `c` from `from` to `to` degrees: the ring between the inside radius and the
    /// outside one, closed by the sheet's two ends.
    fn bend(&self, c: [f64; 2], from: f64, to: f64) -> Vec<ProfileEdge> {
        vec![self.arc(c, R, from, to), self.line(Plane::on(c, R, to), Plane::on(c, RO, to)),
             self.arc(c, RO, from, to), self.line(Plane::on(c, RO, from), Plane::on(c, R, from))]
    }
}

/// The stadium of radius `r` along the line x = `x`, its ends centred at y = `y0` and `y1`.
fn slot(p: &Plane, x: f64, y0: f64, y1: f64, r: f64) -> Vec<ProfileEdge> {
    vec![p.arc([x, y0], r, 180., 360.), p.line([x + r, y0], [x + r, y1]),
         p.arc([x, y1], r, 0., 180.), p.line([x - r, y1], [x - r, y0])]
}

/// The web, its corners relieved, with its holes and slots.
fn web() -> Result<Brep, String> {
    let p = Plane::xy();
    let outline = p.polygon(&[[X_LEFT, SIDE_FRONT], [RELIEF_LEFT, SIDE_FRONT],
        [RELIEF_LEFT, FRONT_BEND], [RELIEF_RIGHT, FRONT_BEND], [RELIEF_RIGHT, SIDE_FRONT],
        [X_RIGHT, SIDE_FRONT], [X_RIGHT, SIDE_BACK], [RELIEF_RIGHT, SIDE_BACK],
        [RELIEF_RIGHT, BACK_BEND], [RELIEF_LEFT, BACK_BEND], [RELIEF_LEFT, SIDE_BACK],
        [X_LEFT, SIDE_BACK]]);
    let mut loops = vec![outline];
    // four holes of 5/8 in, 1.75 in apart
    for y in [96.774, 141.224, 185.674, 230.124] {
        loops.push(p.circle([-38.1, y], 7.9375));
    }
    // holes of 1 1/2 in and of 2 in
    loops.push(p.circle([-63.0174, 331.5208], 19.05));
    loops.push(p.circle([-151.9174, 356.9208], 25.4));
    // two slots of 3/4 in
    for x in [-126.5174, -190.0174] {
        loops.push(slot(&p, x, 122.0724, 210.9724, 9.525));
    }
    p.slab(loops, WEB, WEB + T).map_err(|e| format!("the web: {e}"))
}

/// A long wall with its two bends and its flange (its outline's loops): the upper bend centred at
/// y = `bend`, the wall from y = `wall` through the sheet, the lower bend centred at y = `foot`;
/// the back one where `back`, else the front one.
fn long_side(bend: f64, wall: f64, foot: f64, flange: Vec<Vec<ProfileEdge>>, back: bool)
    -> Result<Brep, String> {
    let yz = Plane::yz();
    // the upper bend, from the web down into the wall, short of the corner reliefs
    let (web_end, wall_top) = if back { (0., 90.) } else { (90., 180.) };
    let section = yz.bend([bend, LONG_BEND], web_end, wall_top);
    let upper = yz.slab(vec![section], RELIEF_LEFT, RELIEF_RIGHT)?;
    // the wall, cut back at its ends
    let xz = Plane::xz();
    let stand = xz.polygon(&[[X_LEFT, RO], [X_RIGHT, RO], [X_RIGHT, RELIEF_FLOOR],
        [RELIEF_RIGHT, RELIEF_FLOOR], [RELIEF_RIGHT, LONG_BEND], [RELIEF_LEFT, LONG_BEND],
        [RELIEF_LEFT, RELIEF_FLOOR], [X_LEFT, RELIEF_FLOOR]]);
    let standing = xz.slab(vec![stand], wall, wall + T)?;
    // the lower bend, from the wall out into the flange
    let (wall_foot, flange_end) = if back { (180., 270.) } else { (270., 360.) };
    let lower = yz.slab(vec![yz.bend([foot, RO], wall_foot, flange_end)], X_LEFT, X_RIGHT)?;
    let flat = Plane::xy().slab(flange, 0., T)?;
    let mut b = combined(&upper, &standing, Op::Union, 0.)?;
    b = combined(&b, &lower, Op::Union, 0.)?;
    Ok(combined(&b, &flat, Op::Union, 0.)?)
}

/// The front flange's outline: chamfered corners and a notch, and two holes.
fn front_flange() -> Vec<Vec<ProfileEdge>> {
    let p = Plane::xy();
    let (y0, y1) = (FRONT_EDGE, FRONT_FOOT);
    let (notch, deep) = (25.4, 31.75);
    let outer = vec![p.line([X_LEFT, y1], [X_LEFT, y0 + 12.7]),
        p.line([X_LEFT, y0 + 12.7], [-228.6, y0]), p.line([-228.6, y0], [-184.15, y0]),
        p.line([-184.15, y0], [-184.15, notch]), p.arc([-177.8, notch], 6.35, 90., 180.),
        p.line([-177.8, deep], [-63.5, deep]), p.arc([-63.5, notch], 6.35, 0., 90.),
        p.line([-57.15, notch], [-57.15, y0]), p.line([-57.15, y0], [-12.7, y0]),
        p.line([-12.7, y0], [X_RIGHT, y0 + 12.7]), p.line([X_RIGHT, y0 + 12.7], [X_RIGHT, y1]),
        p.line([X_RIGHT, y1], [X_LEFT, y1])];
    vec![outer, p.circle([-222.25, 19.05], 5.5626), p.circle([-19.05, 19.05], 5.5626)]
}

/// The back flange's outline: chamfered corners and a notch rounded at its mouth, and two holes.
fn back_flange() -> Vec<Vec<ProfileEdge>> {
    let p = Plane::xy();
    let (y0, y1) = (BACK_FOOT, BACK_EDGE);
    let (mouth, deep) = (479.0948, 453.6948);
    let floor = deep + 6.35;
    let outer = vec![p.line([X_LEFT, y0], [X_RIGHT, y0]),
        p.line([X_RIGHT, y0], [X_RIGHT, y1 - 12.7]), p.line([X_RIGHT, y1 - 12.7], [-12.7, y1]),
        p.line([-12.7, y1], [-50.8, y1]), p.arc([-50.8, mouth], 6.35, 90., 180.),
        p.line([-57.15, mouth], [-57.15, floor]), p.arc([-63.5, floor], 6.35, 270., 360.),
        p.line([-63.5, deep], [-177.8, deep]), p.arc([-177.8, floor], 6.35, 180., 270.),
        p.line([-184.15, floor], [-184.15, mouth]), p.arc([-190.5, mouth], 6.35, 0., 90.),
        p.line([-190.5, y1], [-228.6, y1]), p.line([-228.6, y1], [X_LEFT, y1 - 12.7]),
        p.line([X_LEFT, y1 - 12.7], [X_LEFT, y0])];
    vec![outer, p.circle([-222.25, 466.3948], 5.5626), p.circle([-19.05, 466.3948], 5.5626)]
}

/// The right short wall, its bend from the web, and the tab bent off it.
fn right_side() -> Result<Brep, String> {
    let xz = Plane::xz();
    let bend = xz.slab(vec![xz.bend([X_RIGHT, SIDE_BEND], 270., 360.)], SIDE_FRONT, SIDE_BACK)?;
    // the wall's outline in (y, z): rounded above its ends, chamfered down either side of the tab
    let yz = Plane::yz();
    let (top, step, tab) = (116.20754, 100.96754, TAB_BEND[1]);
    let (c0, c1) = ([SIDE_FRONT + 12.7, top - 12.7], [SIDE_BACK - 12.7, top - 12.7]);
    let outline = vec![yz.line([SIDE_FRONT, SIDE_BEND], [SIDE_BACK, SIDE_BEND]),
        yz.line([SIDE_BACK, SIDE_BEND], [SIDE_BACK, c1[1]]), yz.arc(c1, 12.7, 0., 90.),
        yz.line([c1[0], top], [386.86486, top]), yz.line([386.86486, top], [371.62486, step]),
        yz.line([371.62486, step], [TAB_TO, step]), yz.line([TAB_TO, step], [TAB_TO, tab]),
        yz.line([TAB_TO, tab], [TAB_FROM, tab]), yz.line([TAB_FROM, tab], [TAB_FROM, step]),
        yz.line([TAB_FROM, step], [117.62486, step]), yz.line([117.62486, step], [102.38486, top]),
        yz.line([102.38486, top], [c0[0], top]), yz.arc(c0, 12.7, 90., 180.),
        yz.line([SIDE_FRONT, c0[1]], [SIDE_FRONT, SIDE_BEND])];
    let wall = yz.slab(vec![outline], X_RIGHT + R, X_RIGHT + RO)?;
    // the tab's bend, 45° on from the wall
    let tab_bend = xz.slab(vec![xz.bend(TAB_BEND, 135., 180.)], TAB_FROM, TAB_TO)?;
    let mut b = combined(&bend, &wall, Op::Union, 0.)?;
    b = combined(&b, &tab_bend, Op::Union, 0.)?;
    Ok(combined(&b, &tab_plate()?, Op::Union, 0.)?)
}

/// The tab's flat: sketched on its inside face from the end of its bend, in (y, distance out),
/// its outer corners rounded, its holes inner loops; swept through the sheet.
fn tab_plate() -> Result<Brep, String> {
    let s = FRAC_1_SQRT_2;
    let start = Plane::on(TAB_BEND, R, 135.);
    let p = Plane { o: [start[0], 0., start[1]], u: [0., 1., 0.], v: [s, 0., s] };
    let (a, b, l) = (TAB_FROM, TAB_TO, TAB_LENGTH);
    let r = TAB_ROUND;
    let outer = vec![p.line([a, 0.], [b, 0.]), p.line([b, 0.], [b, l - r]),
        p.arc([b - r, l - r], r, 0., 90.), p.line([b - r, l], [a + r, l]),
        p.arc([a + r, l - r], r, 90., 180.), p.line([a, l - r], [a, 0.])];
    let mut loops = vec![outer, p.circle([244.62486, 1.21 * 25.4], 13.5255)];
    for y in [225.57486, 263.67486] {
        for out in [0.66, 1.91] {
            loops.push(p.circle([y, out * 25.4], 2.38125));
        }
    }
    // the plane faces away from the sheet, which lies behind it
    prism(&p.profile(loops), -T, 0.).map_err(|e| format!("the tab: {e}"))
}

/// The left short wall and its bend from the web.
fn left_side() -> Result<Brep, String> {
    let xz = Plane::xz();
    let bend = xz.slab(vec![xz.bend([X_LEFT, SIDE_BEND], 180., 270.)], SIDE_FRONT, SIDE_BACK)?;
    let yz = Plane::yz();
    let (top, chamfer) = (128.90754, 25.4);
    let outline = yz.polygon(&[[SIDE_FRONT, SIDE_BEND], [SIDE_BACK, SIDE_BEND],
        [SIDE_BACK, top - chamfer], [SIDE_BACK - chamfer, top], [SIDE_FRONT + chamfer, top],
        [SIDE_FRONT, top - chamfer]]);
    let wall = yz.slab(vec![outline], X_LEFT - RO, X_LEFT - R)?;
    Ok(combined(&bend, &wall, Op::Union, 0.)?)
}

pub fn build() -> Result<Brep, String> {
    let mut b = web()?;
    let front = long_side(FRONT_BEND, FRONT_BEND - R - T, FRONT_FOOT, front_flange(), false)
        .map_err(|e| format!("the front wall: {e}"))?;
    b = combined(&b, &front, Op::Union, 0.).map_err(|e| format!("joining the front wall: {e}"))?;
    let back = long_side(BACK_BEND, BACK_BEND + R, BACK_FOOT, back_flange(), true)
        .map_err(|e| format!("the back wall: {e}"))?;
    b = combined(&b, &back, Op::Union, 0.).map_err(|e| format!("joining the back wall: {e}"))?;
    let right = right_side().map_err(|e| format!("the right wall: {e}"))?;
    b = combined(&b, &right, Op::Union, 0.).map_err(|e| format!("joining the right wall: {e}"))?;
    let left = left_side().map_err(|e| format!("the left wall: {e}"))?;
    Ok(combined(&b, &left, Op::Union, 0.).map_err(|e| format!("joining the left wall: {e}"))?)
}
