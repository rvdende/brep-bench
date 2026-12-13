//! NIST's complex test case 5 modelled anew, every dimension read off NIST's model of it in
//! inches (the STEP file beside the case), written here in inches and scaled to millimetres:
//!
//! - the flange, a disk of radius 11 and 1 thick, its sides cut flat at x = ±10.375;
//! - the rib across it, 5.5 wide, its top the cylinder of radius 8 about the line y = 0,
//!   z = −5.75 along x, cut flat at z = 2.15, drawn in the yz plane and extruded across;
//! - the hub, radius 6 up to z = 5, its top edge chamfered 0.25, and its root on the flange and
//!   the rib, and the rib's sides' roots on the flange, all rounded 0.25 (kentron's fillet);
//! - on the hub the block, z = 5 to 11: a slab 7 wide and 2 thick leaning back 12.5°, its front
//!   through y = −3.33 at z = 5, and behind it, 5 wide, a part reaching back to the cylinder of
//!   radius 5 about the upright through (0, −2); its root on the hub rounded 0.25;
//! - on the block the shaft, radius 1.25 up to z = 19, its top edge chamfered 0.25 and its root
//!   rounded 0.25;
//! - from below, the bore of radius 5, 4 deep, its mouth chamfered 0.375;
//! - ten counterbored holes on the circle of radius 8.75, every 30° but on the x axis: radius
//!   0.375 through, counterbored to radius 0.75 0.5 deep;
//! - at each end of the rib a slot 1.5 wide, its floor at z = 1.8, its round end about x = ±8,
//!   with holes of radius 5/32 drilled at x = ±8 and ±9.25 down to z = 0.6, their points 118°;
//! - in each side of the slab three holes of radius 0.21095 drilled 1.2 deep, 1 behind the
//!   front, at z = 6.75, 8.125 and 9.5, their points 118°;
//! - and two figures engraved 0.08 deep in the block's side x = 2.5, behind the slab: their
//!   outlines of lines and arcs as NIST drew them.
//!
//! Short of the reference where the rounds meet at a convex corner. NIST's rounds run on there
//! and meet in a mitre (the block's root round its outside corners; the hub's round on a rib side
//! running into its round on the arch); kentron 0.23's fillet stops each at the corner and closes
//! it with flat faces, so the solid is about 2.7e-4 over in area. Everything else (the holes,
//! slots, bore, chamfers and figures) comes out as NIST's, region by region.
use crate::bench::{edge_through, p};
use crate::shared::parts::xz_plane;
use crate::Refusal;
use kentron::blend;
use kentron::boolean;
use kentron::geometry::curve::{Circle, Curve};
use kentron::make;
use kentron::math::{Axis, Direction, Frame, Point, Transform, Vector};
use kentron::modify::{self, TransformOptions};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::sketch::{self, Outcome, Step};
use kentron::sweep;
use kentron::topology::{Model, Shape};
use std::f64::consts::{FRAC_PI_2, TAU};

/// Millimetres in an inch.
const IN: f64 = 25.4;
/// The rounds' radius.
const ROUND: f64 = 0.25;

/// A point given in inches.
fn pi(x: f64, y: f64, z: f64) -> Point {
    p(x * IN, y * IN, z * IN)
}

/// The solid an outline (r, z) in inches turns about the z axis.
fn turned(m: &mut Model, outline: &[(f64, f64)]) -> kentron::Result<Shape> {
    let mut steps = vec![Step::Start(outline[0].0 * IN, outline[0].1 * IN)];
    steps.extend(outline[1..].iter().map(|&(r, z)| Step::To(r * IN, z * IN)));
    let face = sketch::profile(m, xz_plane(0.0), &steps, Outcome::Face)?;
    Ok(sweep::revolve(m, face, Axis::Z, TAU)?.shape)
}

