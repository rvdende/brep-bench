//! NIST's complex test case 2 modelled anew as a CAD user would, every dimension read off NIST's
//! model (the STEP file beside the case), in millimetres:
//!
//! - the housing: the outline (±250, 0) … (±250, 400), (±175, 530) … (±175, 780) on z = 0,
//!   extruded down to z = −330 with its walls drafted 2° in; its upright corners rounded 25
//!   (one with the faces their caps lie in), then its bottom edge 25;
//! - on each end a round boss, radius 100 at its face y = −40 (y = 820) about the line x = 0,
//!   z = −140, drafted 3° wider toward the wall and rounded 10 into it;
//! - on each side an elliptical pad, half-axes 120 by 90 about (±265, 200, −185), its side
//!   drafted 3° (kentron drafts no elliptical face: lofted straight from the ellipse to its
//!   offset 30 in), rounded 10 into the wall, with ten tapped holes (radius 4.19, 25 deep);
//! - on each side two lugs, drawn on their top z = 40 with sides at 10° to the x axis (the long
//!   one notched between its two holes), drafted 3° in going down to an underside falling 5°
//!   from z = −40 at their outer face, stepped down to the rim at x = 270 (195) with a 6 round:
//!   their upright corners, their underside's edge and their root on the wall rounded 10;
//! - the cavity: the outline 40 in (square to the walls) down to z = −290, its corners and
//!   floor rounded 25 (a tool rounded so, cut out);
//! - the foot under it, its face z = −360 drafted 3° wider up to the housing, rounded 10 into
//!   it, with its seal groove, the drafted pocket inside it (rounded 8) and the keyhole through
//!   the floor, and 22 tapped holes;
//! - the end bores (counterbored 60, then 20, 37.5 and 57.5 into the cavity) and side bores
//!   (counterbored 50, then 26 and 57.5), the rim's 30 tapped holes and two dowel holes, and the
//!   lugs' bolt holes (radius 11) spot-faced 30 from below to z = −41.
//!
//! Short of the reference, by 3e-5 in volume and 9e-5 in area, where kentron 0.23's rounds fall
//! short: the foot's root rounds meet at its convex corners capped flat, not mitred; the lugs'
//! side rounds on the wall end flat at the rim and meet the root's round under the lug in a
//! different corner; and the long lugs' notch corners are rounded last of all, down into the
//! underside's rounds already met there, because kentron's booleans misread a lug rounded there
//! first (its bolt holes and spot faces then cut away the wrong material). The pocket's ceiling
//! round passes its corners (cones narrower there than the round) by kentron's own corner, up to
//! 0.1 off NIST's. Everything else (the walls, bosses, pads, cavity, foot, bores and holes) lies
//! on NIST's surfaces within a few thousandths.
use crate::bench::{edge_through, p};
use crate::Refusal;
use kentron::blend;
use kentron::boolean;
use kentron::geometry::curve::{Curve, Ellipse};
use kentron::geometry::ParametricCurve;
use kentron::loft::{self, LoftOptions};
use kentron::make;
use kentron::math::{Axis, Direction, Frame, Point, Vector};
use kentron::offset::{self, Join};
use kentron::primitives::Cone;
use kentron::sketch::{self, Outcome, Step};
use kentron::sweep;
use std::f64::consts::TAU;
use kentron::topology::{Model, NodeKind, Shape};

/// The walls' draft, in degrees.
const WALL_DRAFT: f64 = 2.0;

/// The housing's outline on the plane z = 0, its right half drawn anticlockwise from the front
/// middle: the corners where its walls meet, mirrored across x = 0.
const HOUSING: [(f64, f64); 4] = [(250.0, 0.0), (250.0, 400.0), (175.0, 530.0), (175.0, 780.0)];

/// The closed outline of the corners `half` (x ≥ 0, from the front to the back) and their
/// mirror images, anticlockwise.
fn mirrored(half: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut all: Vec<(f64, f64)> = half.to_vec();
    all.extend(half.iter().rev().map(|&(x, y)| (-x, y)));
    all
}

