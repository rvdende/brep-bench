//! NIST CTC-05, re-modelled from the numbers its STEP file states (in inches, as written here, and
//! built in millimetres, each times 25.4; as cad-kernel's likeness reads them, `kernels/cad-kernel`).
//!
//! A turned body, its meridian turned once about z: the flange of radius 11 from z = 0 to 1 and
//! the hub of radius 6 on it up to z = 5, its top edge chamfered 0.25; the bore of radius 5 from
//! below up to z = 4, its mouth chamfered 0.375. Across it along x the bar 5.5 wide, its crown the
//! cylinder of radius 8 about y = 0, z = −5.75, milled flat at z = 2.15; the flange's rim and the
//! bar's ends cut flat together at x = ±10.375. Every edge where the hub, the bar and the flange
//! meet is filleted 0.25 in one go: the hub's foot, the feet of the bar's walls, and the hub where
//! it rises through the bar's walls, crown and flat.
//!
//! On the hub's top the block from z = 5 to 11: its front leaning back 12.5° through y = −3.33,
//! the wings 2 thick behind it out to x = ±3.5, between them the block out to x = ±2.5 and back to
//! the cylinder of radius 5 about x = 0, y = −2; its foot filleted 0.25 all round. On it the shaft
//! of radius 1.25 to z = 19, the round of its foot (0.25) and the chamfer of its top (0.25) drawn in
//! its meridian.
//!
//! Cut from it: the ten holes of radius 0.375 on the circle of radius 8.75, counterbored 0.75 to
//! z = 0.5; the slot 1.5 wide in each end of the bar, its floor at z = 1.8, round about x = ±8, with
//! holes of radius 0.15625 drilled to z = 0.6 at x = ±8 and ±9.25; three holes of radius 0.21095
//! drilled into each wing's end to x = ±2.3 along its middle; every drilled hole with a point of
//! 118°; and the two glyphs engraved 0.08 deep in the side x = 2.5, the file's own lines and arcs.
use crate::solids::*;
use solidcore_record::Seg2;
use solidcraft_kernel as k;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The file's unit, the inch, in millimetres: every dimension below is in inches, as the file
/// states it.
const IN: f64 = 25.4;

/// The radius every round of the part is filleted to.
const ROUND: f64 = 0.25;

/// The flange, its rim's flats, the hub and its top's chamfer, the bore and its mouth's chamfer.
const FLANGE_RADIUS: f64 = 11.;
const FLANGE_TOP: f64 = 1.;
const FLAT_X: f64 = 10.375;
const HUB_RADIUS: f64 = 6.;
const HUB_TOP: f64 = 5.;
const HUB_CHAMFER: f64 = 0.25;
const BORE_RADIUS: f64 = 5.;
const BORE_TOP: f64 = 4.;
const BORE_CHAMFER: f64 = 0.375;

/// The bar across the flange along x: its half-width, its crown's radius and axis height, its
/// flat, and how far either way it is drawn before the flats cut it.
const BAR_HALF: f64 = 2.75;
const CROWN_RADIUS: f64 = 8.;
const CROWN_AXIS: f64 = -5.75;
const BAR_FLAT: f64 = 2.15;
const BAR_REACH: f64 = 10.6;

/// The block on the hub: its top, its front's lean and where it stands on the hub's top, the
/// wings' thickness and reach, the middle's half-width and its back's cylinder; drawn from inside
/// the hub.
const BLOCK_TOP: f64 = 11.;
const LEAN: f64 = 12.5;
const FRONT_Y: f64 = -3.33;
const WING: f64 = 2.;
const WING_X: f64 = 3.5;
const MIDDLE_X: f64 = 2.5;
const BACK_Y: f64 = -2.;
const BACK_RADIUS: f64 = 5.;
const BLOCK_FOOT: f64 = 4.5;

/// The shaft on the block: its radius, its top and its top's chamfer.
const SHAFT_RADIUS: f64 = 1.25;
const SHAFT_TOP: f64 = 19.;
const SHAFT_CHAMFER: f64 = 0.25;

/// A drill's point: 118° included.
const POINT: f64 = 59.;

