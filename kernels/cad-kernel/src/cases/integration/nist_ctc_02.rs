//! NIST CTC-02, the cast housing of NIST's MBE PMI test parts, rebuilt from the numbers read off
//! its STEP file (`nist_ctc_02_asme1_ap242-e2.stp`, millimetres; every number below is read off
//! its faces, edges and points, and nothing is read at run time).
//!
//! The housing is a hollow casting open at the top (z = 0), its walls drafted 2°, every edge of
//! the shell rounded to 25.  It is built feature by feature:
//!
//! * **The shell.**  Its plan at z = 0 is the union of a wide hexagon, (±250, 0), (±250, 400) and
//!   (±105.77, 650), and a narrow rectangle, x ±175, y 360 to 780, the rectangle's sides meeting
//!   the hexagon's slanted ones at y = 530; its walls lean 2° in as they go down to the floor at
//!   z = −330.  It is drafted (`drafted_through`) and every edge rounded to 25 in one call
//!   (`rounded`): where the concave corners at y = 530 meet the floor's round, the ball rolls round
//!   on the tube about an ellipse.
//! * **The cavity.**  The same, moved in by the wall of 40 (40 / cos 2° in plan, `offset`), its
//!   floor at z = −290, rounded to 25 and cut away.
//! * **The lugs** (the bolted ears at the top, two each side, mirrored in x = 0): drafted 3° from
//!   their top at z = 40, their side walls splayed 10° in plan, their floor rising 5° outward to
//!   z = −40 at their rim (x = 340 and 265), the wide one notched from x = 305 between y = 140 and
//!   260; every edge rounded to 10 in one call (the notch's concave corners as the shell's), stood
//!   back above the body's top to x = 270 and 195, filled to 10 against the wall (fills rolled
//!   between two planes, cut where they meet the fill rolled round the lug's corner round) and to 6
//!   under the step at its back.  Their bolt holes are 22 through, spot-faced to 60 from below up
//!   to z = −41.
//! * **The side pads**: an ellipse 240 by 180 about (±265, 200, −185) in the plane of the pad's
//!   face, run 35 back into the wall growing 3° all round, filled to 10 against the wall, bored
//!   (meridian steps 100, 52, 115 across) with ten tapped holes (8.38, 25 deep) about it.
//! * **The end pads**: a circle of 200 about x = 0, z = −140 on the faces y = −40 and 820, run 60
//!   into the walls growing 3°, filled to 10, bored in steps (120, 40, 75, 115 across).
//! * **The foot** under the floor: its outline at z = −360 a hexagon (±135, 115), (±135, 365),
//!   (±82.5, 465), its walls leaning 3° out as they rise to the floor, filled to 10 against it
//!   (each wall's fill rolled between two planes and mitred with the next at the foot's corners).
//!   In its face a recess (round a hexagon of circles of 8, drafted 3°, up to z = −330, its ceiling's
//!   edges rounded to 8), a slot through into the cavity (a rectangle x ±35, y 196 to 376 rounded
//!   to 15, and a circle of 120 about y = 286), and a groove 8 wide and 8 deep round the recess.
//! * **The drilled holes**: thirty tapped holes in the top (10.1, 30 deep), two dowel holes (12, 25
//!   deep), twenty in the side pads and twenty-two in the foot (8.38, 25 deep), each with its 118°
//!   drill point.
//!
//! What is not built as the part has it, and why:
//!
//! * The recess's ceiling round of 8 runs through its corners, where the walls are cones of radius
//!   6.4 at the ceiling, smaller than the ball; `roll` will not take a ball round such a corner, so
//!   each corner's round is built by hand as the rolling ball makes it (`recess_corner`: the lemon
//!   of a spindle torus, its ball's centre running back round the cone's axis), less a film of
//!   0.085 at most where the lemon runs on across the axis.  The part has a B-spline there, within
//!   0.1 of the lemon.
//! * The side pad's drafted flank is a ruled rational net between the ellipse and the ellipse with
//!   both semi-axes grown by 35 tan 3°, where the part's sections are the ellipse's parallels:
//!   `drafted` builds those exactly, but no ball rolls on its face yet to fill it into the wall,
//!   and on a fitted net's the fill's closed crease does not close.  It is some 2 mm² and 45 mm³
//!   off on each side.
//! * Every other fill along a curved edge is the kernel's own `roll`, not the part's B-spline.
//!
//! Built so, the harness reads its volume 1.6e-6 under the part's, its area 1.4e-6 over, its
//! centroid 7.6e-7 off and its inertia 1.1e-6: within the case's 4e-6.
use crate::sketch::{block, drafted_through, named, polygon};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, kept, lofted, offset, prism, revolve, Profile, ProfileEdge};
use cad_kernel::fillet::roll;
use cad_kernel::geom::{tolerance, Frame, Rigid, V};
use cad_kernel::nurbs::Net;
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{add, cross, dot, scale, sub, unit};
use std::f64::consts::TAU;