/// The polygon `corners` (anticlockwise) with every side moved in by `inset`, its corners where
/// the moved sides meet.
fn inset(corners: &[(f64, f64)], inset: f64) -> Vec<(f64, f64)> {
    let n = corners.len();
    // Each side as a point on it and its direction, moved to its left (inward).
    let sides: Vec<((f64, f64), (f64, f64))> = (0..n)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % n]);
            let l = (b.0 - a.0).hypot(b.1 - a.1);
            let t = ((b.0 - a.0) / l, (b.1 - a.1) / l);
            ((a.0 - t.1 * inset, a.1 + t.0 * inset), t)
        })
        .collect();
    (0..n)
        .map(|i| {
            let ((p0, t0), (p1, t1)) = (sides[(i + n - 1) % n], sides[i]);
            // p0 + s t0 = p1 + r t1
            let det = t0.0 * -t1.1 - t0.1 * -t1.0;
            let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
            let s = (dx * -t1.1 - dy * -t1.0) / det;
            (p0.0 + s * t0.0, p0.1 + s * t0.1)
        })
        .collect()
}

/// The planar face of the polygon `corners` on the plane z = `z`.
fn polygon(m: &mut Model, corners: &[(f64, f64)], z: f64) -> kentron::Result<Shape> {
    let mut sides = Vec::new();
    for (i, &(x, y)) in corners.iter().enumerate() {
        let (nx, ny) = corners[(i + 1) % corners.len()];
        sides.push(make::edge_between(m, p(x, y, z), p(nx, ny, z))?);
    }
    let wire = make::wire(m, &sides)?;
    make::planar_face(m, wire)
}

/// The prism of `corners` at z = `top` down to z = `bottom`, its sides drafted `degrees` in as
/// they go down; then its upright edges rounded `corner` and its bottom edges `floor`.
fn drafted_block(m: &mut Model, corners: &[(f64, f64)], top: f64, bottom: f64, degrees: f64, corner: f64, floor: f64) -> Result<Shape, Refusal> {
    let face = polygon(m, corners, top)?;
    let mut block = sweep::extrude_drafted(m, face, Vector::new(0.0, 0.0, bottom - top), degrees.to_radians())?;
    let tan = degrees.to_radians().tan();
    let middle = 0.5 * (top + bottom);
    let at_middle = inset(corners, (top - middle) * tan);
    let upright = at_middle.iter().map(|&(x, y)| edge_through(m, block, p(x, y, middle))).collect::<Result<Vec<_>, _>>()?;
    block = blend::fillet(m, block, &upright, corner)?;
    // The concave rounds' caps made one with the faces they lie in.
    block = kentron::unify::unify_same_domain(m, block)?;
    let at_bottom = inset(corners, (top - bottom) * tan);
    let n = at_bottom.len();
    let (cx, cy) = at_bottom.iter().fold((0.0, 0.0), |s, c| (s.0 + c.0 / n as f64, s.1 + c.1 / n as f64));
    let floor_face = crate::bench::face_through(m, block, p(cx, cy, bottom))?;
    let lower = m.unique_subshapes(floor_face, NodeKind::Edge);
    Ok(blend::fillet(m, block, &lower, floor)?)
}


/// The solid the outline `(along, radius)` turns about the line through `origin` along `axis`,
/// drawn in the plane holding that line and `radial`.
fn turned(m: &mut Model, origin: Point, axis: Direction, radial: Direction, outline: &[(f64, f64)]) -> kentron::Result<Shape> {
    let normal = Direction::from_vector(axis.cross(radial));
    let plane = Frame::new(origin, normal, axis);
    let mut steps = vec![Step::Start(outline[0].0, outline[0].1)];
    steps.extend(outline[1..].iter().map(|&(a, r)| Step::To(a, r)));
    let face = sketch::profile(m, plane, &steps, Outcome::Face)?;
    Ok(sweep::revolve(m, face, Axis::new(origin, axis), TAU)?.shape)
}