/// The flange's ten holes, through, counterbored from the top down to z = 0.5. Their centres as
/// the file has them.
const HOLES: [[f64; 2]; 10] = [
    [7.577722283, 4.375], [4.374518945, 7.578], [0., 8.75], [-4.374518945, 7.578],
    [-7.577722283, 4.375], [-7.577722283, -4.375], [-4.374518945, -7.578], [0., -8.75],
    [4.374518945, -7.578], [7.577722283, -4.375]];
const HOLE_RADIUS: f64 = 0.375;
const COUNTERBORE_RADIUS: f64 = 0.75;
const COUNTERBORE_FLOOR: f64 = 0.5;

/// The slot milled into each end of the bar, and the holes drilled in its floor.
const SLOT_HALF: f64 = 0.75;
const SLOT_END: f64 = 8.;
const SLOT_FLOOR: f64 = 1.8;
const SLOT_HOLES: [f64; 2] = [8., 9.25];
const SLOT_HOLE_RADIUS: f64 = 0.15625;
const SLOT_HOLE_DEPTH: f64 = 0.6;

/// The holes drilled into each wing's end x = ±3.5 to x = ±2.3: their axes' (y, z).
const CROSS: [[f64; 2]; 3] = [[-1.917754826, 6.75], [-1.612924665, 8.125], [-1.308094504, 9.5]];
const CROSS_RADIUS: f64 = 0.21095;
const CROSS_DEPTH: f64 = 2.3;

/// A corner of an outline (y, z), and the centre of the arc on to the next corner, with whether it
/// turns counter-clockwise seen from +x, where there is one.
type Corner = ([f64; 2], Option<([f64; 2], bool)>);

/// What is engraved into the side x = 2.5, its floor at x = 2.42: two glyphs, each the outline of
/// its floor as the file has it.
const ENGRAVED_FLOOR: f64 = 2.42;
const GLYPHS: [&[Corner]; 2] = [
    &[
        ([1.25, 8.635605704], None), ([1.25, 8.513460332], None),
        ([1.716101942, 8.513460332], None), ([1.716101942, 8.261126263], None),
        ([1.840551181, 8.261126263], None),
        ([1.840551181, 9.269128721], Some(([1.661546340, 9.269128721], true))),
        ([1.483054339, 9.255588449], None),
        ([1.483054339, 8.899216595], Some(([1.427491606, 8.904047806], false))),
        ([1.372172318, 8.896953147], None),
        ([1.372172318, 9.476144717], Some(([1.415186523, 9.476144717], false))),
        ([1.415186523, 9.519158922], None), ([1.840551181, 9.519158922], None),
        ([1.840551181, 9.642476437], None),
        ([1.415186523, 9.642476437], Some(([1.415186523, 9.477289914], true))),
        ([1.25, 9.477289914], None),
        ([1.25, 8.878845561], Some(([1.427616697, 8.907130030], true))),
        ([1.605233393, 8.878845561], None),
        ([1.605233393, 9.257851898], Some(([1.660760087, 9.257851898], false))),
        ([1.716101942, 9.253325001], None), ([1.716101942, 8.635605704], None),
    ],
    &[
        ([1.25, 10.5], None), ([1.25, 10.377854628], None),
        ([1.692656875, 10.377854628], Some(([1.692656875, 10.356599863], false))),
        ([1.707048149, 10.340958371], None),
        ([1.301945846, 9.968235731], Some(([1.388470152, 9.860126862], true))),
        ([1.388470152, 9.721656709], None), ([1.840551181, 9.721656709], None),
        ([1.840551181, 9.844974224], None),
        ([1.391411628, 9.844974224], Some(([1.390045901, 9.861241478], false))),
        ([1.378962663, 9.873226909], None),
        ([1.815987325, 10.277354916], Some(([1.728822506, 10.371615088], true))),
        ([1.728822506, 10.5], None),
    ],
];

/// A point in inches, in millimetres.
fn p(x: f64, y: f64, z: f64) -> Vec3 {
    v3(x * IN, y * IN, z * IN)
}

