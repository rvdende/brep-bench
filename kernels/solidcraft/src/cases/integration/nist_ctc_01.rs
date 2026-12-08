//! NIST CTC-01, the MBE PMI project's Complex Test Case 1: a machined plate, built as a user of
//! SolidCraft's kernel models it, from the numbers read off NIST's STEP file (none read at run
//! time).
//!
//! - The plate, 50 thick (z = −50 to 0), its outline on the plane z = 0 extruded: a dog-bone of
//!   two ends 150 × 450 (corners rounded 50, the right end's back corner cut at 45° from
//!   (400, 175) to (350, 225)) joined by a bridge 500 × 250 whose waists are rounded 25; in the
//!   bridge's front edge two V-notches (flanks at 60°, tips rounded 10 about (±110, −95)), in its
//!   back edge two notches 85 wide and 25 deep about x = ±150, their floor's corners rounded 10.
//!   Through it, as holes of the same region: four Ø25 at (±160, ±45), the obround slot (radius 20
//!   about (−325, 0) and (−245, 0)) and the window 100 × 50 about (285, 0), its corners rounded 10.
//! - Under each end, where it overhangs the bridge, a lug 50 deep: the end's outline beyond
//!   y = ±125, extruded from z = −100 to −50 and joined. The lugs' roots (their walls at y = ±125
//!   and x = ±250 against the underside) are rounded 10 by the kernel's fillet.
//! - On top, the hexagonal boss 100 across its flats and 50 high (its corner on +y at
//!   y = 57.735, as NIST's model has it), joined; its top's six edges chamfered 5 and its foot's
//!   six edges rounded 5.
//! - The Ø35 lug holes at (±325, ±175) through lug and plate, and two side drills Ø20 into the
//!   front face at x = ±30, z = −25, their full diameter 45 deep, ending in a 118° point.
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// A corner of an outline, and the centre of the arc on to the next corner where there is one.
type Corner = ((f64, f64), Option<(f64, f64)>);

/// The closed loop through `corners`: lines, or the shorter arc about the centre given.
fn walk(corners: &[Corner]) -> Loop2 {
    let n = corners.len();
    let segs = (0..n)
        .map(|k| {
            let ((px, py), c) = corners[k];
            let (qx, qy) = corners[(k + 1) % n].0;
            match c {
                None => Seg2::Line { a: v2(px, py), b: v2(qx, qy) },
                Some((cx, cy)) => {
                    let a = (py - cy).atan2(px - cx);
                    let b = (qy - cy).atan2(qx - cx);
                    let mut d = (b - a).rem_euclid(TAU);
                    if d > PI {
                        d -= TAU;
                    }
                    Seg2::Arc { center: v2(cx, cy), radius: (px - cx).hypot(py - cy), start: a, sweep: d }
                }
            }
        })
        .collect();
    Loop2 { segs }
}

/// The V-notch about x = `x` in the front edge (y = −125), walked from left to right.
fn v_notch(x: f64) -> [Corner; 4] {
    let (edge, tip, r, flank) = (-125.0, -95.0, 10.0, PI / 3.0);
    let (s, c) = (flank - FRAC_PI_2).sin_cos();
    let touch = (r * c, tip - r * s);
    let out = touch.0 + (touch.1 - edge) / flank.tan();
    [((x - out, edge), None), ((x - touch.0, touch.1), Some((x, tip))), ((x + touch.0, touch.1), None), ((x + out, edge), None)]
}

/// The notch about x = `x` in the back edge (y = 125), walked from right to left.
fn slot_notch(x: f64) -> [Corner; 6] {
    let (edge, floor, r, h) = (125.0, 100.0, 10.0, 42.5);
    [
        ((x + h, edge), None),
        ((x + h, floor + r), Some((x + h - r, floor + r))),
        ((x + h - r, floor), None),
        ((x - h + r, floor), Some((x - h + r, floor + r))),
        ((x - h, floor + r), None),
        ((x - h, edge), None),
    ]
}

/// The plate's outline, anticlockwise from its left end's left side.
fn outline() -> Vec<Corner> {
    let mut o: Vec<Corner> = vec![
        ((-400.0, 175.0), None),
        ((-400.0, -175.0), Some((-350.0, -175.0))),
        ((-350.0, -225.0), None),
        ((-300.0, -225.0), Some((-300.0, -175.0))),
        ((-250.0, -175.0), None),
        ((-250.0, -150.0), Some((-225.0, -150.0))),
        ((-225.0, -125.0), None),
    ];
    o.extend(v_notch(-110.0));
    o.extend(v_notch(110.0));
    o.extend([
        ((225.0, -125.0), Some((225.0, -150.0))),
        ((250.0, -150.0), None),
        ((250.0, -175.0), Some((300.0, -175.0))),
        ((300.0, -225.0), None),
        ((350.0, -225.0), Some((350.0, -175.0))),
        ((400.0, -175.0), None),
        ((400.0, 175.0), None),
        ((350.0, 225.0), None),
        ((300.0, 225.0), Some((300.0, 175.0))),
        ((250.0, 175.0), None),
        ((250.0, 150.0), Some((225.0, 150.0))),
        ((225.0, 125.0), None),
    ]);
    o.extend(slot_notch(150.0));
    o.extend(slot_notch(-150.0));
    o.extend([
        ((-225.0, 125.0), Some((-225.0, 150.0))),
        ((-250.0, 150.0), None),
        ((-250.0, 175.0), Some((-300.0, 175.0))),
        ((-300.0, 225.0), None),
        ((-350.0, 225.0), Some((-350.0, 175.0))),
    ]);
    o
}

