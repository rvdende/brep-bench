//! NIST's Complex Test Case 4, a machined plate, built as its designer built it from numbers read
//! off the reference (as cad-kernel's likeness reads them, `kernels/cad-kernel`), in millimetres
//! as NIST drew it.
//!
//! The plate is the plan from x = −250 to 250, y = 0 to 780 (its sides from (±250, 400) leaning in
//! to (±175, 530), on to y = 780), its corners rounded to 25, 30 thick. Under it hangs a body 40
//! deep, the plan moved 55 in, its corners rounded to 13; the rim of its floor and its root against
//! the plate are filleted 5. Thirty bolt holes of radius 7 go through the plate, countersunk 90° to
//! a radius of 10; two dowel holes of radius 6.05 are drilled 15 up into its underside.
//!
//! The top is cut by two pockets down to z = 14.189, from x = ±40 to ±180 and y = 87.702 to
//! 687.702, their outer walls leaning in at the plate's slope to x = ±115, their corners rounded
//! to 5 and their floors' rims filleted 5 (a ball-end mill's). Under the body two pockets of the
//! same mill, hexagons, run up to z = −13.75, their ceilings' rims filleted 5 and their mouths
//! chamfered 5; and a slot 50 wide runs in from the body's front wall to a round end about
//! (0, 205), up to z = −14.875, the rim of its ceiling filleted 2.5.
//!
//! Two bosses hang from the floor between y = 305 and 455 and 505 and 655, x = ±40, down to
//! z = −90, their upright edges rounded to 4 and their roots filleted 4, each grooved along its
//! length 25 wide up to a round top about z = −65, drilled up 25 at six points (radius 3.325), and
//! crossed at z = −78 by a hole of radius 5. Two more, from x = ±65 to ±125 with a round end about
//! (±95, 105), their roots filleted 5, are cut off by a face leaning 22° from the floor's line
//! y = 225; each is drilled square to that face along its middle, 0, 30, 65 and 95 up the slope
//! from its round end's centre: holes of radius 5.1, 30 deep, at the ends, and between them holes
//! of radius 6, 40 deep, counterbored to 10 for 20. Every drilled hole ends in a 118° point.
//!
//! Everything is SolidCraft's kernel: prisms of the plans, holes turned from their meridians, and
//! its fillets and chamfers on the edges picked by a point on each.
use crate::solids::*;
use solidcore_record::Seg2;
use solidcraft_kernel as k;
use std::f64::consts::{PI, TAU};

/// A drill point's half-angle (degrees): 118° points throughout.
const POINT: f64 = 59.;

/// The plate's plan, its corners sharp (anticlockwise), each rounded to `PLATE_CORNER`.
const PLATE_PLAN: [[f64; 2]; 8] = [[-250., 0.], [250., 0.], [250., 400.], [175., 530.],
    [175., 780.], [-175., 780.], [-175., 530.], [-250., 400.]];
const PLATE_CORNER: f64 = 25.;
const PLATE: f64 = 30.;
/// The body under the plate: its plan the plate's moved in, its corners' radius, its floor and
/// the fillets of its floor's rim and of its root.
const BODY_INSET: f64 = 55.;
const BODY_CORNER: f64 = 13.;
const FLOOR: f64 = -40.;
const BODY_ROUND: f64 = 5.;

/// The bolt holes' axes, the right half's (the left's their mirror images), their radius and
/// their countersinks' radius at the top.
const BOLTS: [[f64; 2]; 15] = [[35., 20.], [110., 20.], [185., 20.], [230., 60.], [230., 135.],
    [230., 210.], [230., 285.], [230., 360.], [207., 435.], [169., 500.], [155., 560.],
    [155., 635.], [155., 710.], [110., 760.], [35., 760.]];
const BOLT: f64 = 7.;
const COUNTERSINK: f64 = 10.;
/// The dowel holes, drilled up into the plate's underside.
const DOWELS: [[f64; 2]; 2] = [[223.588, 25.], [-148.588, 752.095]];
const DOWEL: f64 = 6.05;
const DOWEL_DEPTH: f64 = 15.;

/// The right top pocket's walls, sharp (anticlockwise): its outer wall leaning in at the plate's
/// slope through (115, 491.987169669). The mill's radius rounds its corners and its floor's rim.
fn top_pocket() -> [[f64; 2]; 6] {
    let (x, y) = (115., 491.987169669);
    [[40., 87.702], [180., 87.702], [180., y - (180. - x) * 130. / 75.], [x, y], [x, 687.702],
     [40., 687.702]]
}
const TOP_FLOOR: f64 = 14.189;
const MILL: f64 = 5.;