/// The plane through `o` (inches) spanned by `x` and `y`, facing `x × y`.
fn plane(o: Vec3, x: Vec3, y: Vec3) -> Plane {
    Plane { origin: o * IN, x, y }
}

/// A line between two points in inches.
fn line(a: [f64; 2], b: [f64; 2]) -> Seg2 {
    Seg2::Line { a: v2(a[0] * IN, a[1] * IN), b: v2(b[0] * IN, b[1] * IN) }
}

/// The arc about `c` of radius `r` (inches) from the angle `start` sweeping `sweep`.
fn arc(c: [f64; 2], r: f64, start: f64, sweep: f64) -> Seg2 {
    Seg2::Arc { center: v2(c[0] * IN, c[1] * IN), radius: r * IN, start, sweep }
}

/// The region inside the closed loop `segs`.
fn region(segs: Vec<Seg2>) -> Region2 {
    Region2 { outer: Loop2 { segs }, holes: vec![] }
}

/// The region inside the polygon through `pts` (inches).
fn poly(pts: &[[f64; 2]]) -> Region2 {
    polygon(&pts.iter().map(|&[x, y]| (x * IN, y * IN)).collect::<Vec<_>>())
}

/// The steps of an outline walked through its corners: each arc's radius its first corner's
/// distance from its centre, and its end where that circle crosses the ray to the next corner, so
/// that every step begins where the one before it ends.
fn outline(corners: &[Corner]) -> Vec<Seg2> {
    let mut at = corners[0].0;
    let mut segs = Vec::with_capacity(corners.len());
    for (k, &(_, round)) in corners.iter().enumerate() {
        let next = corners[(k + 1) % corners.len()].0;
        match round {
            None => {
                segs.push(line(at, next));
                at = next;
            }
            Some((c, ccw)) => {
                let r = (at[0] - c[0]).hypot(at[1] - c[1]);
                let a = (at[1] - c[1]).atan2(at[0] - c[0]);
                let b = (next[1] - c[1]).atan2(next[0] - c[0]);
                let sweep = if ccw { (b - a).rem_euclid(TAU) } else { -(a - b).rem_euclid(TAU) };
                segs.push(arc(c, r, a, sweep));
                at = [c[0] + r * b.cos(), c[1] + r * b.sin()];
            }
        }
    }
    segs
}

/// The solid the meridian `pts` (radius, height in inches) turns once about z.
fn turned(pts: &[[f64; 2]]) -> R<Body> {
    one(k::revolve(&xz(), &[poly(pts)], Vec2::ZERO, Vec2::Y, TAU)?)
}

/// The meridian polygon of a drilled hole (radius, depth in millimetres, along its axis from its
/// entry): from 1 short of the entry to `depth`, its point beyond.
fn drilled(r: f64, depth: f64) -> Vec<(f64, f64)> {
    vec![(0., -1.), (r, -1.), (r, depth), (0., depth + r / POINT.to_radians().tan())]
}

/// The drill of radius `r` entering at `entry` (inches) along `axis` into the material, `depth`
/// (inches) deep.
fn drill(entry: Vec3, axis: Vec3, r: f64, depth: f64) -> R<Body> {
    let side = if axis.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
    let u = side - axis * side.dot(axis);
    let section = polygon(&drilled(r * IN, depth * IN));
    one(k::revolve(&plane(entry, u * (1. / u.len()), axis), &[section], Vec2::ZERO, Vec2::Y, TAU)?)
}

/// `part` less `tool`, saying what failed.
fn cut_named(part: &Body, tool: R<Body>, what: &str) -> Result<Body, crate::Refusal> {
    Ok(cut(part, &tool?).map_err(|e| format!("{what}: {e}"))?)
}

