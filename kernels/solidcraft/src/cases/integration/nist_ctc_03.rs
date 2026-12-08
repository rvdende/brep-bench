//! NIST CTC-03, the sheet-metal bracket, built piece by piece from numbers read off NIST's STEP
//! file (none read at run time), as cad-kernel's file builds it.
//!
//! The part is one sheet T = 1.90754 thick (0.0751 in) bent to an inside radius of 6.35 (1/4 in),
//! an outside radius of 8.25754: a web at z = 76.2, walls bent down off its two long edges with
//! flanges bent out from their feet, walls bent up off its two short edges, and off the right one
//! a tab bent out at 45°. Each flat piece is its outline (lines and arcs, its holes and slots
//! holes of the region) extruded through the sheet; each bend is its section, the ring between
//! the inside and the outside arc, extruded along the bend's axis; and the pieces are united
//! where the sheet runs on from one into the next. (SolidCraft's sheet-metal flanges are a
//! feature of the app, above the kernel the runner builds on.)
//!
//! * The web (z 76.2 to 78.10754) spans x −241.3 to 0 and y 59.98972 to 425.45508, and between
//!   x −232.41 and −8.89 runs on to y 58.08726 and 426.38726, into its long bends (centred at
//!   z = 69.85). It is pierced by four holes of 5/8 in at x = −38.1, 1.75 in apart, one of
//!   1 1/2 in, one of 2 in, and two slots of 3/4 in whose ends are 3.5 in apart.
//! * The long walls (y 49.82972 to 51.73726 and 432.73726 to 434.6448) stand from z = 8.25754 to
//!   69.85, cut back to z = 57.27954 within 8.89 of their ends; the flanges (z 0 to 1.90754) run
//!   out to y = 0 and 485.4448, their corners chamfered 12.7, each notched (the notch's corners
//!   rounded 6.35) and drilled twice (0.438 in).
//! * The short walls (x 6.35 to 8.25754 and −249.55754 to −247.65) rise from bends centred at
//!   z = 84.45754 over y 59.98972 to 425.45508: the left one to z = 128.90754, its top corners
//!   chamfered 25.4; the right one to z = 116.20754, its top corners rounded 12.7, stepped down
//!   to 100.96754 by 45° chamfers and, between y 181.12486 and 308.12486 (5 in), carried up to
//!   113.56594, where the tab is bent off it about (14.60754, y, 113.56594).
//! * The tab runs 2.41 in on from its bend, its outer corners rounded 12.7, and is pierced by a
//!   hole of 1.065 in at 1.21 in out and four of 3/16 in at 0.66 and 1.91 in out, 1.5 in apart.
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::FRAC_1_SQRT_2;

/// The sheet's thickness (0.0751 in), its bends' inside radius (1/4 in) and their outside one.
const T: f64 = 1.90754;
const RI: f64 = 6.35;
const RO: f64 = RI + T;

/// The web's ends in x, its floor, and the insets of its corner reliefs.
const X_LEFT: f64 = -241.3;
const X_RIGHT: f64 = 0.0;
const WEB: f64 = 76.2;
const RELIEF_LEFT: f64 = -232.41;
const RELIEF_RIGHT: f64 = -8.89;

/// The short walls' bends run over y from `SIDE_FRONT` to `SIDE_BACK`; the long walls' upper
/// bends are centred at y `FRONT_BEND` and `BACK_BEND`, z `LONG_BEND`; their lower bends at
/// z = RO, y `FRONT_FOOT` and `BACK_FOOT`.
const SIDE_FRONT: f64 = 59.98972;
const SIDE_BACK: f64 = 425.45508;
const FRONT_BEND: f64 = 58.08726;
const BACK_BEND: f64 = 426.38726;
const LONG_BEND: f64 = 69.85;
const FRONT_FOOT: f64 = 43.47972;
const BACK_FOOT: f64 = 440.9948;
/// Where the long walls are cut back to, within the corner reliefs; the flanges' outer edges.
const RELIEF_FLOOR: f64 = 57.27954;
const FRONT_EDGE: f64 = 0.0;
const BACK_EDGE: f64 = 485.4448;
/// The short walls' bends are centred at z = `SIDE_BEND` (the web's top and RI).
const SIDE_BEND: f64 = WEB + T + RI;

/// The tab's bend (its axis along y, at (x, z)) and its extent in y; how far it runs on from the
/// bend, and its corners' round.
const TAB_BEND: (f64, f64) = (14.60754, 113.56594);
const TAB_FROM: f64 = 181.12486;
const TAB_TO: f64 = 308.12486;
const TAB_LENGTH: f64 = 2.41 * 25.4;
const TAB_ROUND: f64 = 12.7;