/// The shell's draft in degrees, its wall, its floor and the round of its edges.
const DRAFT: f64 = 2.;
const WALL: f64 = 40.;
const BOTTOM: f64 = -330.;
const ROUND: f64 = 25.;
/// How far above the top (z = 0) the shell is drafted from before being cut off there: far enough
/// that what its rounds do at that top, the tubes at its concave corners too, is all cut off.
const ABOVE: f64 = 120.;
/// The shell's plan at z = 0, anticlockwise from above: the union of the wide hexagon and the
/// narrow rectangle, whose sides meet the hexagon's slanted ones at y = 530.
const OUTLINE: [[f64; 2]; 8] = [[-250., 0.], [250., 0.], [250., 400.], [175., 530.], [175., 780.],
    [-175., 780.], [-175., 530.], [-250., 400.]];

/// A plan outline at z = 0 walked clockwise seen from above (so it faces down).
fn plan(points: &[[f64; 2]]) -> Profile { plan_at(points, 0.) }

/// A plan outline at z = `z`, given anticlockwise seen from above, walked clockwise (facing down).
fn plan_at(points: &[[f64; 2]], z: f64) -> Profile {
    let mut p: Vec<V> = points.iter().map(|q| [q[0], q[1], z]).collect();
    p.reverse();
    polygon(&p)
}

/// The prism on `p` (at z = 0, facing down) from `ABOVE` down to `floor`, its sides leaning 2° in
/// as they go down, every edge rounded to 25 in one call: where the outline's concave corners meet
/// the floor's round, the ball rolls round on the tube about an ellipse (cad-kernel's `rounded`).
fn rounded_body(p: &Profile, floor: f64) -> Result<Brep, String> {
    let piece = drafted_through(p, ABOVE, -floor, DRAFT.to_radians())?;
    let tol = tolerance(piece.size());
    let edges: Vec<usize> = (0..piece.edges().len()).collect();
    Ok(rounded(&piece, &edges, ROUND, tol)?)
}

/// The draft of the lugs, the pads, the foot and the recess, in degrees.
const FEATURE_DRAFT: f64 = 3.;
/// The lugs' top, the height their floor stands at at their rim, its rise outward in degrees, and
/// the splay of their side walls in plan, in degrees.
const LUG_TOP: f64 = 40.;
const LUG_FLOOR: f64 = -40.;
const FLOOR_RISE: f64 = 5.;
const SIDE_SPLAY: f64 = 10.;
/// The round of the lugs' and pads' edges and of their fills against the body, and the fill under
/// the step at a lug's back.
const LUG_ROUND: f64 = 10.;
const STEP_ROUND: f64 = 6.;

/// The tangent of the side walls' splay.
fn splay() -> f64 { SIDE_SPLAY.to_radians().tan() }

/// A lug on `outline` at z = 40 (anticlockwise from above), its sides leaning 3° in as they go
/// down, cut by the lug's floor (rising 5° outward to z = −40 at x = `rim`), every edge rounded to
/// 10 in one call (where the wide lug's notch has concave corners, the ball rolls round them on the
/// tube about an ellipse), cut off at z = 40. `rounded` also rounds the piece's top, which
/// stands high enough above z = 40 that what it rounds there is cut off.
fn lug_solid(outline: &[[f64; 2]], rim: f64) -> Result<Brep, String> {
    let p = plan_at(outline, LUG_TOP);
    let piece = drafted_through(&p, 40., 100., FEATURE_DRAFT.to_radians())?;
    let (s, c) = FLOOR_RISE.to_radians().sin_cos();
    let piece = kept(&piece, [rim, 0., LUG_FLOOR], [-s, 0., c], 0.)?;
    let tol = tolerance(piece.size());
    let edges: Vec<usize> = (0..piece.edges().len()).collect();
    Ok(kept(&rounded(&piece, &edges, LUG_ROUND, tol)?, [0., 0., LUG_TOP], [0., 0., -1.], 0.)?)
}

/// A lug: its outline at z = 40, the x at which its floor stands at z = −40, the x it stands back
/// to above the body's top, the body's wall it stands on (x at z = 0), its side walls at z = 40 (a
/// corner and whether the wall runs up in y toward the body), and its bolt holes.
struct Lug {
    outline: Vec<[f64; 2]>,
    rim: f64,
    step: f64,
    wall: f64,
    sides: [([f64; 2], bool); 2],
    holes: Vec<[f64; 2]>,
}

/// The point at x on the side wall through `corner` at z = 40 running down to the body in y when
/// `up` is false, at height z (the wall leaning 3° into the lug as it goes down).
fn on_side((corner, up): ([f64; 2], bool), x: f64, z: f64) -> V {
    let sign = if up { 1. } else { -1. };
    let shift = (LUG_TOP - z) * FEATURE_DRAFT.to_radians().tan() / SIDE_SPLAY.to_radians().cos();
    [x, corner[1] + sign * ((corner[0] - x) * splay() - shift), z]
}