/// A drilled hole's tool: radius `r` from its mouth at `mouth` along `axis`, `depth` deep to where
/// its 118° point starts, and reaching `above` back out of its mouth.
fn drill(m: &mut Model, mouth: Point, axis: Direction, r: f64, depth: f64, above: f64) -> kentron::Result<Shape> {
    let tip = depth + r / 59f64.to_radians().tan();
    let radial = if axis.z().abs() > 0.9 { Direction::Y } else { Direction::Z };
    turned(m, mouth, axis, radial, &[(-above, 0.0), (-above, r), (depth, r), (tip, 0.0)])
}

/// The point where the wall leaning `WALL_DRAFT` from the plane y = 0 at z = 0 (inward, toward
/// +y, going down) meets a boss's top line z = z0 + r0 + (y − y0)·tan(`draft`).
fn on_front_wall(y0: f64, z0: f64, r0: f64, draft: f64) -> Point {
    let (tw, tb) = (WALL_DRAFT.to_radians().tan(), draft.to_radians().tan());
    // y = −z·tw and z = z0 + r0 + (y − y0)·tb
    let y = -(z0 + r0 - y0 * tb) * tw / (1.0 + tb * tw);
    p(0.0, y, -y / tw)
}

/// The edges of the face of `shape` through `on` whose middles lie in the box `lo`–`hi`.
fn face_edges_within(m: &mut Model, shape: Shape, on: Point, lo: Point, hi: Point) -> Result<Vec<Shape>, Refusal> {
    use kentron::geometry::ParametricCurve;
    use kentron::math::Transformable;
    let face = crate::bench::face_through(m, shape, on)?;
    let mut found = Vec::new();
    for e in m.unique_subshapes(face, NodeKind::Edge) {
        let (curve, a, b) = m.edge_curve(e).ok_or("an edge without a curve")?;
        let q = curve.point(0.5 * (a + b)).transformed(&e.placement);
        if (lo.x..=hi.x).contains(&q.x) && (lo.y..=hi.y).contains(&q.y) && (lo.z..=hi.z).contains(&q.z) {
            found.push(e);
        }
    }
    Ok(found)
}

/// The bosses' and pads' draft, in degrees.
const BOSS_DRAFT: f64 = 3.0;

/// The round boss on the front (`sign` 1, its face at y = −40) or the back (−1, at y = 820): a
/// cone of radius 100 at its face about the line x = 0, z = −140, widening 3° toward the wall.
fn end_boss(m: &mut Model, sign: f64) -> kentron::Result<Shape> {
    let face_y = if sign > 0.0 { -40.0 } else { 820.0 };
    let length = 60.0;
    let frame = Frame::new(p(0.0, face_y, -140.0), Direction::new(0.0, sign, 0.0), Direction::NEG_Z);
    Cone::new(100.0, 100.0 + length * BOSS_DRAFT.to_radians().tan(), length).with_frame(frame).build(m)
}

/// The end bore's tool, its mouth at the boss's face: counterbored 60 to 8 deep, then 20 to
/// 57 deep, 37.5 to 65 and 57.5 on into the housing.
fn end_bore(m: &mut Model, sign: f64) -> kentron::Result<Shape> {
    let face_y = if sign > 0.0 { -40.0 } else { 820.0 };
    let outline = [(-10.0, 0.0), (-10.0, 60.0), (8.0, 60.0), (8.0, 20.0), (57.0, 20.0), (57.0, 37.5), (65.0, 37.5), (65.0, 57.5), (110.0, 57.5), (110.0, 0.0)];
    turned(m, p(0.0, face_y, -140.0), Direction::new(0.0, sign, 0.0), Direction::Z, &outline)
}