/// The plane x = 0 drawn in (y, z), y = 0 in (x, z) and z = 0 in (x, y).
fn yz() -> Plane {
    Plane { origin: Vec3::ZERO, x: Vec3::Y, y: Vec3::Z }
}

fn xz() -> Plane {
    Plane { origin: Vec3::ZERO, x: Vec3::X, y: Vec3::Z }
}

fn xy() -> Plane {
    Plane::XY
}

fn line(a: (f64, f64), b: (f64, f64)) -> Seg2 {
    Seg2::Line { a: v2(a.0, a.1), b: v2(b.0, b.1) }
}

/// The point `deg` degrees round the circle of radius `r` about `c`.
fn on(c: (f64, f64), r: f64, deg: f64) -> (f64, f64) {
    let a = deg.to_radians();
    (c.0 + r * a.cos(), c.1 + r * a.sin())
}

/// The arc of radius `r` about `c` from the angle `from` to `to` (degrees, either way round).
fn arc(c: (f64, f64), r: f64, from: f64, to: f64) -> Seg2 {
    Seg2::Arc { center: v2(c.0, c.1), radius: r, start: from.to_radians(), sweep: (to - from).to_radians() }
}

fn closed(points: &[(f64, f64)]) -> Loop2 {
    Loop2 { segs: (0..points.len()).map(|k| line(points[k], points[(k + 1) % points.len()])).collect() }
}

fn circle(c: (f64, f64), r: f64) -> Loop2 {
    Loop2::circle(v2(c.0, c.1), r)
}

/// A bend's section about `c` from `from` to `to` degrees: the ring between the inside radius and
/// the outside one, closed by the sheet's two ends.
fn bend(c: (f64, f64), from: f64, to: f64) -> Loop2 {
    Loop2 { segs: vec![arc(c, RI, from, to), line(on(c, RI, to), on(c, RO, to)), arc(c, RO, to, from), line(on(c, RO, from), on(c, RI, from))] }
}

/// The region of `outer` less `holes` on `plane`, a plane through the origin square to an axis,
/// extruded between `lo` and `hi` along that axis.
fn slab(plane: &Plane, outer: Loop2, holes: Vec<Loop2>, lo: f64, hi: f64) -> R<Body> {
    let n = plane.x.cross(plane.y);
    let k = [n.x, n.y, n.z].into_iter().fold(0.0, |m: f64, c| if c.abs() > m.abs() { c } else { m });
    extrude(plane, Region2 { outer, holes }, lo * k, hi * k)
}

/// The stadium of radius `r` along the line x = `x`, its ends centred at y = `y0` and `y1`.
fn slot(x: f64, y0: f64, y1: f64, r: f64) -> Loop2 {
    Loop2 { segs: vec![arc((x, y0), r, 180.0, 360.0), line((x + r, y0), (x + r, y1)), arc((x, y1), r, 0.0, 180.0), line((x - r, y1), (x - r, y0))] }
}

/// The web, its corners relieved, with its holes and slots.
fn web() -> R<Body> {
    let outline = closed(&[
        (X_LEFT, SIDE_FRONT), (RELIEF_LEFT, SIDE_FRONT), (RELIEF_LEFT, FRONT_BEND), (RELIEF_RIGHT, FRONT_BEND),
        (RELIEF_RIGHT, SIDE_FRONT), (X_RIGHT, SIDE_FRONT), (X_RIGHT, SIDE_BACK), (RELIEF_RIGHT, SIDE_BACK),
        (RELIEF_RIGHT, BACK_BEND), (RELIEF_LEFT, BACK_BEND), (RELIEF_LEFT, SIDE_BACK), (X_LEFT, SIDE_BACK),
    ]);
    // four holes of 5/8 in, 1.75 in apart; holes of 1 1/2 in and of 2 in; two slots of 3/4 in
    let mut holes: Vec<Loop2> = [96.774, 141.224, 185.674, 230.124].iter().map(|&y| circle((-38.1, y), 7.9375)).collect();
    holes.push(circle((-63.0174, 331.5208), 19.05));
    holes.push(circle((-151.9174, 356.9208), 25.4));
    for x in [-126.5174, -190.0174] {
        holes.push(slot(x, 122.0724, 210.9724, 9.525));
    }
    slab(&xy(), outline, holes, WEB, WEB + T)
}