/// The flange, the hub and the bar cut flat, every edge where they meet filleted, and the bore.
fn body() -> Result<Body, crate::Refusal> {
    let (r, t, h, c) = (FLANGE_RADIUS, FLANGE_TOP, HUB_RADIUS, HUB_CHAMFER);
    let flange = turned(&[[0., 0.], [r, 0.], [r, t], [h, t], [h, HUB_TOP - c], [h - c, HUB_TOP],
                          [0., HUB_TOP]])?;
    // the bar's section in (y, z): its walls up to the crown, the crown's arcs to the flat
    let w = BAR_HALF;
    let crown = |y: f64| CROWN_AXIS + (CROWN_RADIUS * CROWN_RADIUS - y * y).sqrt();
    let f = (CROWN_RADIUS * CROWN_RADIUS - (BAR_FLAT - CROWN_AXIS).powi(2)).sqrt();
    let angle = |y: f64| (crown(y) - CROWN_AXIS).atan2(y);
    let (a0, a1) = (angle(w), angle(f));
    let section = region(vec![
        line([-w, 0.5], [w, 0.5]),
        line([w, 0.5], [w, crown(w)]),
        arc([0., CROWN_AXIS], CROWN_RADIUS, a0, a1 - a0),
        line([f, BAR_FLAT], [-f, BAR_FLAT]),
        arc([0., CROWN_AXIS], CROWN_RADIUS, PI - a1, a1 - a0),
        line([-w, crown(w)], [-w, 0.5]),
    ]);
    let bar = extrude(&plane(v3(-BAR_REACH, 0., 0.), Vec3::Y, Vec3::Z), section, 0., 2. * BAR_REACH * IN)?;
    let mut part = union(&flange, &bar)?;
    for x0 in [FLAT_X, -12.] {
        let flat = block((x0 * IN, -12. * IN, -IN), ((x0 + 12. - FLAT_X) * IN, 12. * IN, 3. * IN));
        part = cut_named(&part, flat, "a flat of the flange")?;
    }
    // every edge where they meet, by a point on each: the hub's foot either side of the bar, the
    // feet of the bar's walls, and where the hub rises through the walls, the crown and the flat
    let x_wall = (h * h - w * w).sqrt();
    let (yc, xc) = (2., (h * h - 4.).sqrt());
    let mut edges = vec![p(0., h, t), p(0., -h, t)];
    for (sx, sy) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
        // the hub's meeting with the flat, halfway out to the crown either side of y = 0 (a seam
        // of the hub's cylinder may part it there)
        let yf = f / 2.;
        edges.push(p(sx * (h * h - yf * yf).sqrt(), sy * yf, BAR_FLAT));
        edges.push(p(sx * 8., sy * w, t));
        edges.push(p(sx * x_wall, sy * w, (t + crown(w)) / 2.));
        edges.push(p(sx * xc, sy * yc, crown(yc)));
    }
    let part = k::fillet(&part, &edges, ROUND * IN)
        .map_err(|e| format!("the rounds where the hub, the bar and the flange meet: {e}"))?;
    let (b, cb) = (BORE_RADIUS, BORE_CHAMFER);
    let bore = turned(&[[0., -0.1], [b + cb + 0.1, -0.1], [b, cb], [b, BORE_TOP], [0., BORE_TOP]]);
    Ok(cut_named(&part, bore, "the bore")?)
}

/// The block on the hub, its foot filleted all round.
fn block_on_hub(part: Body) -> Result<Body, crate::Refusal> {
    let tan = LEAN.to_radians().tan();
    let front = |z: f64| FRONT_Y + (z - HUB_TOP) * tan;
    let back = |z: f64| front(z) + WING / LEAN.to_radians().cos();
    let (z0, z1) = (BLOCK_FOOT, BLOCK_TOP);
    let across = |x: f64| plane(v3(-x, 0., 0.), Vec3::Y, Vec3::Z);
    let wings = poly(&[[front(z0), z0], [back(z0), z0], [back(z1), z1], [front(z1), z1]]);
    let wings = extrude(&across(WING_X), wings, 0., 2. * WING_X * IN)?;
    let middle = poly(&[[front(z0), z0], [BACK_Y + BACK_RADIUS + 0.5, z0],
                        [BACK_Y + BACK_RADIUS + 0.5, z1], [front(z1), z1]]);
    let middle = extrude(&across(MIDDLE_X), middle, 0., 2. * MIDDLE_X * IN)?;
    let round = k::cylinder(p(0., BACK_Y, z0), Vec3::Z, BACK_RADIUS * IN, (z1 - z0) * IN)?;
    let middle = common(&middle, &round)?;
    let part = union(&union(&part, &wings)?, &middle)?;
    // the foot, by a point on each edge: the front, the wings' ends and backs, the middle's sides
    // and its back
    let z = HUB_TOP;
    let side = (back(z) + BACK_Y + (BACK_RADIUS.powi(2) - MIDDLE_X.powi(2)).sqrt()) / 2.;
    let mut foot = vec![p(0., FRONT_Y, z), p(0., BACK_Y + BACK_RADIUS, z)];
    for s in [1., -1.] {
        foot.push(p(s * WING_X, (front(z) + back(z)) / 2., z));
        foot.push(p(s * (WING_X + MIDDLE_X) / 2., back(z), z));
        foot.push(p(s * MIDDLE_X, side, z));
    }
    Ok(k::fillet(&part, &foot, ROUND * IN).map_err(|e| format!("the block's foot: {e}"))?)
}