/// The elliptical pad on the right side (`sign` 1) or the left (−1): its face on the plane
/// x = ±265, the ellipse of half-axes 120 along y and 90 along z about (±265, 200, −185), its
/// side drafted 3°, widening toward the wall: lofted straight from that ellipse to its offset
/// 30 in.
fn side_pad(m: &mut Model, sign: f64) -> kentron::Result<Shape> {
    let depth = 30.0;
    let ellipse = |m: &mut Model, x: f64| -> kentron::Result<Shape> {
        let frame = Frame::new(p(sign * x, 200.0, -185.0), Direction::X, Direction::Y);
        let edge = make::edge_from_curve(m, Curve::Ellipse(Ellipse::new(frame, 120.0, 90.0)))?;
        make::wire(m, &[edge])
    };
    let face = ellipse(m, 265.0)?;
    let inner = ellipse(m, 265.0 - depth)?;
    let inner = offset::planar_wire(m, inner, depth * BOSS_DRAFT.to_radians().tan(), Join::Arc)?;
    let options = LoftOptions { solid: true, ruled: true, ..LoftOptions::default() };
    Ok(loft::loft(m, &[face, inner], &options)?.shape)
}

/// The side bore's tool, its mouth on the pad: counterbored 50 to 8 deep, then 26 to 40 deep
/// and 57.5 on into the housing.
fn side_bore(m: &mut Model, sign: f64) -> kentron::Result<Shape> {
    let outline = [(-10.0, 0.0), (-10.0, 50.0), (8.0, 50.0), (8.0, 26.0), (40.0, 26.0), (40.0, 57.5), (80.0, 57.5), (80.0, 0.0)];
    turned(m, p(sign * 265.0, 200.0, -185.0), Direction::new(-sign, 0.0, 0.0), Direction::Z, &outline)
}

/// Where the right side pad's top meets the wall, on its middle line y = 200.
fn side_pad_top(sign: f64) -> Point {
    let (tw, tb) = (WALL_DRAFT.to_radians().tan(), BOSS_DRAFT.to_radians().tan());
    // x = 250 + z·tw and z = −95 + (265 − x)·tb
    let x = (250.0 + tw * (-95.0 + 265.0 * tb)) / (1.0 + tw * tb);
    p(sign * x, 200.0, -95.0 + (265.0 - x) * tb)
}

/// The tapped holes in the rim, radius 5.05 and 30 deep, on the right half (mirrored).
const RIM_HOLES: [(f64, f64); 15] = [
    (35.0, 20.0), (110.0, 20.0), (185.0, 20.0), (35.0, 760.0), (110.0, 760.0), (155.0, 560.0), (155.0, 635.0),
    (155.0, 710.0), (169.0, 500.0), (207.0, 435.0), (230.0, 60.0), (230.0, 135.0), (230.0, 210.0), (230.0, 285.0),
    (230.0, 360.0),
];

/// The tapped holes in the foot, radius 4.19 and 25 deep, on its right half (mirrored).
const FOOT_HOLES: [(f64, f64); 11] = [
    (122.0, 128.0), (122.0, 176.0), (122.0, 224.0), (122.0, 272.0), (122.0, 320.0), (122.0, 361.795),
    (25.0, 128.0), (25.0, 452.0), (74.0, 128.0), (74.642, 452.0), (97.952, 407.6),
];

/// The tapped holes in each side pad, radius 4.19 and 25 deep, at (y, z).
const PAD_HOLES: [(f64, f64); 10] = [
    (112.0, -185.0), (288.0, -185.0), (126.83, -145.0), (126.83, -225.0), (171.1, -117.0), (171.1, -253.0),
    (228.9, -117.0), (228.9, -253.0), (273.17, -145.0), (273.17, -225.0),
];