/// A long wall with its two bends and its flange: the upper bend centred at y = `top`, the wall
/// from y = `wall` through the sheet, the lower bend centred at y = `foot`; the back one where
/// `back`, else the front one.
fn long_side(top: f64, wall: f64, foot: f64, flange: (Loop2, Vec<Loop2>), back: bool) -> R<Body> {
    // the upper bend, from the web down into the wall, short of the corner reliefs
    let (web_end, wall_top) = if back { (0.0, 90.0) } else { (90.0, 180.0) };
    let upper = slab(&yz(), bend((top, LONG_BEND), web_end, wall_top), vec![], RELIEF_LEFT, RELIEF_RIGHT)?;
    // the wall, cut back at its ends
    let stand = closed(&[
        (X_LEFT, RO), (X_RIGHT, RO), (X_RIGHT, RELIEF_FLOOR), (RELIEF_RIGHT, RELIEF_FLOOR), (RELIEF_RIGHT, LONG_BEND),
        (RELIEF_LEFT, LONG_BEND), (RELIEF_LEFT, RELIEF_FLOOR), (X_LEFT, RELIEF_FLOOR),
    ]);
    let standing = slab(&xz(), stand, vec![], wall, wall + T)?;
    // the lower bend, from the wall out into the flange
    let (wall_foot, flange_end) = if back { (180.0, 270.0) } else { (270.0, 360.0) };
    let lower = slab(&yz(), bend((foot, RO), wall_foot, flange_end), vec![], X_LEFT, X_RIGHT)?;
    let flat = slab(&xy(), flange.0, flange.1, 0.0, T)?;
    let side = union(&upper, &standing)?;
    let side = union(&side, &lower)?;
    union(&side, &flat)
}

/// The front flange's outline, its corners chamfered and a notch, and its two holes.
fn front_flange() -> (Loop2, Vec<Loop2>) {
    let (y0, y1) = (FRONT_EDGE, FRONT_FOOT);
    let (notch, deep) = (25.4, 31.75);
    let outer = Loop2 {
        segs: vec![
            line((X_LEFT, y1), (X_LEFT, y0 + 12.7)),
            line((X_LEFT, y0 + 12.7), (-228.6, y0)),
            line((-228.6, y0), (-184.15, y0)),
            line((-184.15, y0), (-184.15, notch)),
            arc((-177.8, notch), 6.35, 180.0, 90.0),
            line((-177.8, deep), (-63.5, deep)),
            arc((-63.5, notch), 6.35, 90.0, 0.0),
            line((-57.15, notch), (-57.15, y0)),
            line((-57.15, y0), (-12.7, y0)),
            line((-12.7, y0), (X_RIGHT, y0 + 12.7)),
            line((X_RIGHT, y0 + 12.7), (X_RIGHT, y1)),
            line((X_RIGHT, y1), (X_LEFT, y1)),
        ],
    };
    (outer, vec![circle((-222.25, 19.05), 5.5626), circle((-19.05, 19.05), 5.5626)])
}

/// The back flange's outline, its corners chamfered and a notch rounded at its mouth, and its two
/// holes.
fn back_flange() -> (Loop2, Vec<Loop2>) {
    let (y0, y1) = (BACK_FOOT, BACK_EDGE);
    let (mouth, deep) = (479.0948, 453.6948);
    let floor = deep + 6.35;
    let outer = Loop2 {
        segs: vec![
            line((X_LEFT, y0), (X_RIGHT, y0)),
            line((X_RIGHT, y0), (X_RIGHT, y1 - 12.7)),
            line((X_RIGHT, y1 - 12.7), (-12.7, y1)),
            line((-12.7, y1), (-50.8, y1)),
            arc((-50.8, mouth), 6.35, 90.0, 180.0),
            line((-57.15, mouth), (-57.15, floor)),
            arc((-63.5, floor), 6.35, 360.0, 270.0),
            line((-63.5, deep), (-177.8, deep)),
            arc((-177.8, floor), 6.35, 270.0, 180.0),
            line((-184.15, floor), (-184.15, mouth)),
            arc((-190.5, mouth), 6.35, 0.0, 90.0),
            line((-190.5, y1), (-228.6, y1)),
            line((-228.6, y1), (X_LEFT, y1 - 12.7)),
            line((X_LEFT, y1 - 12.7), (X_LEFT, y0)),
        ],
    };
    (outer, vec![circle((-222.25, 466.3948), 5.5626), circle((-19.05, 466.3948), 5.5626)])
}