pub fn build() -> Result<Body, crate::Refusal> {
    let part = block_on_hub(body()?)?;
    // the shaft, the round of its foot and the chamfer of its top in its meridian
    let (r, f, c, t, b) = (SHAFT_RADIUS, ROUND, SHAFT_CHAMFER, SHAFT_TOP, BLOCK_TOP);
    let segs = vec![
        line([0., b - 0.1], [r + f, b - 0.1]),
        line([r + f, b - 0.1], [r + f, b]),
        arc([r + f, b + f], f, -FRAC_PI_2, -FRAC_PI_2),
        line([r, b + f], [r, t - c]),
        line([r, t - c], [r - c, t]),
        line([r - c, t], [0., t]),
        line([0., t], [0., b - 0.1]),
    ];
    let shaft = one(k::revolve(&xz(), &[region(segs)], Vec2::ZERO, Vec2::Y, TAU)?)?;
    let mut part = union(&part, &shaft).map_err(|e| format!("the shaft: {e}"))?;

    for [x, y] in HOLES {
        let through = k::cylinder(p(x, y, -0.1), Vec3::Z, HOLE_RADIUS * IN, 1.2 * IN);
        part = cut_named(&part, through, "a bolt hole")?;
        let top = COUNTERBORE_FLOOR;
        let counterbore = k::cylinder(p(x, y, top), Vec3::Z, COUNTERBORE_RADIUS * IN, 0.6 * IN);
        part = cut_named(&part, counterbore, "a counterbore")?;
    }
    for s in [1., -1.] {
        // the slot, from its round end out past the bar's end
        let (e, w, out) = (s * SLOT_END, SLOT_HALF, s * 11.);
        let slot = region(vec![
            line([out, -s * w], [e, -s * w]),
            arc([e, 0.], w, -s * FRAC_PI_2, -PI),
            line([e, s * w], [out, s * w]),
            line([out, s * w], [out, -s * w]),
        ]);
        let slot = extrude(&plane(v3(0., 0., SLOT_FLOOR), Vec3::X, Vec3::Y), slot, 0., IN);
        part = cut_named(&part, slot, "a slot")?;
        for x in SLOT_HOLES {
            let hole = drill(v3(s * x, 0., SLOT_FLOOR), -Vec3::Z, SLOT_HOLE_RADIUS, SLOT_FLOOR - SLOT_HOLE_DEPTH);
            part = cut_named(&part, hole, "a hole in a slot")?;
        }
        for [y, z] in CROSS {
            let hole = drill(v3(s * WING_X, y, z), v3(-s, 0., 0.), CROSS_RADIUS, WING_X - CROSS_DEPTH);
            part = cut_named(&part, hole, "a hole in a wing")?;
        }
    }
    for glyph in GLYPHS {
        let floor = plane(v3(ENGRAVED_FLOOR, 0., 0.), Vec3::Y, Vec3::Z);
        part = cut_named(&part, extrude(&floor, region(outline(glyph)), 0., 0.2 * IN), "the engraving")?;
    }
    Ok(part)
}