/// The planar face on the plane z = `z` of the polygon `corners` (anticlockwise) with each corner
/// rounded to `radius` (turning right at a concave one).
fn rounded(m: &mut Model, corners: &[(f64, f64)], radius: f64, z: f64) -> kentron::Result<Shape> {
    let n = corners.len();
    let unit = |a: (f64, f64), b: (f64, f64)| {
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        ((b.0 - a.0) / l, (b.1 - a.1) / l)
    };
    // At each corner: the turn (radians, left positive) and the tangent points either side.
    let turns: Vec<(f64, (f64, f64), (f64, f64))> = (0..n)
        .map(|i| {
            let c = corners[i];
            let (din, dout) = (unit(corners[(i + n - 1) % n], c), unit(c, corners[(i + 1) % n]));
            let turn = (din.0 * dout.1 - din.1 * dout.0).atan2(din.0 * dout.0 + din.1 * dout.1);
            let t = radius * (turn.abs() / 2.0).tan();
            (turn, (c.0 - t * din.0, c.1 - t * din.1), (c.0 + t * dout.0, c.1 + t * dout.1))
        })
        .collect();
    let mut steps = vec![Step::Start(turns[0].2 .0, turns[0].2 .1)];
    for i in (1..n).chain([0]) {
        let (turn, before, _) = turns[i];
        steps.push(Step::To(before.0, before.1));
        steps.push(Step::Arc { radius: radius * turn.signum(), angle: turn.abs().to_degrees() });
    }
    let plane = Frame::new(p(0.0, 0.0, z), Direction::Z, Direction::X);
    sketch::profile(m, plane, &steps, Outcome::Face)
}

/// The foot's outline on its face z = −360, its right half from the front: drafted 3° wider up
/// to the housing's bottom at z = −330 and rounded 10 into it.
const FOOT: [(f64, f64); 3] = [(135.0, 115.0), (135.0, 365.0), (82.5, 465.0)];

/// The foot under the housing, its root rounded, with the seal groove in its face (8 wide and
/// 8 deep, 26 to 34 in from its edge, its corners rounded 18 outside and 10 inside), the pocket
/// inside the groove (45 in from the edge, its corners rounded 8, 30 deep up to z = −330, its
/// sides drafted 3° and its ceiling rounded 8) and the keyhole through the floor above it (the
/// slot ±35 by 196 to 376 with its corners rounded 15 and the round of radius 60 about
/// (0, 286)).
fn add_foot(m: &mut Model, body: Shape) -> Result<Shape, Refusal> {
    let foot = mirrored(&FOOT);
    let tan = BOSS_DRAFT.to_radians().tan();
    let face = polygon(m, &foot, -360.0)?;
    let pad = sweep::extrude_drafted(m, face, Vector::new(0.0, 0.0, 40.0), -BOSS_DRAFT.to_radians())?;
    let mut body = boolean::union(m, body, pad)?;
    let at_root = inset(&foot, -30.0 * tan);
    let n = at_root.len();
    let mut root = Vec::new();
    for i in 0..n {
        let (a, b) = (at_root[i], at_root[(i + 1) % n]);
        root.push(edge_through(m, body, p(0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1), -330.0))?);
    }
    body = blend::fillet(m, body, &root, 10.0)?;

    let mut cuts = Vec::new();
    let outside = rounded(m, &inset(&foot, 26.0), 18.0, -365.0)?;
    let outside = sweep::extrude(m, outside, Vector::new(0.0, 0.0, 13.0))?.shape;
    let inside = rounded(m, &inset(&foot, 34.0), 10.0, -366.0)?;
    let inside = sweep::extrude(m, inside, Vector::new(0.0, 0.0, 15.0))?.shape;
    cuts.push(boolean::difference(m, outside, inside)?);

    // The pocket's tool from 5 below the foot (its draft carried on there) up to its ceiling.
    let below = 5.0;
    let face = rounded(m, &inset(&foot, 45.0 - below * tan), 8.0 + below * tan, -360.0 - below)?;
    let mut pocket = sweep::extrude_drafted(m, face, Vector::new(0.0, 0.0, 30.0 + below), BOSS_DRAFT.to_radians())?;
    let ceiling = crate::bench::face_through(m, pocket, p(0.0, 290.0, -330.0))?;
    let edges = m.unique_subshapes(ceiling, NodeKind::Edge);
    pocket = blend::fillet(m, pocket, &edges, 8.0)?;
    cuts.push(pocket);

    let slot = rounded(m, &[(-35.0, 196.0), (35.0, 196.0), (35.0, 376.0), (-35.0, 376.0)], 15.0, -340.0)?;
    let slot = sweep::extrude(m, slot, Vector::new(0.0, 0.0, 60.0))?.shape;
    let round = kentron::primitives::Cylinder::new(60.0, 60.0).with_frame(Frame::from_z(p(0.0, 286.0, -340.0), Direction::Z)).build(m)?;
    cuts.push(boolean::union(m, slot, round)?);
    for sign in [1.0, -1.0] {
        for &(x, y) in &FOOT_HOLES {
            cuts.push(drill(m, p(sign * x, y, -360.0), Direction::Z, 4.19, 25.0, 5.0)?);
        }
    }
    for cut in cuts {
        body = boolean::difference(m, body, cut)?;
    }
    Ok(body)
}

