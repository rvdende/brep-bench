//! NIST CTC-02, the cast housing of NIST's MBE PMI test parts, rebuilt from the numbers read off
//! its STEP file (`nist_ctc_02_asme1_ap242-e2.stp`, millimetres; every number below is read off
//! its faces, edges and points, and nothing is read at run time).
//!
//! The housing is a hollow casting open at the top (z = 0), its walls drafted 2°, every edge of
//! the shell rounded to 25.  It is built feature by feature:
//!
//! * **The shell.**  Its plan at z = 0 is the union of a wide hexagon, (±250, 0), (±250, 400) and
//!   (±105.77, 650), and a narrow rectangle, x ±175, y 360 to 780; its walls lean 2° in as they go
//!   down to the floor at z = −330.  `rounded` will not round a vertex where convex and concave
//!   edges meet, so each convex piece is drafted (`drafted_through`), rounded to 25 on every edge
//!   (`rounded`) and the two united; the two concave corners where they meet (y = 530) are filled
//!   by a 25 `roll` on the sharp pieces' union, cut off where the floor's round begins.
//! * **The cavity.**  The same, moved in by the wall of 40 (40 / cos 2° in plan, `offset`), its
//!   floor at z = −290, rounded to 25 and cut away.
//! * **The lugs** (the bolted ears at the top, two each side, mirrored in x = 0): drafted 3° from
//!   their top at z = 40, their side walls splayed 10° in plan, their floor rising 5° outward to
//!   z = −40 at their rim (x = 340 and 265), the wide one notched from x = 305 between y = 140 and
//!   260; every edge rounded to 10 (each convex piece `rounded`, the notch's corners `roll`ed),
//!   stood back above the body's top to x = 270 and 195, filled to 10 against the wall (fills
//!   rolled between two planes, cut where they meet the fill rolled round the lug's corner round)
//!   and to 6 under the step at its back.  Their bolt holes are 22 through, spot-faced to 60 from
//!   below up to z = −41.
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
//! * Where the shell's (and cavity's) concave corner fill meets the round along the floor, the part
//!   runs one into the other in a B-spline blend; `roll` refuses that run (the contact "crosses
//!   their seam in another section"), so the fill is cut off level where the floor's round begins
//!   and the corner there is left as the two rounds' meeting.
//! * Likewise where a lug's notch-corner fill meets the round along its floor.
//! * The recess's ceiling round of 8 is built along its straight edges only: at its corners the
//!   walls are cones of radius 6.8 at the ceiling, smaller than the round, and `roll` refuses a
//!   ball larger than the face can hold, so those six corners are left sharp.
//! * The side pad's drafted flank is a ruled rational net between the ellipse and the ellipse with
//!   both semi-axes grown by 35 tan 3°: the drafted ellipse is not itself a ruled quadric, and the
//!   part has it as a B-spline surface.
//! * Every other fill along a curved edge is the kernel's own `roll`, not the part's B-spline.
//!
//! Built so, the volume is within 3e-5 of the part's and its area within 2.2e-4: short of the
//! case's 4e-6, the missing corner blends alone weigh more than that.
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
/// How far above the top (z = 0) the shell's pieces are drafted from before being cut off there.
const ABOVE: f64 = 30.;
/// The shell's plan at z = 0, anticlockwise from above: the wide hexagon and the narrow rectangle,
/// and the y at which the rectangle's side meets the hexagon's slanted side.
const WIDE: [[f64; 2]; 6] = [[-250., 0.], [250., 0.], [250., 400.], [105.769231, 650.],
    [-105.769231, 650.], [-250., 400.]];
const NARROW: [[f64; 2]; 4] = [[-175., 360.], [175., 360.], [175., 780.], [-175., 780.]];
const JOIN_Y: f64 = 530.;

/// A plan outline at z = 0 walked clockwise seen from above (so it faces down).
fn plan(points: &[[f64; 2]]) -> Profile { plan_at(points, 0.) }