/// The side wall's outward normal.
fn side_normal((_, up): ([f64; 2], bool)) -> V {
    let (s3, c3) = FEATURE_DRAFT.to_radians().sin_cos();
    let (s, c) = SIDE_SPLAY.to_radians().sin_cos();
    [s * c3, if up { c * c3 } else { -c * c3 }, -s3]
}

/// The floor's height at x.
fn floor_at(rim: f64, x: f64) -> f64 { LUG_FLOOR - (rim - x) * FLOOR_RISE.to_radians().tan() }

/// The body's wall at z (x at z = 0 being `wall`).
fn wall_at(wall: f64, z: f64) -> f64 { wall + z * DRAFT.to_radians().tan() }

impl Lug {
    /// The lug's solid, stood back to `step` above the body's top.
    fn solid(&self) -> Result<Brep, String> {
        let lug = lug_solid(&self.outline, self.rim)?;
        let (lo, hi) = lug.bounds();
        let back = block([lo[0] - 1., lo[1] - 1., 0.], [self.step, hi[1] + 1., LUG_TOP + 1.])?;
        Ok(combined(&lug, &back, Op::Cut, 0.)?)
    }
}

/// The lugs on the +x side (the −x side's their mirror images).
fn lugs() -> Vec<Lug> {
    // the point at x on the side wall through (x0, y0) at the top, running up in y when `up`
    let w = |x0: f64, y0: f64, x: f64, up: bool| {
        [x, if up { y0 + (x0 - x) * splay() } else { y0 - (x0 - x) * splay() }]
    };
    // the wide lug, x 270–340 at its top, its notch from x = 305 out between y 140 and 260
    let wide = Lug {
        outline: vec![w(340., 50., 225., false), [340., 50.], [340., 140.],
            w(340., 140., 305., true), w(340., 260., 305., false), [340., 260.], [340., 350.],
            w(340., 350., 225., true)],
        rim: 340., step: 270., wall: 250.,
        sides: [([340., 50.], false), ([340., 350.], true)],
        holes: vec![[302., 97.], [302., 302.]],
    };
    let narrow = Lug {
        outline: vec![w(265., 574., 150., false), [265., 574.], [265., 690.],
            w(265., 690., 150., true)],
        rim: 265., step: 195., wall: 175.,
        sides: [([265., 574.], false), ([265., 690.], true)],
        holes: vec![[227., 635.]],
    };
    vec![wide, narrow]
}

/// The fill of radius `r` in the concave edge where the solids within two planes meet (each plane
/// a point on it and its outward normal), rolled about `at` (a point on the edge) against two
/// blocks reaching `REACH` every way from it, so that it runs on past wherever it is to be cut off.
fn concave_fill(a: (V, V), b: (V, V), at: V, r: f64) -> Result<Brep, String> {
    rolled_between(a, b, at, r, Op::Union)
}

/// The piece a round of radius `r` takes off the convex edge where two planes (each a point on it
/// and its outward normal) meet, about `at` (a point on the edge), run on as `concave_fill`'s is.
fn convex_round(a: (V, V), b: (V, V), at: V, r: f64) -> Result<Brep, String> {
    rolled_between(a, b, at, r, Op::Common)
}

/// How far every way from a point on its edge a fill or round is rolled.
const REACH: f64 = 250.;

/// The round rolled along the edge of the solid within both planes (`Op::Common`) or either
/// (`Op::Union`), the solid a cube reaching `REACH` every way from `at`.
fn rolled_between(a: (V, V), b: (V, V), at: V, r: f64, op: Op) -> Result<Brep, String> {
    let reach = [REACH; 3];
    let cube = block(sub(at, reach), add(at, reach))?;
    let (within_a, within_b) = (kept(&cube, a.0, scale(a.1, -1.), 0.)?,
        kept(&cube, b.0, scale(b.1, -1.), 0.)?);
    let both = combined(&within_a, &within_b, op, 0.)?;
    let both = named(both);
    Ok(roll(&both, at, r, tolerance(both.size()))?.piece)
}

/// The point where three planes (each a point on it and its normal) meet.
fn meet(planes: [(V, V); 3]) -> V {
    let [(p0, n0), (p1, n1), (p2, n2)] = planes;
    let d = [dot(p0, n0), dot(p1, n1), dot(p2, n2)];
    let det = dot(n0, cross(n1, n2));
    let sum = add(add(scale(cross(n1, n2), d[0]), scale(cross(n2, n0), d[1])),
        scale(cross(n0, n1), d[2]));
    scale(sum, 1. / det)
}

/// The plane `(p, n)` moved `d` along its normal.
fn moved((p, n): (V, V), d: f64) -> (V, V) { (add(p, scale(n, d)), n) }