/// A lug on the right side, as drawn on its top z = 40.
struct Lug {
    /// Its outline there, anticlockwise, its ends carried on into the wall (to x = `inner`).
    outline: Vec<(f64, f64)>,
    /// The outline's corners rounded 10 (by index), upright through the lug.
    corners: Vec<usize>,
    /// Its outer face's x at the top; its underside, falling 5° toward the wall, is at z = −40
    /// there.
    outer: f64,
    /// Where it steps down to the rim's top, z = 0, toward the wall (rounded 6 there).
    step: f64,
    /// The wall's x at z = 0 behind it (drafted 2°, leaning in going down).
    wall: f64,
    /// Its bolt holes' centres: radius 11 through, spot-faced 30 below to z = −41.
    holes: Vec<(f64, f64)>,
}

/// The lugs on the right side: the long one by the front half, with its two holes and a notch
/// between them, and the short one by the back, with one hole. Their sides run at 10° to the x
/// axis.
fn lugs() -> [Lug; 2] {
    let t = 10f64.to_radians().tan();
    let long = Lug {
        outline: vec![
            (230.0, 50.0 - 110.0 * t),
            (340.0, 50.0),
            (340.0, 140.0),
            (305.0, 140.0 + 35.0 * t),
            (305.0, 260.0 - 35.0 * t),
            (340.0, 260.0),
            (340.0, 350.0),
            (230.0, 350.0 + 110.0 * t),
        ],
        corners: vec![1, 2, 3, 4, 5, 6],
        outer: 340.0,
        step: 270.0,
        wall: 250.0,
        holes: vec![(302.0, 97.0), (302.0, 302.0)],
    };
    let short = Lug {
        outline: vec![(160.0, 574.0 - 105.0 * t), (265.0, 574.0), (265.0, 690.0), (160.0, 690.0 + 105.0 * t)],
        corners: vec![1, 2],
        outer: 265.0,
        step: 195.0,
        wall: 175.0,
        holes: vec![(227.0, 635.0)],
    };
    [long, short]
}

impl Lug {
    /// The underside's height at `x`.
    fn under(&self, x: f64) -> f64 {
        -40.0 - (self.outer - x) * 5f64.to_radians().tan()
    }

    /// The outline at height `z`: its sides drafted 3°, leaning in going down from the top.
    fn at(&self, z: f64) -> Vec<(f64, f64)> {
        inset(&self.outline, (40.0 - z) * BOSS_DRAFT.to_radians().tan())
    }