/// The right pocket under the body (anticlockwise), cut by the same mill up to its ceiling, and
/// its mouth's chamfer.
const UNDER_POCKET: [[f64; 2]; 6] = [[79., 273.], [154., 273.], [154., 338.], [132., 403.],
    [101., 403.], [79., 338.]];
const UNDER_CEILING: f64 = -13.75;
const UNDER_CHAMFER: f64 = 5.;

/// The slot up into the body from its front wall: its half-width, the centre of its round end, its
/// ceiling, and the fillet of its ceiling's rim.
const SLOT: f64 = 25.;
const SLOT_END: f64 = 205.;
const SLOT_CEILING: f64 = -14.875;
const SLOT_ROUND: f64 = 2.5;

/// The first of the bosses under the body: its half-width, its ends and its bottom; the second
/// is the first moved `LOWER_PITCH` along y. Its upright edges' radius and its root's fillet.
const LOWER: [f64; 4] = [40., 305., 455., -90.];
const LOWER_PITCH: f64 = 200.;
const LOWER_CORNER: f64 = 4.;
const LOWER_ROOT: f64 = 4.;
/// The groove along it: its half-width, and the centre of its round top.
const GROOVE: f64 = 12.5;
const GROOVE_TOP: f64 = -65.;
/// The holes drilled up into it, their radius and depth; and the hole across it, along x: its y,
/// its z and its radius.
const LOWER_HOLES: [[f64; 2]; 6] = [[26.25, 335.], [26.25, 380.], [26.25, 425.], [-26.25, 335.],
    [-26.25, 380.], [-26.25, 425.]];
const LOWER_HOLE: f64 = 3.325;
const LOWER_HOLE_DEPTH: f64 = 25.;
const CROSS_HOLE: [f64; 3] = [402.5, -78., 5.];

/// The right leaning boss (the left its mirror image): its sides, the centre of its round end,
/// where its plan ends behind, the line of the floor its face leans from and how far (degrees),
/// and its root's fillet.
const LEAN_SIDES: [f64; 2] = [65., 125.];
const LEAN_END: f64 = 105.;
const LEAN_BACK: f64 = 240.;
const LEAN_FROM: f64 = 225.;
const LEAN: f64 = 22.;
const LEAN_ROOT: f64 = 5.;
/// Its holes, each how far up the slope from under the round end's centre, and its bores
/// (radius, depth from the face) in turn.
const LEAN_HOLES: [(f64, &[(f64, f64)]); 4] = [(0., &[(5.1, 30.)]),
    (30., &[(10., 20.), (6., 40.)]), (65., &[(10., 20.), (6., 40.)]), (95., &[(5.1, 30.)])];

/// The plane z = `z`, seen from above.
fn level(z: f64) -> Plane {
    Plane { origin: v3(0., 0., z), x: Vec3::X, y: Vec3::Y }
}