/// The obround slot and the window, through the plate.
fn obround() -> Loop2 {
    walk(&[((-325.0, -20.0), None), ((-245.0, -20.0), Some((-245.0, 0.0))), ((-245.0, 20.0), None), ((-325.0, 20.0), Some((-325.0, 0.0)))])
}

fn window() -> Loop2 {
    let (x0, y0, x1, y1, r) = (235.0, -25.0, 335.0, 25.0, 10.0);
    walk(&[
        ((x0 + r, y0), None),
        ((x1 - r, y0), Some((x1 - r, y0 + r))),
        ((x1, y0 + r), None),
        ((x1, y1 - r), Some((x1 - r, y1 - r))),
        ((x1 - r, y1), None),
        ((x0 + r, y1), Some((x0 + r, y1 - r))),
        ((x0, y1 - r), None),
        ((x0, y0 + r), Some((x0 + r, y0 + r))),
    ])
}

/// Each of the four places (±x, ±y).
fn four((x, y): (f64, f64)) -> [(f64, f64); 4] {
    [(x, y), (-x, y), (-x, -y), (x, -y)]
}

/// A lug's outline, anticlockwise: the back right one's with its corner cut, each other's with
/// its corner rounded, mirrored by `sx` and `sy`.
fn lug_outline(sx: f64, sy: f64) -> Vec<Corner> {
    if sx > 0.0 && sy > 0.0 {
        return vec![((250.0, 125.0), None), ((400.0, 125.0), None), ((400.0, 175.0), None), ((350.0, 225.0), None), ((300.0, 225.0), Some((300.0, 175.0))), ((250.0, 175.0), None)];
    }
    let m = |(x, y): (f64, f64)| (sx * x, sy * y);
    let mut o = vec![(m((250.0, 125.0)), None), (m((250.0, 175.0)), Some(m((300.0, 175.0)))), (m((300.0, 225.0)), None), (m((350.0, 225.0)), Some(m((350.0, 175.0)))), (m((400.0, 175.0)), None), (m((400.0, 125.0)), None)];
    // as written the walk runs clockwise, and mirrored once anticlockwise: else walk it back
    if sx * sy > 0.0 {
        let n = o.len();
        o = (0..n).map(|k| (o[(n - k) % n].0, o[(2 * n - k - 1) % n].1)).collect();
    }
    o
}

/// A side drill about x = `x`: its section in (y, distance from the axis), turned about the axis.
fn drill(x: f64) -> R<Body> {
    let (start, full, r) = (-130.0, -125.0 + 45.0, 10.0);
    let apex = full + r / 59f64.to_radians().tan();
    let section = Plane { origin: v3(x, 0.0, -25.0), x: Vec3::Y, y: Vec3::X };
    let region = polygon(&[(start, 0.0), (start, r), (full, r), (apex, 0.0)]);
    one(solidcraft_kernel::revolve(&section, &[region], Vec2::ZERO, Vec2::X, TAU)?)
}

pub fn build() -> R<Body> {
    let mut holes: Vec<Loop2> = four((160.0, 45.0)).iter().map(|&(x, y)| Loop2::circle(v2(x, y), 12.5)).collect();
    holes.extend([obround(), window()]);
    let mut part = extrude(&Plane::XY, Region2 { outer: walk(&outline()), holes }, -50.0, 0.0)?;
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let lug = extrude(&Plane::XY, Region2 { outer: walk(&lug_outline(sx, sy)), holes: vec![] }, -100.0, -50.0)?;
        part = union(&part, &lug)?;
    }
    // the lugs' roots: along each lug's wall at y = ±125 and up its wall at x = ±250
    let mut roots = Vec::new();
    for (x, y) in four((1.0, 1.0)) {
        roots.push(v3(x * 325.0, y * 125.0, -50.0));
        roots.push(v3(x * 250.0, y * 137.5, -50.0));
    }
    let part = solidcraft_kernel::fillet(&part, &roots, 10.0)?;
    // the hexagonal boss, its corner on +y at y = 57.735
    let r = 100.0 / 3f64.sqrt();
    let shift = 57.735 - r;
    let corners: Vec<(f64, f64)> = (0..6)
        .map(|k| {
            let a = FRAC_PI_2 + k as f64 * PI / 3.0;
            (r * a.cos(), shift + r * a.sin())
        })
        .collect();
    let boss = extrude(&Plane::XY, polygon(&corners), 0.0, 50.0)?;
    let part = union(&part, &boss)?;
    let mid = |k: usize, z: f64| {
        let (a, b) = (corners[k], corners[(k + 1) % 6]);
        v3((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, z)
    };
    let top: Vec<Vec3> = (0..6).map(|k| mid(k, 50.0)).collect();
    let part = solidcraft_kernel::chamfer(&part, &top, 5.0)?;
    let foot: Vec<Vec3> = (0..6).map(|k| mid(k, 0.0)).collect();
    let mut part = solidcraft_kernel::fillet(&part, &foot, 5.0)?;
    for (x, y) in four((325.0, 175.0)) {
        part = cut(&part, &zcyl(x, y, 17.5, -101.0, 1.0)?)?;
    }
    for x in [-30.0, 30.0] {
        part = cut(&part, &drill(x)?)?;
    }
    Ok(part)
}