    /// The lug alone: its outline drafted down from its top, cut by its underside, stepped down
    /// to z = 0 inside x = `step`; the step's foot rounded 6 and its convex upright corners 10.
    fn solid(&self, m: &mut Model) -> Result<Shape, Refusal> {
        let face = polygon(m, &self.outline, 40.0)?;
        let mut lug = sweep::extrude_drafted(m, face, Vector::new(0.0, 0.0, -120.0), BOSS_DRAFT.to_radians())?;
        let (x0, x1) = (self.outline[0].0 - 20.0, self.outer + 20.0);
        let (y0, y1) = (self.outline[0].1 - 30.0, self.outline[self.outline.len() - 1].1 + 30.0);
        let side = Frame::new(p(0.0, y0, 0.0), Direction::NEG_Y, Direction::X);
        let steps = [Step::Start(x0, 50.0), Step::To(x1, 50.0), Step::To(x1, self.under(x1)), Step::To(x0, self.under(x0))];
        let below = sketch::profile(m, side, &steps, Outcome::Face)?;
        let below = sweep::extrude(m, below, Vector::new(0.0, y1 - y0, 0.0))?.shape;
        lug = boolean::intersection(m, lug, below)?;
        let above = kentron::primitives::Cuboid::from_corners(p(x0, y0, 0.0), p(self.step, y1, 50.0)).build(m)?;
        lug = boolean::difference(m, lug, above)?;
        let middle = 0.5 * (self.outline[0].1 + self.outline[self.outline.len() - 1].1);
        let foot = edge_through(m, lug, p(self.step, middle, 0.0))?;
        lug = blend::fillet(m, lug, &[foot], 6.0)?;
        // The convex upright corners, where the outline turns left.
        let z = -20.0;
        let at = self.at(z);
        let convex = self.corners_turning(true);
        let upright = convex.iter().map(|&i| edge_through(m, lug, p(at[i].0, at[i].1, z))).collect::<Result<Vec<_>, _>>()?;
        Ok(blend::fillet(m, lug, &upright, 10.0)?)
    }

    /// The indices of the rounded corners where the outline turns left (`left`) or right.
    fn corners_turning(&self, left: bool) -> Vec<usize> {
        let n = self.outline.len();
        let turns_left = |i: usize| {
            let (a, b, c) = (self.outline[(i + n - 1) % n], self.outline[i], self.outline[(i + 1) % n]);
            (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0) > 0.0
        };
        self.corners.iter().copied().filter(|&i| turns_left(i) == left).collect()
    }

}

/// The lugs added to the housing on both sides, each then rounded 10 under its edge all round
/// (but where it runs into the wall), and 10 into the wall all round where it meets it: up its
/// sides and along under it.
fn add_lugs(m: &mut Model, mut body: Shape) -> Result<Shape, Refusal> {
    let mirror = kentron::math::Transform::mirror_plane(Point::ORIGIN, Direction::X);
    for lug in lugs() {
        let right = lug.solid(m)?;
        let left = kentron::modify::transform(m, right, &mirror, kentron::modify::TransformOptions::default())?;
        body = boolean::union(m, body, right)?;
        body = boolean::union(m, body, left)?;
        for sign in [1.0, -1.0] {
            let x = lug.holes[0].0 - 12.0;
            let under = crate::bench::face_through(m, body, p(sign * x, lug.holes[0].1, lug.under(x)))?;
            let mut edges = Vec::new();
            for e in m.unique_subshapes(under, NodeKind::Edge) {
                let (c, a, b) = m.edge_curve(e).ok_or("an edge without a curve")?;
                if c.point(0.5 * (a + b)).x.abs() > lug.wall + 2.0 {
                    edges.push(e);
                }
            }
            body = blend::fillet(m, body, &edges, 10.0)?;
            let (ya, yb) = (lug.outline[0].1, lug.outline[lug.outline.len() - 1].1);
            let z = -70.0;
            let on_wall = p(sign * (lug.wall + z * WALL_DRAFT.to_radians().tan()), 0.5 * (ya + yb), z);
            let root = face_edges_within(m, body, on_wall, p(-400.0, ya - 15.0, -75.0), p(400.0, yb + 15.0, -0.5))?;
            body = blend::fillet(m, body, &root, 10.0)?;
        }
    }
    Ok(body)
}