/// Where a lug's round between its side and its floor (both convex, round `r`) meets the body's
/// wall: the round's axis, the sections where the wall's fills along the side and the floor end on
/// it, and the fill rolled round it.
struct Corner { wall: (V, V), axis: (V, V), r: f64, side_end: V, up: V, floor_end: V, inward: V }

impl Corner {
    fn new(wall: (V, V), side: (V, V), floor: (V, V), r: f64) -> Corner {
        let a0 = unit(cross(side.1, floor.1));
        let a = if dot(a0, wall.1) > 0. { a0 } else { scale(a0, -1.) };
        // the round's axis where it crosses the wall
        let q = meet([moved(side, -r), moved(floor, -r), wall]);
        // each fill's last section: square to its run, through its ball's centre where the ball
        // touches the round's line of contact with the flat face
        let side_end = meet([moved(wall, r), moved(side, r), (q, cross(a, side.1))]);
        let floor_end = meet([moved(wall, r), moved(floor, r), (q, cross(a, floor.1))]);
        let t = unit(cross(wall.1, side.1));
        let up = if t[2] > 0. { t } else { scale(t, -1.) };
        let t = unit(cross(wall.1, floor.1));
        let inward = if dot(t, side.1) < 0. { t } else { scale(t, -1.) };
        Corner { wall, axis: (q, a), r, side_end, up, floor_end, inward }
    }

    /// The fill rolled round the round where it meets the wall, between the two fills' ends.
    fn blend(&self) -> Result<Brep, String> {
        let (q, a) = self.axis;
        let cube = block(sub(q, [60.; 3]), add(q, [60.; 3]))?;
        let behind = kept(&cube, self.wall.0, scale(self.wall.1, -1.), 0.)?;
        let rod = prism(&disc(sub(q, scale(a, 30.)), a, self.r), 0., 60.)?;
        let both = named(combined(&behind, &rod, Op::Union, 0.)?);
        let e = unit(cross(a, self.up));
        let ring = roll(&both, add(q, scale(e, self.r)), self.r, tolerance(both.size()))?.piece;
        let ring = kept(&ring, self.side_end, scale(self.up, -1.), 0.)?;
        Ok(kept(&ring, self.floor_end, scale(self.inward, -1.), 0.)?)
    }
}