/// The prism of the polygon (y, z) in inches, in the plane x = `x0`, extruded `length` along x.
fn across(m: &mut Model, x0: f64, outline: &[(f64, f64)], length: f64) -> kentron::Result<Shape> {
    let plane = Frame::new(pi(x0, 0.0, 0.0), Direction::X, Direction::Y);
    let mut steps = vec![Step::Start(outline[0].0 * IN, outline[0].1 * IN)];
    steps.extend(outline[1..].iter().map(|&(y, z)| Step::To(y * IN, z * IN)));
    let face = sketch::profile(m, plane, &steps, Outcome::Face)?;
    Ok(sweep::extrude(m, face, Vector::new(length * IN, 0.0, 0.0))?.shape)
}

/// `tool` (built about the z axis) turned by `turn` about the y axis and moved to `at`.
fn placed(m: &mut Model, tool: Shape, turn: f64, at: Point) -> kentron::Result<Shape> {
    let motion = Transform::translation(at - Point::ORIGIN) * Transform::rotation(Axis::Y, turn);
    modify::transform(m, tool, &motion, TransformOptions::default())
}

/// A drilled hole's solid, its mouth at the origin, going down the z axis: radius `r`, `depth`
/// deep to where its point (118°) starts, and standing `above` over its mouth.
fn drill(m: &mut Model, r: f64, depth: f64, above: f64) -> kentron::Result<Shape> {
    let point = r / 59f64.to_radians().tan();
    turned(m, &[(0.0, -depth - point), (r, -depth), (r, above), (0.0, above)])
}

/// One stretch of an engraved outline in a plane x = const, (y, z) in inches: a line to a
/// point, or an arc about a centre to a point, anticlockwise seen from +x or not.
enum Run {
    Line(f64, f64),
    Arc((f64, f64), (f64, f64), bool),
}