/// The outline `corners` (anticlockwise) moved `d` in, each side along its own normal, its corners
/// where the moved sides meet.
fn inset(corners: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = corners.len();
    let side = |k: usize| {
        let (a, b) = (corners[k], corners[(k + 1) % n]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        ([a[0] - t[1] * d, a[1] + t[0] * d], t)
    };
    (0..n)
        .map(|k| {
            let ((p, u), (q, v)) = (side((k + n - 1) % n), side(k));
            let s = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / (u[0] * v[1] - u[1] * v[0]);
            [p[0] + s * u[0], p[1] + s * u[1]]
        })
        .collect()
}

/// The outline `corners` mirrored in the plane x = 0, still anticlockwise.
fn mirrored(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().rev().map(|&[x, y]| [-x, y]).collect()
}

/// The closed outline through `corners` (anticlockwise), each rounded to `r` by an arc tangent to
/// both its sides: the region inside it, and the middle of each of its edges (arcs and sides, in
/// order), where an edge along it is picked.
fn rounded(corners: &[[f64; 2]], r: f64) -> (Region2, Vec<[f64; 2]>) {
    let n = corners.len();
    let along = |a: [f64; 2], b: [f64; 2]| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    // each corner's arc: where it leaves the side before, where it meets the side after, its
    // centre, its start angle and its signed sweep (the outline's turn there)
    let arcs: Vec<_> = (0..n)
        .map(|k| {
            let p = corners[k];
            let d1 = along(corners[(k + n - 1) % n], p);
            let d2 = along(p, corners[(k + 1) % n]);
            let turn = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
            let t = r * (turn.abs() / 2.).tan();
            let s = [p[0] - d1[0] * t, p[1] - d1[1] * t];
            let e = [p[0] + d2[0] * t, p[1] + d2[1] * t];
            let toward = if turn > 0. { [-d1[1], d1[0]] } else { [d1[1], -d1[0]] };
            let c = [s[0] + toward[0] * r, s[1] + toward[1] * r];
            (s, e, c, (s[1] - c[1]).atan2(s[0] - c[0]), turn)
        })
        .collect();
    let (mut segs, mut middles) = (Vec::new(), Vec::new());
    for k in 0..n {
        let (_, e, c, start, sweep) = arcs[k];
        segs.push(Seg2::Arc { center: v2(c[0], c[1]), radius: r, start, sweep });
        let m = start + sweep / 2.;
        middles.push([c[0] + r * m.cos(), c[1] + r * m.sin()]);
        let s = arcs[(k + 1) % n].0;
        segs.push(Seg2::Line { a: v2(e[0], e[1]), b: v2(s[0], s[1]) });
        middles.push([(e[0] + s[0]) / 2., (e[1] + s[1]) / 2.]);
    }
    (Region2 { outer: Loop2 { segs }, holes: vec![] }, middles)
}

/// The points of `middles` at the height `z`.
fn at(middles: &[[f64; 2]], z: f64) -> Vec<Vec3> {
    middles.iter().map(|&[x, y]| v3(x, y, z)).collect()
}

/// The solid turned once about the line through `entry` along `axis`, its meridian the polygon
/// through the `(radius, depth)` points, the depth from `entry` along `axis`, its first and last
/// points on the axis: a drill's body.
fn turned(entry: Vec3, axis: Vec3, meridian: &[[f64; 2]]) -> R<Body> {
    let side = if axis.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
    let u = side - axis * side.dot(axis);
    let u = u * (1. / u.len());
    let plane = Plane { origin: entry, x: u, y: axis };
    let section = polygon(&meridian.iter().map(|&[r, s]| (r, s)).collect::<Vec<_>>());
    one(k::revolve(&plane, &[section], Vec2::ZERO, Vec2::Y, TAU)?)
}

/// A drilled hole's meridian: each `(radius, depth)` bore in turn, from 1 short of the entry to its
/// depth from it, the last ending in a drill's point.
fn drilled(bores: &[(f64, f64)]) -> Vec<[f64; 2]> {
    let mut m = vec![[0., -1.]];
    let (mut depth, mut radius) = (-1., 0.);
    for &(r, d) in bores {
        m.push([r, depth]);
        m.push([r, d]);
        (depth, radius) = (d, r);
    }
    m.push([0., depth + radius / POINT.to_radians().tan()]);
    m
}

/// `part` less `tool`, saying what failed.
fn cut_named(part: &Body, tool: &Body, what: &str) -> Result<Body, crate::Refusal> {
    Ok(cut(part, tool).map_err(|e| format!("{what}: {e}"))?)
}

/// The plate and the body under it, the body's floor's rim and its root filleted.
fn plate_and_body() -> Result<Body, crate::Refusal> {
    let (plate, _) = rounded(&PLATE_PLAN, PLATE_CORNER);
    let plate = extrude(&level(0.), plate, 0., PLATE)?;
    let (plan, middles) = rounded(&inset(&PLATE_PLAN, BODY_INSET), BODY_CORNER);
    let body = extrude(&level(0.), plan, FLOOR, 0.)?;
    let part = union(&plate, &body)?;
    let mut edges = at(&middles, FLOOR);
    edges.extend(at(&middles, 0.));
    Ok(k::fillet(&part, &edges, BODY_ROUND).map_err(|e| format!("the body's floor's rim and root: {e}"))?)
}

/// A pocket milled into `part` along the walls `walls` (sharp, anticlockwise) from `open` to
/// `end`, its corners rounded to the mill's radius and the rim of its end filleted to it.
fn milled(part: &Body, walls: &[[f64; 2]], end: f64, open: f64, what: &str) -> Result<Body, crate::Refusal> {
    let (plan, middles) = rounded(walls, MILL);
    let tool = extrude(&level(0.), plan, end.min(open), end.max(open))?;
    let part = cut_named(part, &tool, what)?;
    Ok(k::fillet(&part, &at(&middles, end), MILL).map_err(|e| format!("{what}'s end's rim: {e}"))?)
}

/// The slot: its outline from outside the body's front wall to its round end, cut up to its
/// ceiling, the rim of its ceiling filleted.
fn slotted(part: &Body) -> Result<Body, crate::Refusal> {
    let segs = vec![
        Seg2::Line { a: v2(-SLOT, 40.), b: v2(SLOT, 40.) },
        Seg2::Line { a: v2(SLOT, 40.), b: v2(SLOT, SLOT_END) },
        Seg2::Arc { center: v2(0., SLOT_END), radius: SLOT, start: 0., sweep: PI },
        Seg2::Line { a: v2(-SLOT, SLOT_END), b: v2(-SLOT, 40.) },
    ];
    let plan = Region2 { outer: Loop2 { segs }, holes: vec![] };
    let tool = extrude(&level(0.), plan, FLOOR - 10., SLOT_CEILING)?;
    let part = cut_named(part, &tool, "the slot")?;
    let z = SLOT_CEILING;
    let rim = [v3(SLOT, 130., z), v3(0., SLOT_END + SLOT, z), v3(-SLOT, 130., z)];
    Ok(k::fillet(&part, &rim, SLOT_ROUND).map_err(|e| format!("the slot's ceiling's rim: {e}"))?)
}

/// The bosses under the body: each joined to the floor and its root filleted, then grooved and
/// drilled.
fn lower_bosses(mut part: Body) -> Result<Body, crate::Refusal> {
    let [w, y0, y1, bottom] = LOWER;
    for dy in [0., LOWER_PITCH] {
        let (y0, y1) = (y0 + dy, y1 + dy);
        let (plan, middles) = rounded(&[[-w, y0], [w, y0], [w, y1], [-w, y1]], LOWER_CORNER);
        part = union(&part, &extrude(&level(0.), plan, bottom, FLOOR)?)?;
        part = k::fillet(&part, &at(&middles, FLOOR), LOWER_ROOT)
            .map_err(|e| format!("a boss's root: {e}"))?;
        // the groove: a slot under the round top, along the boss and past both ends
        let slot = block((-GROOVE, y0 - 5., bottom - 1.), (GROOVE, y1 + 5., GROOVE_TOP))?;
        part = cut_named(&part, &slot, "a boss's groove")?;
        let top = k::cylinder(v3(0., y0 - 5., GROOVE_TOP), Vec3::Y, GROOVE, y1 - y0 + 10.)?;
        part = cut_named(&part, &top, "a boss's groove's top")?;
        for [x, y] in LOWER_HOLES {
            let hole = turned(v3(x, y + dy, bottom), Vec3::Z, &drilled(&[(LOWER_HOLE, LOWER_HOLE_DEPTH)]))?;
            part = cut_named(&part, &hole, "a hole up into a boss")?;
        }
        let [cy, cz, cr] = CROSS_HOLE;
        let across = k::cylinder(v3(-w - 1., cy + dy, cz), Vec3::X, cr, 2. * w + 2.)?;
        part = cut_named(&part, &across, "the hole across a boss")?;
    }
    Ok(part)
}

/// A leaning boss on the side `s` (+1 right, −1 left): its plan hung from the floor and joined,
/// its root filleted all round, then everything under the floor below its leaning face cut away,
/// and its holes drilled square to that face.
fn leaning_boss(part: Body, s: f64) -> Result<Body, crate::Refusal> {
    let [x0, x1] = LEAN_SIDES;
    let (c, r) = ((x0 + x1) / 2., (x1 - x0) / 2.);
    let bottom = -110.;
    // anticlockwise on the right: up the outer side, back, down the inner side, round the end
    let segs = vec![
        Seg2::Line { a: v2(x1, LEAN_END), b: v2(x1, LEAN_BACK) },
        Seg2::Line { a: v2(x1, LEAN_BACK), b: v2(x0, LEAN_BACK) },
        Seg2::Line { a: v2(x0, LEAN_BACK), b: v2(x0, LEAN_END) },
        Seg2::Arc { center: v2(c, LEAN_END), radius: r, start: PI, sweep: PI },
    ];
    // on the left, the same mirrored and walked the other way
    let segs = if s > 0. {
        segs
    } else {
        segs.iter()
            .rev()
            .map(|seg| match seg {
                Seg2::Line { a, b } => Seg2::Line { a: v2(-b.x, b.y), b: v2(-a.x, a.y) },
                Seg2::Arc { center, radius, start, sweep } => Seg2::Arc {
                    center: v2(-center.x, center.y),
                    radius: *radius,
                    start: PI - start - sweep,
                    sweep: *sweep,
                },
                other => other.clone(),
            })
            .collect()
    };
    let plan = Region2 { outer: Loop2 { segs }, holes: vec![] };
    let part = union(&part, &extrude(&level(0.), plan, bottom, FLOOR)?)?;
    let mid = (LEAN_END + LEAN_BACK) / 2.;
    let root = [v3(s * x1, mid, FLOOR), v3(s * c, LEAN_BACK, FLOOR), v3(s * x0, mid, FLOOR),
                v3(s * c, LEAN_END - r, FLOOR)];
    let part = k::fillet(&part, &root, LEAN_ROOT).map_err(|e| format!("a leaning boss's root: {e}"))?;
    // what lies under the face leaning from the floor's line y = LEAN_FROM, under the floor, its
    // section in (y, z) drawn on the plane x = const and pushed across the boss
    let tan = LEAN.to_radians().tan();
    let face = |y: f64| FLOOR - (LEAN_FROM - y) * tan;
    let (ya, yb) = (LEAN_END - r - 15., LEAN_BACK + 15.);
    let under = polygon(&[(ya, bottom - 10.), (yb, bottom - 10.), (yb, FLOOR), (LEAN_FROM, FLOOR),
                          (ya, face(ya))]);
    let side = Plane { origin: v3(s.min(0.) * (x1 + 10.) + s.max(0.) * (x0 - 10.), 0., 0.), x: Vec3::Y, y: Vec3::Z };
    let wedge = extrude(&side, under, 0., x1 - x0 + 20.)?;
    let mut part = cut_named(&part, &wedge, "a leaning boss's face")?;
    // the face's point under the round end's centre, the way up its slope, and its normal
    let (sn, co) = LEAN.to_radians().sin_cos();
    let foot = v3(s * c, LEAN_END, face(LEAN_END));
    let (slope, up) = (v3(0., co, sn), v3(0., -sn, co));
    for (along, bores) in LEAN_HOLES {
        let hole = turned(foot + slope * along, up, &drilled(bores))?;
        part = cut_named(&part, &hole, "a hole in a leaning boss")?;
    }
    Ok(part)
}

pub fn build() -> Result<Body, crate::Refusal> {
    let mut part = plate_and_body()?;

    // the bolt holes, countersunk from the top, and the dowel holes
    let bolt = [[0., -1.], [COUNTERSINK + 1., -1.], [BOLT, COUNTERSINK - BOLT], [BOLT, PLATE + 1.],
                [0., PLATE + 1.]];
    for [x, y] in BOLTS {
        for x in [x, -x] {
            part = cut_named(&part, &turned(v3(x, y, PLATE), v3(0., 0., -1.), &bolt)?, "a bolt hole")?;
        }
    }
    for [x, y] in DOWELS {
        let dowel = turned(v3(x, y, 0.), Vec3::Z, &drilled(&[(DOWEL, DOWEL_DEPTH)]))?;
        part = cut_named(&part, &dowel, "a dowel hole")?;
    }

    // the pockets in the top, and under the body with their mouths chamfered, and the slot
    let mut mouths = Vec::new();
    for s in [1., -1.] {
        let side = |walls: &[[f64; 2]]| if s > 0. { walls.to_vec() } else { mirrored(walls) };
        part = milled(&part, &side(&top_pocket()), TOP_FLOOR, PLATE + 1., "a top pocket")?;
        let walls = side(&UNDER_POCKET);
        part = milled(&part, &walls, UNDER_CEILING, FLOOR - 10., "a pocket under the body")?;
        mouths.extend(at(&rounded(&walls, MILL).1, FLOOR));
    }
    part = k::chamfer(&part, &mouths, UNDER_CHAMFER)
        .map_err(|e| format!("the pockets' mouths under the body: {e}"))?;
    part = slotted(&part)?;

    // the bosses under the body
    part = lower_bosses(part)?;
    for s in [1., -1.] {
        part = leaning_boss(part, s)?;
    }
    Ok(part)
}