/// The mirror in the plane x = 0.
fn mirror() -> Rigid { Rigid { r: [[-1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], t: [0.; 3] } }

/// `body` with the lug stood on it on both sides, its edges with the body filled to 10 (and the
/// step at its back to 6).
fn lugged(mut body: Brep, lug: &Lug) -> Result<Brep, String> {
    let round = lug.solid()?;
    let tol = tolerance(body.size());
    let (s, c) = FLOOR_RISE.to_radians().sin_cos();
    let (d2s, d2c) = DRAFT.to_radians().sin_cos();
    let wall = ([lug.wall, 0., 0.], [d2c, 0., -d2s]);
    let floor = ([lug.rim, 0., LUG_FLOOR], [s, 0., -c]);
    let middle = (lug.sides[0].0[1] + lug.sides[1].0[1]) / 2.;
    let zf = floor_at(lug.rim, lug.wall);
    let x = wall_at(lug.wall, zf);
    // the fill along the floor, and along each side, each run to the section where its ball first
    // touches the lug's round between that side and the floor; and the fill rolled round that
    // round, between those two sections
    let mut under = concave_fill(wall, floor, [x, middle, floor_at(lug.rim, x)], LUG_ROUND)?;
    let mut fills = Vec::new();
    for side in lug.sides {
        let z = zf / 2.;
        let flank = ([side.0[0], side.0[1], LUG_TOP], side_normal(side));
        let corner = Corner::new(wall, flank, floor, LUG_ROUND);
        let fill = concave_fill(wall, flank, on_side(side, wall_at(lug.wall, z), z), LUG_ROUND)?;
        let fill = kept(&fill, corner.side_end, corner.up, 0.)?;
        fills.push(kept(&fill, [0., 0., 0.], [0., 0., -1.], 0.)?);
        under = kept(&under, corner.floor_end, corner.inward, 0.)?;
        fills.push(corner.blend()?);
    }
    fills.push(under);
    for f in fills.iter().chain(std::iter::once(&round)) {
        body = combined(&body, f, Op::Union, 0.)?;
        body = combined(&body, &f.reflected(&mirror())?, Op::Union, 0.)?;
    }
    for x in [lug.step, -lug.step] {
        let fill = roll(&named(body.clone()), [x, middle, 0.], STEP_ROUND, tol)?;
        body = combined(&body, &fill.piece, Op::Union, 0.)?;
    }
    Ok(body)
}

/// The solid turned about the line through `o` along the unit `a` from its meridian, given as
/// (distance along the axis, radius) pairs.
fn turned(o: V, a: V, meridian: &[[f64; 2]]) -> Result<Brep, String> {
    let e = if a[2].abs() > 0.9 { [1., 0., 0.] } else { [0., 0., 1.] };
    let pts: Vec<V> =
        meridian.iter().map(|m| add(add(o, scale(a, m[0])), scale(e, m[1]))).collect();
    Ok(revolve(&polygon(&pts), o, a, TAU)?)
}

/// A hole drilled `depth` deep at `o` along `a` (into the part) with a drill of radius `r`, its
/// point of 118°, the drill started 5 before `o`.
fn drilled_hole(o: V, a: V, r: f64, depth: f64) -> Result<Brep, String> {
    let tip = depth + r / 59f64.to_radians().tan();
    turned(o, a, &[[-5., 0.], [-5., r], [depth, r], [tip, 0.]])
}

/// The outline round the circles `(centre, radius)`, listed anticlockwise about a convex polygon,
/// in the plane z = `z`: each circle's arc joined to the next's by the line tangent to both.
fn round_polygon(circles: &[([f64; 2], f64)], z: f64) -> Profile {
    let n = circles.len();
    // each side's outward normal, from circle k to k + 1
    let normals: Vec<[f64; 2]> = (0..n).map(|k| {
        let ((c0, r0), (c1, r1)) = (circles[k], circles[(k + 1) % n]);
        let d = [c1[0] - c0[0], c1[1] - c0[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let (t, n0) = ([d[0] / l, d[1] / l], [d[1] / l, -d[0] / l]);
        let s = -(r1 - r0) / l;
        let c = (1. - s * s).sqrt();
        [c * n0[0] + s * t[0], c * n0[1] + s * t[1]]
    }).collect();
    let mut edges = Vec::new();
    for k in 0..n {
        let (c, r) = circles[k];
        let (nin, nout) = (normals[(k + n - 1) % n], normals[k]);
        let a0 = nin[1].atan2(nin[0]);
        let mut a1 = nout[1].atan2(nout[0]);
        while a1 <= a0 { a1 += TAU; }
        let frame = Frame::new([c[0], c[1], z], [0., 0., 1.], [1., 0., 0.]);
        edges.push(ProfileEdge::Arc { frame, r, span: Some([a0, a1]) });
        let (c1, r1) = circles[(k + 1) % n];
        edges.push(ProfileEdge::Line { a: [c[0] + r * nout[0], c[1] + r * nout[1], z],
            b: [c1[0] + r1 * nout[0], c1[1] + r1 * nout[1], z] });
    }
    Profile { origin: [0., 0., z], normal: [0., 0., 1.], loops: vec![edges], names: Vec::new() }
}

/// The side pad on +x: the ellipse 240 by 180 about (265, 200, −185) in the plane x = 265, run
/// back into the wall to x = 230 growing 3° all round (each section the ellipse whose semi-axes
/// are both grown by its depth times tan 3°, a ruled net between the two ends).
fn side_pad() -> Result<Brep, String> {
    let (x0, depth) = (265., 35.);
    let grow = depth * FEATURE_DRAFT.to_radians().tan();
    let (yc, zc) = (200., -185.);
    let w = std::f64::consts::FRAC_1_SQRT_2;
    // two halves walked anticlockwise about −x, from +z through +y to −z and back through −y (their
    // seams where the ruling lies in the plane square to the wall, so a round rolls across them)
    let semi = |d: V, g: f64| if d[1] != 0. { 120. + g } else { 90. + g };
    let halves = [[[0., 0., 1.], [0., 1., 0.], [0., 0., -1.]],
        [[0., 0., -1.], [0., -1., 0.], [0., 0., 1.]]];
    let nets = halves.iter().map(|dirs| {
        let at = |x: f64, g: f64| -> Vec<V> {
            let p: Vec<V> = dirs.iter().map(|&d| scale(d, semi(d, g))).collect();
            let q = |v: V| [x, yc + v[1], zc + v[2]];
            vec![q(p[0]), q(add(p[0], p[1])), q(p[1]), q(add(p[1], p[2])), q(p[2])]
        };
        let (near, far) = (at(x0, 0.), at(x0 - depth, grow));
        Net { du: 2, dv: 1, uknots: vec![0., 0., 0., 0.5, 0.5, 1., 1., 1.],
            vknots: vec![0., 0., 1., 1.],
            poles: (0..5).map(|i| vec![near[i], far[i]]).collect(),
            weights: Some((0..5).map(|i| if i % 2 == 1 { vec![w, w] } else { vec![1., 1.] })
                .collect()) }
    }).collect();
    Ok(lofted([x0, yc, zc], [-1., 0., 0.], [0., depth], vec![nets])?)
}

/// The bottom pad's outline at z = −360, anticlockwise from above.
const FOOT: [[f64; 2]; 6] = [[-135., 115.], [135., 115.], [135., 365.], [82.5, 465.], [-82.5, 465.],
    [-135., 365.]];

/// `body` with the foot stood under it, z −360 to −330, its walls leaning 3° out as they rise,
/// filled to 10 where they meet the body's floor (each fill mitred with the next at the foot's
/// corners).
fn footed(body: Brep) -> Result<Brep, String> {
    let foot = drafted_through(&plan_at(&FOOT, -360.), 40., 0., FEATURE_DRAFT.to_radians())?;
    let mut body = combined(&body, &foot, Op::Union, 0.)?;
    let (s3, c3) = FEATURE_DRAFT.to_radians().sin_cos();
    let n = FOOT.len();
    let walls: Vec<(V, V)> = (0..n).map(|k| {
        let (a, b) = (FOOT[k], FOOT[(k + 1) % n]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        ([a[0], a[1], -360.], [c3 * d[1] / l, -c3 * d[0] / l, -s3])
    }).collect();
    let floor = ([0., 0., -330.], [0., 0., -1.]);
    for k in 0..n {
        let (a, b) = (FOOT[k], FOOT[(k + 1) % n]);
        // the edge's middle, where the wall (moved out 30 tan 3° at the floor) meets the floor
        let m = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
        let out = 30. * FEATURE_DRAFT.to_radians().tan() / c3;
        let wn = walls[k].1;
        let on = [m[0] + wn[0] / c3 * out, m[1] + wn[1] / c3 * out, -330.];
        let mut fill = concave_fill(floor, walls[k], on, LUG_ROUND)?;
        for j in [(k + n - 1) % n, (k + 1) % n] {
            let corner = if j == (k + 1) % n { b } else { a };
            let keep = unit(sub(wn, walls[j].1));
            fill = kept(&fill, [corner[0], corner[1], -360.], keep, 0.)?;
        }
        body = combined(&body, &fill, Op::Union, 0.)?;
    }
    Ok(body)
}

/// The recess in the foot, its outline at z = −360 round circles of 8, its walls leaning 3° in as
/// they rise to its ceiling at z = −330, rounded to 8 there.
fn recess() -> Result<Brep, String> {
    let centres = [[82., 168.], [82., 351.9332], [50.4649, 412.], [-50.4649, 412.],
        [-82., 351.9332], [-82., 168.]];
    let circles: Vec<([f64; 2], f64)> = centres.iter().map(|&c| (c, 8.)).collect();
    let outline = round_polygon(&circles, -360.);
    let mut tool = drafted_through(&outline, 5., 30., FEATURE_DRAFT.to_radians())?;
    let (s3, c3) = FEATURE_DRAFT.to_radians().sin_cos();
    let ceiling = ([0., 0., -330.], [0., 0., 1.]);
    let n = centres.len();
    for k in 0..n {
        let (a, b) = (centres[k], centres[(k + 1) % n]);
        let d = [b[0] - a[0], b[1] - a[1], 0.];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let m = [d[1] / l, -d[0] / l, 0.];
        let wall = ([a[0] + 8. * m[0], a[1] + 8. * m[1], -360.], [c3 * m[0], c3 * m[1], s3]);
        let reach = 8. - 30. * FEATURE_DRAFT.to_radians().tan();
        let on = [(a[0] + b[0]) / 2. + reach * m[0], (a[1] + b[1]) / 2. + reach * m[1], -330.];
        let mut round = convex_round(ceiling, wall, on, 8.)?;
        round = kept(&round, [a[0], a[1], 0.], scale(d, 1. / l), 0.)?;
        round = kept(&round, [b[0], b[1], 0.], scale(d, -1. / l), 0.)?;
        tool = combined(&tool, &round, Op::Cut, 0.)?;
    }
    for k in 0..n {
        tool = combined(&tool, &recess_corner(&centres, k)?, Op::Cut, 0.)?;
    }
    Ok(tool)
}

/// What the ceiling's round of 8 takes off the recess's corner about `centres[k]`, whose wall is
/// a cone of radius 8 − (z + 360) tan 3°, under 8 at the ceiling: the ball touching the ceiling and
/// the cone cannot lie on the cone's side of its axis, so as its contact runs round the cone its
/// centre runs back round the axis on the far side, a circle of radius ρ = 8 sec 3° − 8 + 22 tan 3°
/// (where the straight rounds' spines, square to the walls through the axis, end), and the round is
/// the lemon of the spindle torus its ball sweeps. It is the region between the ceiling, the cone
/// and the lemon in the plane of the axis, turned about the axis from the contact's direction on
/// the wall before the corner to that on the wall after it. Where the lemon runs on across the
/// axis, just under the ceiling, it is left out: what it takes is a film of 0.085 or less, over a
/// quarter of a disc 1.16 across.
fn recess_corner(centres: &[[f64; 2]], k: usize) -> Result<Brep, String> {
    let n = centres.len();
    let t = FEATURE_DRAFT.to_radians().tan();
    let (r, ceiling, low) = (8., -330., -360.);
    let rho = r * (1. + t * t).sqrt() - r + (ceiling - r - low) * t;
    let normal = |a: [f64; 2], b: [f64; 2]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        [d[1] / l, -d[0] / l, 0.]
    };
    let c = centres[k];
    let (nin, nout) = (normal(centres[(k + n - 1) % n], c), normal(c, centres[(k + 1) % n]));
    let turn = cross(nin, nout)[2].atan2(dot(nin, nout));
    let axis = [c[0], c[1], 0.];
    // in the plane of the axis along nin: s out from the axis, z up
    let at = |s: f64, z: f64| [c[0] + s * nin[0], c[1] + s * nin[1], z];
    let (zc, cone_top) = (ceiling - r, r - (ceiling - low) * t);
    let (th_c, th_a) = (t.atan(), (rho / r).acos());
    let frame = Frame::new(at(-rho, zc), cross(nin, [0., 0., 1.]), nin);
    let tangent = at(-rho + r * th_c.cos(), zc + r * th_c.sin());
    let crossing = at(0., zc + r * th_a.sin());
    let edges = vec![
        ProfileEdge::Arc { frame, r, span: Some([th_c, th_a]) },
        ProfileEdge::Line { a: crossing, b: at(0., ceiling) },
        ProfileEdge::Line { a: at(0., ceiling), b: at(cone_top, ceiling) },
        ProfileEdge::Line { a: at(cone_top, ceiling), b: tangent },
    ];
    let p = Profile { origin: at(0., ceiling), normal: cross(nin, [0., 0., 1.]), loops: vec![edges],
        names: Vec::new() };
    Ok(revolve(&p, axis, [0., 0., 1.], turn)?)
}

/// The slot through the floor of the recess into the cavity: the rectangle x ±35, y 196 to 376 with
/// its corners rounded to 15, and the circle of 60 about (0, 286).
fn slot() -> Result<Brep, String> {
    let c = |x: f64, y: f64| ([x, y], 15.);
    let rect = round_polygon(&[c(20., 211.), c(20., 361.), c(-20., 361.), c(-20., 211.)], -340.);
    let circle = disc([0., 286., -340.], [0., 0., 1.], 60.);
    Ok(combined(&prism(&rect, 0., 60.)?, &prism(&circle, 0., 60.)?, Op::Union, 0.)?)
}

/// The groove 8 wide and 8 deep in the foot's face round the recess.
fn groove() -> Result<Brep, String> {
    let ring = |r: f64| round_polygon(&[([91., 159.], r), ([91., 354.1521], r),
        ([55.9048, 421.], r), ([-55.9048, 421.], r), ([-91., 354.1521], r), ([-91., 159.], r)],
        -365.);
    Ok(combined(&prism(&ring(18.), 0., 13.)?, &prism(&ring(10.), -1., 14.)?, Op::Cut, 0.)?)
}

/// The bores: through each side pad and each end pad, stepped (the meridians from each pad's face).
fn bores() -> Result<Vec<Brep>, String> {
    let end = [[-10., 0.], [-10., 60.], [8., 60.], [8., 20.], [57., 20.], [57., 37.5], [65., 37.5],
        [65., 57.5], [100., 57.5], [100., 0.]];
    let side = [[-10., 0.], [-10., 50.], [8., 50.], [8., 26.], [40., 26.], [40., 57.5], [75., 57.5],
        [75., 0.]];
    Ok(vec![
        turned([0., -40., -140.], [0., 1., 0.], &end)?,
        turned([0., 820., -140.], [0., -1., 0.], &end)?,
        turned([265., 200., -185.], [-1., 0., 0.], &side)?,
        turned([-265., 200., -185.], [1., 0., 0.], &side)?,
    ])
}

/// Every drilled hole: the top's tapped holes and dowel holes, the side pads', the foot's.
fn holes() -> Result<Vec<Brep>, String> {
    let mut out = Vec::new();
    let top = [[35., 20.], [110., 20.], [185., 20.], [35., 760.], [110., 760.], [230., 60.],
        [230., 135.], [230., 210.], [230., 285.], [230., 360.], [207., 435.], [169., 500.],
        [155., 560.], [155., 635.], [155., 710.]];
    for p in top {
        for x in [p[0], -p[0]] { out.push(drilled_hole([x, p[1], 0.], [0., 0., -1.], 5.05, 30.)?); }
    }
    for p in [[216., 25.], [-150., 755.]] {
        out.push(drilled_hole([p[0], p[1], 0.], [0., 0., -1.], 6., 25.)?);
    }
    let side = [[112., -185.], [288., -185.], [126.83, -145.], [126.83, -225.], [171.1, -117.],
        [171.1, -253.], [228.9, -117.], [228.9, -253.], [273.17, -145.], [273.17, -225.]];
    for p in side {
        out.push(drilled_hole([265., p[0], p[1]], [-1., 0., 0.], 4.19, 25.)?);
        out.push(drilled_hole([-265., p[0], p[1]], [1., 0., 0.], 4.19, 25.)?);
    }
    let foot = [[122., 128.], [122., 176.], [122., 224.], [122., 272.], [122., 320.],
        [122., 361.795], [25., 128.], [74., 128.], [25., 452.], [74.6423, 452.], [97.9523, 407.6]];
    for p in foot {
        for x in [p[0], -p[0]] {
            out.push(drilled_hole([x, p[1], -360.], [0., 0., 1.], 4.19, 25.)?);
        }
    }
    Ok(out)
}

/// The lugs' bolt holes, 11 through, spot-faced to 30 from below up to z = −41.
fn lug_holes() -> Result<Vec<Brep>, String> {
    let mut out = Vec::new();
    for l in lugs() {
        for h in l.holes {
            for x in [h[0], -h[0]] {
                out.push(turned([x, h[1], 50.], [0., 0., -1.], &[[0., 0.], [0., 11.], [91., 11.],
                    [91., 30.], [120., 30.], [120., 0.]])?);
            }
        }
    }
    Ok(out)
}

/// Says which feature an error came from.
fn at<T>(what: &str, r: Result<T, String>) -> Result<T, String> {
    r.map_err(|e| format!("{what}: {e}"))
}

/// The hollow body: the outer shell rounded and cut off at the top, less the cavity.
fn hollow() -> Result<Brep, String> {
    let outline = plan(&OUTLINE);
    let body = rounded_body(&outline, BOTTOM)?;
    let body = kept(&body, [0., 0., 0.], [0., 0., -1.], 0.)?;
    // the cavity's outline is the shell's moved in by the wall, measured square to the drafted wall
    let inset = WALL / DRAFT.to_radians().cos();
    let cavity = rounded_body(&offset(&outline, inset)?, BOTTOM + WALL)?;
    Ok(combined(&body, &cavity, Op::Cut, 0.)?)
}

/// `body` with the side pads stood on both sides, filled to 10 where they meet the wall.
fn side_padded(mut body: Brep) -> Result<Brep, String> {
    let pad = side_pad()?;
    for pad in [pad.reflected(&mirror())?, pad] {
        body = combined(&body, &pad, Op::Union, 0.)?;
    }
    let tol = tolerance(body.size());
    for x in [1., -1.] {
        // a point on the edge between the pad's lower flank and the wall
        let fill = roll(&named(body.clone()), [x * 245.79, 285.56, -120.65], LUG_ROUND, tol)?;
        body = combined(&body, &fill.piece, Op::Union, 0.)?;
    }
    Ok(body)
}

/// `body` with the end pads stood on both ends: cones of radius 100 at the pads' faces, y = −40
/// and 820, about the line x = 0, z = −140, growing 3° as they run 60 into the walls, filled to 10
/// where they meet them.
fn end_padded(mut body: Brep) -> Result<Brep, String> {
    let grow = 100. + 60. * FEATURE_DRAFT.to_radians().tan();
    for (face, a, edge) in [(-40., 1., 2.36), (820., -1., 777.64)] {
        let pad = turned([0., face, -140.], [0., a, 0.], &[[0., 0.], [0., 100.], [60., grow],
            [60., 0.]])?;
        body = combined(&body, &pad, Op::Union, 0.)?;
        let tol = tolerance(body.size());
        // a point on the edge between the cone and the wall
        let fill = roll(&named(body.clone()), [72.28, edge, -67.72], LUG_ROUND, tol)?;
        body = combined(&body, &fill.piece, Op::Union, 0.)?;
    }
    Ok(body)
}

/// `body` less each tool in turn.
fn cut_all(mut body: Brep, tools: Vec<Brep>) -> Result<Brep, String> {
    for tool in tools {
        body = combined(&body, &tool, Op::Cut, 0.)?;
    }
    Ok(body)
}

pub fn build() -> Result<Brep, String> {
    let mut body = at("the hollow body", hollow())?;
    for (k, l) in lugs().iter().enumerate() {
        body = at(&format!("lug {k}"), lugged(body, l))?;
    }
    body = at("the side pads", side_padded(body))?;
    body = at("the end pads", end_padded(body))?;
    body = at("the foot", footed(body))?;
    let tools = at("the foot's cuts", (|| Ok(vec![recess()?, slot()?, groove()?]))())?;
    body = at("the foot's cuts", cut_all(body, tools))?;
    let tools = at("the bores", (|| Ok(bores()?.into_iter().chain(lug_holes()?).collect()))())?;
    body = at("the bores", cut_all(body, tools))?;
    body = at("the drilled holes", holes().and_then(|h| cut_all(body, h)))?;
    Ok(body)
}