/// The face an engraved outline bounds in the plane x = `x`, starting from its last point.
fn engraving(m: &mut Model, x: f64, runs: &[Run]) -> kentron::Result<Shape> {
    let end = |r: &Run| match *r {
        Run::Line(y, z) | Run::Arc(_, (y, z), _) => pi(x, y, z),
    };
    let mut at = end(&runs[runs.len() - 1]);
    let mut edges = Vec::new();
    for run in runs {
        let to = end(run);
        edges.push(match *run {
            Run::Line(..) => make::edge_between(m, at, to)?,
            Run::Arc((cy, cz), _, anticlockwise) => {
                let centre = pi(x, cy, cz);
                let normal = if anticlockwise { Direction::X } else { Direction::NEG_X };
                let (a, b) = (at - centre, to - centre);
                let start = Direction::try_from_vector(a).expect("an arc of some radius");
                let circle = Circle::new(Frame::new(centre, normal, start), a.length());
                let side = Vector::from(normal).cross(a);
                let mut angle = b.dot(side).atan2(b.dot(a));
                if angle <= 0.0 {
                    angle += TAU;
                }
                make::edge_from_curve_range(m, Curve::Circle(circle), 0.0, angle)?
            }
        });
        at = to;
    }
    let wire = make::wire_within(m, &edges, 1e-5)?;
    make::planar_face(m, wire)
}

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    // The flange.
    let disk = Cylinder::new(11.0 * IN, 1.0 * IN).build(m)?;
    let flats = Cuboid::from_corners(pi(-10.375, -12.0, -1.0), pi(10.375, 12.0, 3.0)).build(m)?;
    let flange = boolean::intersection(m, disk, flats)?;
    // The rib, drawn in the plane x = −10.375 (y across, z up).
    let (r_arch, z_arch, z_flat, half): (f64, f64, f64, f64) = (8.0, -5.75, 2.15, 2.75);
    let y_flat = (r_arch * r_arch - (z_flat - z_arch) * (z_flat - z_arch)).sqrt();
    let z_side = z_arch + (r_arch * r_arch - half * half).sqrt();
    let yz = Frame::new(pi(-10.375, 0.0, 0.0), Direction::X, Direction::Y);
    let arch = ((half / r_arch).asin() - (y_flat / r_arch).asin()).to_degrees();
    let rib_steps = [
        Step::Start(-half * IN, 0.0),
        Step::To(half * IN, 0.0),
        Step::To(half * IN, z_side * IN),
        Step::Direction(-(z_side - z_arch), half),
        Step::Arc { radius: r_arch * IN, angle: arch },
        Step::To(-y_flat * IN, z_flat * IN),
        Step::Direction(-(z_flat - z_arch), -y_flat),
        Step::Arc { radius: r_arch * IN, angle: arch },
    ];
    let rib = sketch::profile(m, yz, &rib_steps, Outcome::Face)?;
    let rib = sweep::extrude(m, rib, Vector::new(2.0 * 10.375 * IN, 0.0, 0.0))?.shape;
    let base = boolean::union(m, flange, rib)?;
    // The hub, and its root rounded.
    let hub = turned(m, &[(0.0, 0.5), (6.0, 0.5), (6.0, 4.75), (5.75, 5.0), (0.0, 5.0)])?;
    let body = boolean::union(m, base, hub)?;
    let (x_side, y_arch) = ((36.0 - half * half).sqrt(), 2.4f64);
    let x_arch = (36.0 - y_arch * y_arch).sqrt();
    let z_on_arch = z_arch + (r_arch * r_arch - y_arch * y_arch).sqrt();
    let x_flat = (36.0f64 - 0.25).sqrt();
    // The root on the rib's top first (on the arch and on the flat), then on the flange and the
    // rib's sides, with the rib's sides' own roots on the flange.
    let mut on_top = vec![pi(x_flat, 0.5, z_flat), pi(-x_flat, 0.5, z_flat)];
    let mut below = vec![pi(0.0, 6.0, 1.0), pi(0.0, -6.0, 1.0)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            on_top.push(pi(sx * x_arch, sy * y_arch, z_on_arch));
            below.push(pi(sx * x_side, sy * half, 1.4));
            below.push(pi(sx * 8.0, sy * half, 1.0));
        }
    }
    let mut body = body;
    for points in [on_top, below] {
        let root = points.iter().map(|&q| edge_through(m, body, q)).collect::<Result<Vec<_>, _>>()?;
        body = blend::fillet(m, body, &root, ROUND * IN)?;
    }

    // The block: the leaning slab, and the part behind it.
    let lean = 12.5f64.to_radians();
    let front = |z: f64| -3.33 + (z - 5.0) * lean.tan();
    let back = |z: f64| front(z) + 2.0 / lean.cos();
    let slab = across(m, -3.5, &[(front(5.0), 5.0), (back(5.0), 5.0), (back(11.0), 11.0), (front(11.0), 11.0)], 7.0)?;
    let middle = across(m, -2.5, &[(front(5.0), 5.0), (4.0, 5.0), (4.0, 11.0), (front(11.0), 11.0)], 5.0)?;
    let drum = Cylinder::new(5.0 * IN, 6.0 * IN).with_frame(Frame::from_z(pi(0.0, -2.0, 5.0), Direction::Z)).build(m)?;
    let middle = boolean::intersection(m, middle, drum)?;
    let block = boolean::union(m, slab, middle)?;
    let shaft = turned(m, &[(0.0, 10.5), (1.25, 10.5), (1.25, 18.75), (1.0, 19.0), (0.0, 19.0)])?;
    let block = boolean::union(m, block, shaft)?;
    let body = boolean::union(m, body, block)?;
    let mut roots = vec![
        edge_through(m, body, pi(0.0, front(5.0), 5.0))?,
        edge_through(m, body, pi(0.0, 3.0, 5.0))?,
        edge_through(m, body, pi(0.0, 1.25, 11.0))?,
    ];
    for sx in [-1.0, 1.0] {
        roots.push(edge_through(m, body, pi(sx * 3.5, front(5.0) + 1.0, 5.0))?);
        roots.push(edge_through(m, body, pi(sx * 3.0, back(5.0), 5.0))?);
        roots.push(edge_through(m, body, pi(sx * 2.5, 0.5, 5.0))?);
    }
    let body = blend::fillet(m, body, &roots, ROUND * IN)?;

    // The holes, cut all at once.
    let mut cuts = vec![turned(m, &[(0.0, -1.0), (6.375, -1.0), (5.0, 0.375), (5.0, 4.0), (0.0, 4.0)])?];
    for k in (1..12).filter(|&k| k != 6) {
        let bolt = turned(m, &[(0.0, -1.0), (0.375, -1.0), (0.375, 0.5), (0.75, 0.5), (0.75, 2.0), (0.0, 2.0)])?;
        let a = (30.0 * k as f64).to_radians();
        cuts.push(placed(m, bolt, 0.0, pi(8.75 * a.cos(), 8.75 * a.sin(), 0.0))?);
    }
    for sx in [-1.0, 1.0] {
        let end = Cylinder::new(0.75 * IN, 2.0 * IN).with_frame(Frame::from_z(pi(sx * 8.0, 0.0, 1.8), Direction::Z)).build(m)?;
        let (x0, x1) = if sx > 0.0 { (8.0, 11.0) } else { (-11.0, -8.0) };
        let run = Cuboid::from_corners(pi(x0, -0.75, 1.8), pi(x1, 0.75, 3.8)).build(m)?;
        cuts.push(boolean::union(m, end, run)?);
        for x in [8.0, 9.25] {
            let hole = drill(m, 0.15625, 1.2, 0.5)?;
            cuts.push(placed(m, hole, 0.0, pi(sx * x, 0.0, 1.8))?);
        }
        for z in [6.75, 8.125, 9.5] {
            let hole = drill(m, 0.21095, 1.2, 0.5)?;
            cuts.push(placed(m, hole, sx * FRAC_PI_2, pi(sx * 3.5, front(z) + 1.0 / lean.cos(), z))?);
        }
    }
    use Run::{Arc, Line};
    let figures = [
        vec![
            Line(1.2500000, 10.3778546),
            Line(1.2500000, 10.5000000),
            Line(1.7288225, 10.5000000),
            Arc((1.7288225, 10.3716151), (1.8159873, 10.2773549), false),
            Line(1.3789627, 9.8732269),
            Arc((1.3900459, 9.8612415), (1.3914116, 9.8449742), true),
            Line(1.8405512, 9.8449742),
            Line(1.8405512, 9.7216567),
            Line(1.3884702, 9.7216567),
            Arc((1.3884702, 9.8601269), (1.3019458, 9.9682357), false),
            Line(1.7070481, 10.3409584),
            Arc((1.6926569, 10.3565999), (1.6926569, 10.3778546), true),
        ],
        vec![
            Line(1.2500000, 8.5134603),
            Line(1.2500000, 8.6356057),
            Line(1.7161019, 8.6356057),
            Line(1.7161019, 9.2533250),
            Arc((1.6607601, 9.2578519), (1.6052334, 9.2578519), true),
            Line(1.6052334, 8.8788456),
            Arc((1.4276167, 8.9071300), (1.2500000, 8.8788456), false),
            Line(1.2500000, 9.4772899),
            Arc((1.4151865, 9.4772899), (1.4151865, 9.6424764), false),
            Line(1.8405512, 9.6424764),
            Line(1.8405512, 9.5191589),
            Line(1.4151865, 9.5191589),
            Arc((1.4151865, 9.4761447), (1.3721723, 9.4761447), true),
            Line(1.3721723, 8.8969531),
            Arc((1.4274916, 8.9040478), (1.4830543, 8.8992166), true),
            Line(1.4830543, 9.2555884),
            Arc((1.6615463, 9.2691287), (1.8405512, 9.2691287), false),
            Line(1.8405512, 8.2611263),
            Line(1.7161019, 8.2611263),
            Line(1.7161019, 8.5134603),
        ],
    ];
    for figure in &figures {
        let face = engraving(m, 2.55, figure)?;
        cuts.push(sweep::extrude(m, face, Vector::new(-0.13 * IN, 0.0, 0.0))?.shape);
    }
    let cuts = boolean::union_all(m, &cuts)?;
    Ok(boolean::difference(m, body, cuts)?)
}