/// The long lugs' notches' inner corners rounded 10, upright down into their undersides'
/// rounds: last of all, as kentron's booleans misread the lug once they are rounded.
fn notch_corners(m: &mut Model, mut body: Shape) -> Result<Shape, Refusal> {
    let [long, _] = lugs();
    let z = 20.0;
    let at = long.at(z);
    let mut edges = Vec::new();
    for sign in [1.0, -1.0] {
        for i in long.corners_turning(false) {
            edges.push(edge_through(m, body, p(sign * at[i].0, at[i].1, z))?);
        }
    }
    body = blend::fillet(m, body, &edges, 10.0)?;
    Ok(kentron::unify::unify_same_domain(m, body)?)
}

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let outline = mirrored(&HOUSING);
    let mut body = drafted_block(m, &outline, 0.0, -330.0, WALL_DRAFT, 25.0, 25.0)?;

    // The round bosses on the ends, rounded 10 into the walls.
    for sign in [1.0, -1.0] {
        let boss = end_boss(m, sign)?;
        body = boolean::union(m, body, boss)?;
        let top = on_front_wall(-40.0, -140.0, 100.0, BOSS_DRAFT);
        let top = if sign > 0.0 { top } else { p(top.x, 780.0 - top.y, top.z) };
        let root = edge_through(m, body, top)?;
        body = blend::fillet(m, body, &[root], 10.0)?;
    }
    // The elliptical pads on the sides, rounded 10 into the walls, and their tapped holes.
    for sign in [1.0, -1.0] {
        let pad = side_pad(m, sign)?;
        body = boolean::union(m, body, pad)?;
        let on_wall = side_pad_top(sign);
        let on_wall = p(on_wall.x + sign * 2.0 * WALL_DRAFT.to_radians().tan(), 200.0, on_wall.z + 2.0);
        let root = face_edges_within(m, body, on_wall, p(-300.0, 60.0, -290.0), p(300.0, 340.0, -80.0))?;
        body = blend::fillet(m, body, &root, 10.0)?;
        for &(y, z) in &PAD_HOLES {
            let hole = drill(m, p(sign * 265.0, y, z), Direction::new(-sign, 0.0, 0.0), 4.19, 25.0, 5.0)?;
            body = boolean::difference(m, body, hole)?;
        }
    }
    body = add_lugs(m, body)?;

    // The cavity: the outline 40 in (square to the walls), down to z = −290, its upright
    // corners and its floor rounded 25.
    let wall = 40.0 / WALL_DRAFT.to_radians().cos();
    let rise = 10.0;
    let cavity_top = inset(&outline, wall - rise * WALL_DRAFT.to_radians().tan());
    let cavity = drafted_block(m, &cavity_top, rise, -290.0, WALL_DRAFT, 25.0, 25.0)?;
    body = boolean::difference(m, body, cavity)?;
    body = add_foot(m, body)?;

    let mut cuts = Vec::new();
    for sign in [1.0, -1.0] {
        cuts.push(end_bore(m, sign)?);
        cuts.push(side_bore(m, sign)?);
        for &(x, y) in &RIM_HOLES {
            cuts.push(drill(m, p(sign * x, y, 0.0), Direction::NEG_Z, 5.05, 30.0, 5.0)?);
        }
    }
    for lug in lugs() {
        for &(x, y) in &lug.holes {
            for sign in [1.0, -1.0] {
                // The bolt hole, radius 11, and its spot face, radius 30 up to z = −41.
                let outline = [(-71.0, 0.0), (-71.0, 30.0), (-41.0, 30.0), (-41.0, 11.0), (50.0, 11.0), (50.0, 0.0)];
                cuts.push(turned(m, p(sign * x, y, 0.0), Direction::Z, Direction::Y, &outline)?);
            }
        }
    }
    // The two dowel holes, radius 6 and 25 deep.
    for (x, y) in [(-150.0, 755.0), (216.0, 25.0)] {
        cuts.push(drill(m, p(x, y, 0.0), Direction::NEG_Z, 6.0, 25.0, 5.0)?);
    }
    let cuts = boolean::union_all(m, &cuts)?;
    body = boolean::difference(m, body, cuts)?;
    notch_corners(m, body)
}