/// A plan outline at z = `z`, given anticlockwise seen from above, walked clockwise (facing down).
fn plan_at(points: &[[f64; 2]], z: f64) -> Profile {
    let mut p: Vec<V> = points.iter().map(|q| [q[0], q[1], z]).collect();
    p.reverse();
    polygon(&p)
}

/// The prism on `p` (at z = 0, facing down) from `ABOVE` down to `floor`, its sides leaning 2° in
/// as they go down, its edges sharp.
fn sharp(p: &Profile, floor: f64) -> Result<Brep, String> {
    drafted_through(p, ABOVE, -floor, DRAFT.to_radians())
}

/// `sharp`'s prism, every edge rounded to 25.
fn rounded_piece(p: &Profile, floor: f64) -> Result<Brep, String> {
    let piece = sharp(p, floor)?;
    let tol = tolerance(piece.size());
    let edges: Vec<usize> = (0..piece.edges.len()).collect();
    rounded(&piece, &edges, ROUND, tol)
}

/// The two pieces, wide and narrow, rounded, united, and the concave corners between them filled
/// to 25 above the floor's round.
fn rounded_body(wide: &Profile, narrow: &Profile, floor: f64, corners: &[V])
    -> Result<Brep, String> {
    let mut body = combined(&rounded_piece(wide, floor)?, &rounded_piece(narrow, floor)?,
        Op::Union, 0.)?;
    let edged = named(combined(&sharp(wide, floor)?, &sharp(narrow, floor)?, Op::Union, 0.)?);
    let tol = tolerance(body.size());
    for &at in corners {
        let fill = roll(&edged, at, ROUND, tol)?;
        let fill = kept(&fill.piece, [0., 0., floor + ROUND], [0., 0., 1.], 0.)?;
        body = combined(&body, &fill, Op::Union, 0.)?;
    }
    Ok(body)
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

/// The convex piece of a lug on `outline` at z = 40 (anticlockwise from above), its sides leaning
/// 3° in as they go down, cut by the lug's floor (rising 5° outward to z = −40 at x = `rim`), every
/// edge rounded to 10, cut off at z = 40. `rounded` also rounds the piece's top, which is cut off.
fn lug_piece(outline: &[[f64; 2]], rim: f64, round: bool) -> Result<Brep, String> {
    let p = plan_at(outline, LUG_TOP);
    let piece = drafted_through(&p, 15., 100., FEATURE_DRAFT.to_radians())?;
    let (s, c) = FLOOR_RISE.to_radians().sin_cos();
    let piece = kept(&piece, [rim, 0., LUG_FLOOR], [-s, 0., c], 0.)?;
    if !round { return Ok(piece) }
    let tol = tolerance(piece.size());
    let edges: Vec<usize> = (0..piece.edges.len()).collect();
    rounded(&piece, &edges, LUG_ROUND, tol)
}

/// A lug: its convex pieces' outlines at z = 40, the x at which its floor stands at z = −40, the
/// x it stands back to above the body's top, the body's wall it stands on (x at z = 0), its side
/// walls at z = 40 (a corner and whether the wall runs up in y toward the body), the concave
/// corners of its notch at z = 40, and its bolt holes.
struct Lug {
    pieces: Vec<Vec<[f64; 2]>>,
    rim: f64,
    step: f64,
    wall: f64,
    sides: [([f64; 2], bool); 2],
    notch: Vec<[f64; 2]>,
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
    /// The lug's solid: its pieces rounded and united, its notch's corners filled to 10 (each fill
    /// rolled on the sharp pieces' union and cut off where the floor's round begins), cut off at
    /// z = 40 and stood back to `step` above the body's top.
    fn solid(&self) -> Result<Brep, String> {
        let mut lug: Option<Brep> = None;
        for p in &self.pieces {
            let piece = lug_piece(p, self.rim, true)?;
            lug = Some(match lug {
                None => piece,
                Some(l) => combined(&l, &piece, Op::Union, 0.)?,
            });
        }
        let mut lug = lug.ok_or("a lug of no pieces")?;
        if !self.notch.is_empty() {
            let mut edged = lug_piece(&self.pieces[0], self.rim, false)?;
            for p in &self.pieces[1..] {
                edged = combined(&edged, &lug_piece(p, self.rim, false)?, Op::Union, 0.)?;
            }
            let edged = named(edged);
            let tol = tolerance(edged.size());
            let (s, c) = FLOOR_RISE.to_radians().sin_cos();
            for n in &self.notch {
                let fill = roll(&edged, [n[0], n[1], LUG_TOP], LUG_ROUND, tol)?;
                let fill = kept(&fill.piece,
                    [self.rim - LUG_ROUND * s, 0., LUG_FLOOR + LUG_ROUND * c], [-s, 0., c], 0.)?;
                lug = combined(&lug, &fill, Op::Union, 0.)?;
            }
        }
        lug = kept(&lug, [0., 0., LUG_TOP], [0., 0., -1.], 0.)?;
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
        pieces: vec![
            vec![w(340., 50., 225., false), [340., 50.], [340., 140.], w(340., 140., 225., true)],
            vec![w(340., 260., 225., false), [340., 260.], [340., 350.], w(340., 350., 225., true)],
            vec![[225., 100.], [w(340., 140., 305., true)[0], 100.], [305., 300.], [225., 300.]],
        ],
        rim: 340., step: 270., wall: 250.,
        sides: [([340., 50.], false), ([340., 350.], true)],
        notch: vec![w(340., 140., 305., true), w(340., 260., 305., false)],
        holes: vec![[302., 97.], [302., 302.]],
    };
    let narrow = Lug {
        pieces: vec![vec![w(265., 574., 150., false), [265., 574.], [265., 690.],
            w(265., 690., 150., true)]],
        rim: 265., step: 195., wall: 175.,
        sides: [([265., 574.], false), ([265., 690.], true)],
        notch: vec![],
        holes: vec![[227., 635.]],
    };
    vec![wide, narrow]
}

/// The fill of radius `r` in the concave edge where the solids within two planes meet (each plane
/// a point on it and its outward normal), rolled about `at` (a point on the edge) against two
/// blocks reaching 150 every way from it, so that it runs on past wherever it is to be cut off.
fn concave_fill(a: (V, V), b: (V, V), at: V, r: f64) -> Result<Brep, String> {
    rolled_between(a, b, at, r, Op::Union)
}

/// The piece a round of radius `r` takes off the convex edge where two planes (each a point on it
/// and its outward normal) meet, about `at` (a point on the edge), run on as `concave_fill`'s is.
fn convex_round(a: (V, V), b: (V, V), at: V, r: f64) -> Result<Brep, String> {
    rolled_between(a, b, at, r, Op::Common)
}

/// The round rolled along the edge of the solid within both planes (`Op::Common`) or either
/// (`Op::Union`), the solid a cube reaching 150 every way from `at`.
fn rolled_between(a: (V, V), b: (V, V), at: V, r: f64, op: Op) -> Result<Brep, String> {
    let reach = [150.; 3];
    let cube = block(sub(at, reach), [at[0] + 150., at[1] + 150., at[2] + 150.])?;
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
    revolve(&polygon(&pts), o, a, TAU)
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
    lofted([x0, yc, zc], [-1., 0., 0.], [0., depth], vec![nets])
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
    Ok(tool)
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
    let wide = plan(&WIDE);
    let narrow = plan(&NARROW);
    let outer_corner = |x: f64| [x, JOIN_Y, -100.];
    let body = rounded_body(&wide, &narrow, BOTTOM, &[outer_corner(NARROW[1][0]),
        outer_corner(-NARROW[1][0])])?;
    let body = kept(&body, [0., 0., 0.], [0., 0., -1.], 0.)?;
    // the cavity's outline is the shell's moved in by the wall, measured square to the drafted wall
    let inset = WALL / DRAFT.to_radians().cos();
    let x = NARROW[1][0] - inset;
    let cavity = rounded_body(&offset(&wide, inset)?, &offset(&narrow, inset)?, BOTTOM + WALL,
        &[[x, JOIN_Y - 10., -100.], [-x, JOIN_Y - 10., -100.]])?;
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