/// The tab's flat: drawn on its inside face from the end of its bend, in (y, distance out), its
/// outer corners rounded and its holes; extruded through the sheet.
fn tab_plate() -> R<Body> {
    let s = FRAC_1_SQRT_2;
    let start = on(TAB_BEND, RI, 135.0);
    let plane = Plane { origin: v3(start.0, 0.0, start.1), x: Vec3::Y, y: v3(s, 0.0, s) };
    let (a, b, l, r) = (TAB_FROM, TAB_TO, TAB_LENGTH, TAB_ROUND);
    let outer = Loop2 {
        segs: vec![
            line((a, 0.0), (b, 0.0)),
            line((b, 0.0), (b, l - r)),
            arc((b - r, l - r), r, 0.0, 90.0),
            line((b - r, l), (a + r, l)),
            arc((a + r, l - r), r, 90.0, 180.0),
            line((a, l - r), (a, 0.0)),
        ],
    };
    let mut holes = vec![circle((244.62486, 1.21 * 25.4), 13.5255)];
    for y in [225.57486, 263.67486] {
        for out in [0.66, 1.91] {
            holes.push(circle((y, out * 25.4), 2.38125));
        }
    }
    // the plane faces away from the sheet, which lies behind it
    extrude(&plane, Region2 { outer, holes }, -T, 0.0)
}

/// The right short wall, its bend from the web, and the tab bent off it.
fn right_side() -> R<Body> {
    let bent = slab(&xz(), bend((X_RIGHT, SIDE_BEND), 270.0, 360.0), vec![], SIDE_FRONT, SIDE_BACK)?;
    // the wall's outline in (y, z): rounded above its ends, chamfered down either side of the tab
    let (top, step, tab) = (116.20754, 100.96754, TAB_BEND.1);
    let (c0, c1) = ((SIDE_FRONT + 12.7, top - 12.7), (SIDE_BACK - 12.7, top - 12.7));
    let outline = Loop2 {
        segs: vec![
            line((SIDE_FRONT, SIDE_BEND), (SIDE_BACK, SIDE_BEND)),
            line((SIDE_BACK, SIDE_BEND), (SIDE_BACK, c1.1)),
            arc(c1, 12.7, 0.0, 90.0),
            line((c1.0, top), (386.86486, top)),
            line((386.86486, top), (371.62486, step)),
            line((371.62486, step), (TAB_TO, step)),
            line((TAB_TO, step), (TAB_TO, tab)),
            line((TAB_TO, tab), (TAB_FROM, tab)),
            line((TAB_FROM, tab), (TAB_FROM, step)),
            line((TAB_FROM, step), (117.62486, step)),
            line((117.62486, step), (102.38486, top)),
            line((102.38486, top), (c0.0, top)),
            arc(c0, 12.7, 90.0, 180.0),
            line((SIDE_FRONT, c0.1), (SIDE_FRONT, SIDE_BEND)),
        ],
    };
    let wall = slab(&yz(), outline, vec![], X_RIGHT + RI, X_RIGHT + RO)?;
    // the tab's bend, 45° on from the wall
    let tab_bend = slab(&xz(), bend(TAB_BEND, 135.0, 180.0), vec![], TAB_FROM, TAB_TO)?;
    let side = union(&bent, &wall)?;
    let side = union(&side, &tab_bend)?;
    union(&side, &tab_plate()?)
}

/// The left short wall and its bend from the web.
fn left_side() -> R<Body> {
    let bent = slab(&xz(), bend((X_LEFT, SIDE_BEND), 180.0, 270.0), vec![], SIDE_FRONT, SIDE_BACK)?;
    let (top, chamfer) = (128.90754, 25.4);
    let outline = closed(&[
        (SIDE_FRONT, SIDE_BEND), (SIDE_BACK, SIDE_BEND), (SIDE_BACK, top - chamfer),
        (SIDE_BACK - chamfer, top), (SIDE_FRONT + chamfer, top), (SIDE_FRONT, top - chamfer),
    ]);
    let wall = slab(&yz(), outline, vec![], X_LEFT - RO, X_LEFT - RI)?;
    union(&bent, &wall)
}

pub fn build() -> R<Body> {
    let part = web()?;
    let part = union(&part, &long_side(FRONT_BEND, FRONT_BEND - RI - T, FRONT_FOOT, front_flange(), false)?)?;
    let part = union(&part, &long_side(BACK_BEND, BACK_BEND + RI, BACK_FOOT, back_flange(), true)?)?;
    let part = union(&part, &right_side()?)?;
    union(&part, &left_side()?)
}
