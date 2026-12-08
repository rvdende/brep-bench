//! NIST CTC-02, the cast housing of NIST's MBE PMI test parts, built feature by feature from the
//! numbers read off its STEP file (`nist_ctc_02_asme1_ap242-e2.stp`, millimetres; nothing is read
//! at run time), as a SolidCraft user models a casting: drafted extrusions, rounds and fills by
//! the kernel's fillet on the edges where features meet, and cuts.
//!
//! - **The shell**: its plan at z = 0 the union of a wide hexagon, (±250, 0), (±250, 400) and
//!   (±105.77, 650), and a narrow rectangle, x ±175, y 360 to 780 (their sides meeting at
//!   y = 530), extruded down to z = −330 with its walls drafted 2° in; every edge but the top's
//!   rounded to 25. The cavity is the same moved in by the wall of 40 (40 / cos 2° in plan),
//!   down to z = −290, rounded to 25 the same way, and cut away.
//! - **The lugs** (two each side, mirrored in x = 0): their outline at z = 40 extruded down with
//!   its walls drafted 3° in, their side walls splayed 10° in plan, cut by their floor rising 5°
//!   outward to z = −40 at their rim (x = 340 and 265), the wide one notched from x = 305 between
//!   y = 140 and 260; every edge but the top's rounded to 10; stood back above the body's top to
//!   x = 270 and 195; filled to 10 where they meet the wall, and to 6 under the step. Their bolt
//!   holes are 22 through, spot-faced to 60 from below up to z = −41.
//! - **The side pads**: an ellipse 240 by 180 about (±265, 200, −185), run 35 back into the wall
//!   growing 3° all round (each section the ellipse's parallel), filled to 10 against the wall,
//!   bored in steps, with ten holes (8.38, 25 deep) about it.
//! - **The end pads**: a circle of 200 about x = 0, z = −140 on the faces y = −40 and 820, run 60
//!   into the walls growing 3°, filled to 10, bored in steps.
//! - **The foot** under the floor: a hexagon (±135, 115), (±135, 365), (±82.5, 465) at z = −360,
//!   its walls leaning 3° out as they rise to the floor, filled to 10 against it. In its face a
//!   recess round a hexagon of circles of 8, drafted 3°, up to z = −330, its ceiling's edges
//!   rounded to 8; a slot through into the cavity (x ±35, y 196 to 376, its corners rounded to 15,
//!   with a circle of 120 about y = 286); and a groove 8 wide and 8 deep round the recess.
//! - **The drilled holes**: thirty in the top (10.1, 30 deep), two dowel holes (12, 25 deep),
//!   twenty in the side pads and twenty-two in the foot (8.38, 25 deep), each with its 118° point.
use crate::solids::*;
use solidcore_record::Seg2;
use solidcraft_kernel::{extrude_tapered, fillet, revolve, transform_matrix, union_all, DraftCorner};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// The shell's draft, wall, floor and round.
const DRAFT: f64 = 2.;
const WALL: f64 = 40.;
const BOTTOM: f64 = -330.;
const ROUND: f64 = 25.;
/// The shell's plan at z = 0, anticlockwise from above.
const OUTLINE: [[f64; 2]; 8] = [
    [-250., 0.], [250., 0.], [250., 400.], [175., 530.], [175., 780.], [-175., 780.], [-175., 530.],
    [-250., 400.],
];
/// The draft of the lugs, the pads, the foot and the recess.
const FEATURE_DRAFT: f64 = 3.;
/// The lugs' top, their floor's height at their rim and its rise outward, their sides' splay.
const LUG_TOP: f64 = 40.;
const LUG_FLOOR: f64 = -40.;
const FLOOR_RISE: f64 = 5.;
const SIDE_SPLAY: f64 = 10.;
/// The round of the lugs' and pads' edges and fills, and the fill under a lug's step.
const LUG_ROUND: f64 = 10.;
const STEP_ROUND: f64 = 6.;
/// The foot's outline at z = −360, anticlockwise from above.
const FOOT: [[f64; 2]; 6] = [[-135., 115.], [135., 115.], [135., 365.], [82.5, 465.], [-82.5, 465.], [-135., 365.]];

fn tan(deg: f64) -> f64 {
    deg.to_radians().tan()
}

fn failed(what: &str) -> KernelError {
    KernelError::Failed(what.into())
}

/// The plane z = `z`, its sketch the world's x and y.
fn level(z: f64) -> Plane {
    Plane { origin: v3(0., 0., z), x: Vec3::X, y: Vec3::Y }
}

/// The region inside the polygon through `pts`.
fn poly(pts: &[[f64; 2]]) -> Region2 {
    polygon(&pts.iter().map(|p| (p[0], p[1])).collect::<Vec<_>>())
}

/// `region` on `plane` extruded `length` along `sign` × its normal, its sides drafted `deg`
/// degrees (outward where positive).
fn drafted(plane: &Plane, region: &Region2, length: f64, sign: f64, deg: f64) -> R<Body> {
    extrude_tapered(plane, region, length, sign, deg.to_radians(), DraftCorner::default())
}

/// A point on each edge of `body` whose points all pass `keep`.
fn edges_where(body: &Body, keep: impl Fn(&[Vec3]) -> bool) -> Vec<Vec3> {
    body.edge_faces_and_points()
        .into_iter()
        .filter(|(_, pts)| !pts.is_empty() && keep(pts))
        .map(|(_, pts)| pts[pts.len() / 2])
        .collect()
}

/// `body` with the edges at `at` rounded (or filled) to `r`.
fn rounded(body: &Body, at: &[Vec3], r: f64) -> R<Body> {
    if at.is_empty() {
        return Err(failed("no edge to round"));
    }
    fillet(body, at, r)
}

/// The mirror image in the plane x = 0.
fn mirrored(body: &Body) -> R<Body> {
    transform_matrix(body, [[-1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]])
}

/// `body` and its mirror image united with `onto`.
fn both_sides(onto: &Body, body: &Body) -> R<Body> {
    union(&union(onto, body)?, &mirrored(body)?)
}

/// The polygon `pts` (anticlockwise) with each side moved in by `d`, its corners where the moved
/// sides meet (the sketch's offset).
fn inset(pts: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = pts.len();
    let normal = |k: usize| {
        let (a, b) = (pts[k], pts[(k + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        [dy / l, -dx / l]
    };
    (0..n)
        .map(|k| {
            let (m0, m1) = (normal((k + n - 1) % n), normal(k));
            let s = d / (1. + m0[0] * m1[0] + m0[1] * m1[1]);
            [pts[k][0] - s * (m0[0] + m1[0]), pts[k][1] - s * (m0[1] + m1[1])]
        })
        .collect()
}

/// The prism on `outline` from z = 0 down to `floor`, its walls drafted 2° in, every edge but
/// the top's rounded to 25.
fn shell_body(outline: &[[f64; 2]], floor: f64) -> R<Body> {
    let piece = drafted(&level(0.), &poly(outline), -floor, -1., -DRAFT)?;
    let edges = edges_where(&piece, |p| p.iter().any(|q| q.z < -1.));
    rounded(&piece, &edges, ROUND)
}

/// A lug: its outline at z = 40, the x of its rim, the x it stands back to above the body's
/// top, the wall it stands on (its x at z = 0) and its bolt holes.
struct Lug {
    outline: Vec<[f64; 2]>,
    rim: f64,
    step: f64,
    wall: f64,
    holes: Vec<[f64; 2]>,
}

fn lugs() -> Vec<Lug> {
    // the point at x on the side wall through (x0, y0) at the top, running up in y when `up`
    let w = |x0: f64, y0: f64, x: f64, up: bool| {
        let d = (x0 - x) * tan(SIDE_SPLAY);
        [x, if up { y0 + d } else { y0 - d }]
    };
    let wide = Lug {
        outline: vec![
            w(340., 50., 225., false), [340., 50.], [340., 140.], w(340., 140., 305., true),
            w(340., 260., 305., false), [340., 260.], [340., 350.], w(340., 350., 225., true),
        ],
        rim: 340.,
        step: 270.,
        wall: 250.,
        holes: vec![[302., 97.], [302., 302.]],
    };
    let narrow = Lug {
        outline: vec![w(265., 574., 150., false), [265., 574.], [265., 690.], w(265., 690., 150., true)],
        rim: 265.,
        step: 195.,
        wall: 175.,
        holes: vec![[227., 635.]],
    };
    vec![wide, narrow]
}

impl Lug {
    /// The lug on +x: drafted down from its top, cut by its floor, every edge but the top's
    /// rounded to 10, stood back above the body's top.
    fn solid(&self) -> R<Body> {
        let piece = drafted(&level(LUG_TOP), &poly(&self.outline), 100., -1., -FEATURE_DRAFT)?;
        // the floor's plane, rising outward to z = −40 at the rim; what is under it cut away
        let (s, c) = FLOOR_RISE.to_radians().sin_cos();
        let floor = Plane { origin: v3(self.rim, 0., LUG_FLOOR), x: v3(c, 0., s), y: Vec3::Y };
        let under = extrude(&floor, rect(-300., -1000., 100., 1000.), -200., 0.)?;
        let piece = cut(&piece, &under)?;
        let edges = edges_where(&piece, |p| p.iter().any(|q| q.z < LUG_TOP - 0.5));
        let piece = rounded(&piece, &edges, LUG_ROUND)?;
        cut(&piece, &block((0., -1000., 0.), (self.step, 1000., LUG_TOP + 1.))?)
    }

    /// `body` with the lug stood on it on both sides, filled to 10 against the wall and to 6
    /// under its step.
    fn on(&self, body: &Body) -> R<Body> {
        let body = both_sides(body, &self.solid()?)?;
        let ys = self.outline.iter().map(|p| p[1]);
        let (lo, hi) = (ys.clone().fold(f64::INFINITY, f64::min) - 3., ys.fold(f64::NEG_INFINITY, f64::max) + 3.);
        let t = tan(DRAFT);
        // the edges where the lug meets the wall, on either side
        let edges = edges_where(&body, |p| {
            p.iter().all(|q| (q.x.abs() - (self.wall + q.z * t)).abs() < 0.3 && q.y > lo && q.y < hi && q.z < 0.01 && q.z > -80.)
                && p.iter().any(|q| q.z < -1.)
        });
        let body = rounded(&body, &edges, LUG_ROUND)?;
        let middle = (lo + hi) / 2.;
        rounded(&body, &[v3(self.step, middle, 0.), v3(-self.step, middle, 0.)], STEP_ROUND)
    }
}

/// The solid turned about the line through `o` along the unit `a` from its meridian, given as
/// (distance along the axis, radius) pairs.
fn turned(o: Vec3, a: Vec3, meridian: &[(f64, f64)]) -> R<Body> {
    let e = if a.z.abs() > 0.9 { Vec3::X } else { Vec3::Z };
    let plane = Plane { origin: o, x: a, y: e };
    one(revolve(&plane, &[polygon(meridian)], Vec2::ZERO, Vec2::X, TAU)?)
}

/// A hole drilled `depth` deep at `o` along `a` with a drill of radius `r`, its point of 118°,
/// the drill started 5 before `o`.
fn drilled(o: Vec3, a: Vec3, r: f64, depth: f64) -> R<Body> {
    let tip = depth + r / 59f64.to_radians().tan();
    turned(o, a, &[(-5., 0.), (-5., r), (depth, r), (tip, 0.)])
}

/// The outline round the circles of radius `r` about `centres` (anticlockwise about a convex
/// polygon): each circle's arc joined to the next's by the line tangent to both.
fn round_polygon(centres: &[[f64; 2]], r: f64) -> Region2 {
    let n = centres.len();
    let normal = |k: usize| {
        let (a, b) = (centres[k], centres[(k + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        [dy / l, -dx / l]
    };
    let mut segs = Vec::new();
    for k in 0..n {
        let c = centres[k];
        let (nin, nout) = (normal((k + n - 1) % n), normal(k));
        let start = nin[1].atan2(nin[0]);
        let sweep = (nout[1].atan2(nout[0]) - start).rem_euclid(TAU);
        segs.push(Seg2::Arc { center: v2(c[0], c[1]), radius: r, start, sweep });
        let c1 = centres[(k + 1) % n];
        segs.push(Seg2::Line { a: v2(c[0] + r * nout[0], c[1] + r * nout[1]), b: v2(c1[0] + r * nout[0], c1[1] + r * nout[1]) });
    }
    Region2 { outer: Loop2 { segs }, holes: vec![] }
}

/// The ellipse with semi-axes `a` along sketch x and `b` along sketch y about `c`: four exact
/// conic quarters.
fn ellipse(c: Vec2, a: f64, b: f64) -> Region2 {
    let at = |x: f64, y: f64| c + v2(x, y);
    let q = |p: Vec2, apex: Vec2, e: Vec2| Seg2::Conic { a: p, apex, b: e, w: FRAC_1_SQRT_2 };
    let segs = vec![
        q(at(a, 0.), at(a, b), at(0., b)),
        q(at(0., b), at(-a, b), at(-a, 0.)),
        q(at(-a, 0.), at(-a, -b), at(0., -b)),
        q(at(0., -b), at(a, -b), at(a, 0.)),
    ];
    Region2 { outer: Loop2 { segs }, holes: vec![] }
}

/// The hollow body: the outer shell less the cavity.
fn hollow() -> R<Body> {
    let body = shell_body(&OUTLINE, BOTTOM)?;
    let cavity = shell_body(&inset(&OUTLINE, WALL / DRAFT.to_radians().cos()), BOTTOM + WALL)?;
    cut(&body, &cavity)
}

/// `body` with the side pads stood on both sides, filled to 10 where they meet the wall.
fn side_padded(body: &Body) -> R<Body> {
    // on the plane x = 265 (sketch x along y, sketch y along z), run 35 back into the wall
    let face = Plane { origin: v3(265., 0., 0.), x: Vec3::Y, y: Vec3::Z };
    let pad = drafted(&face, &ellipse(v2(200., -185.), 120., 90.), 35., -1., FEATURE_DRAFT)?;
    let body = both_sides(body, &pad)?;
    let t = tan(DRAFT);
    let edges = edges_where(&body, |p| {
        p.iter().all(|q| (q.x.abs() - (250. + q.z * t)).abs() < 0.3 && (q.y - 200.).abs() < 135. && (q.z + 185.).abs() < 105.)
    });
    rounded(&body, &edges, LUG_ROUND)
}

/// `body` with the end pads stood on both ends, filled to 10 where they meet the walls.
fn end_padded(body: &Body) -> R<Body> {
    let t = tan(DRAFT);
    // on the face y = −40 (normal −y, so run along +y) and on y = 820 (normal +y), circles of
    // 100 about x = 0, z = −140, run 60 into the walls growing 3°
    let front = Plane { origin: v3(0., -40., 0.), x: Vec3::X, y: Vec3::Z };
    let back = Plane { origin: v3(0., 820., 0.), x: Vec3::X, y: v3(0., 0., -1.) };
    let mut body = body.clone();
    for (plane, c) in [(front, v2(0., -140.)), (back, v2(0., 140.))] {
        let pad = drafted(&plane, &disc((c.x, c.y), 100.), 60., -1., FEATURE_DRAFT)?;
        body = union(&body, &pad)?;
    }
    let edges = edges_where(&body, |p| {
        p.iter().all(|q| {
            let near = (q.y + q.z * t).abs() < 0.3 || (q.y - (780. + q.z * t)).abs() < 0.3;
            near && q.x.abs() < 115. && (q.z + 140.).abs() < 115.
        })
    });
    rounded(&body, &edges, LUG_ROUND)
}

/// `body` with the foot stood under it, its walls leaning 3° out as they rise, filled to 10
/// where they meet the body's floor.
fn footed(body: &Body) -> R<Body> {
    let foot = drafted(&level(-360.), &poly(&FOOT), 40., 1., FEATURE_DRAFT)?;
    let body = union(body, &foot)?;
    let edges = edges_where(&body, |p| {
        p.iter().all(|q| (q.z - BOTTOM).abs() < 0.3 && q.x.abs() < 140. && q.y > 110. && q.y < 470.)
    });
    rounded(&body, &edges, LUG_ROUND)
}

/// The recess in the foot: round circles of 8 at z = −360, its walls leaning 3° in as they rise
/// to its ceiling at z = −330, rounded to 8 there.
fn recess() -> R<Body> {
    let centres = [[82., 168.], [82., 351.9332], [50.4649, 412.], [-50.4649, 412.], [-82., 351.9332], [-82., 168.]];
    let outline = round_polygon(&centres, 8.);
    let up = drafted(&level(-360.), &outline, 30., 1., -FEATURE_DRAFT)?;
    let below = extrude(&level(-360.), outline, -5., 0.)?;
    let tool = union(&up, &below)?;
    let edges = edges_where(&tool, |p| p.iter().all(|q| (q.z + 330.).abs() < 0.01));
    rounded(&tool, &edges, 8.)
}

/// The slot through the recess's ceiling into the cavity.
fn slot() -> R<Body> {
    let rect = round_polygon(&[[20., 211.], [20., 361.], [-20., 361.], [-20., 211.]], 15.);
    union(&extrude(&level(-340.), rect, 0., 60.)?, &zcyl(0., 286., 60., -340., -280.)?)
}

/// The groove 8 wide and 8 deep in the foot's face round the recess.
fn groove() -> R<Body> {
    let centres = [[91., 159.], [91., 354.1521], [55.9048, 421.], [-55.9048, 421.], [-91., 354.1521], [-91., 159.]];
    let outer = extrude(&level(-365.), round_polygon(&centres, 18.), 0., 13.)?;
    cut(&outer, &extrude(&level(-365.), round_polygon(&centres, 10.), -1., 14.)?)
}

/// The bores through each pad, stepped (each meridian from its pad's face), and the lugs' bolt
/// holes.
fn bores() -> R<Vec<Body>> {
    let end = [(-10., 0.), (-10., 60.), (8., 60.), (8., 20.), (57., 20.), (57., 37.5), (65., 37.5), (65., 57.5), (100., 57.5), (100., 0.)];
    let side = [(-10., 0.), (-10., 50.), (8., 50.), (8., 26.), (40., 26.), (40., 57.5), (75., 57.5), (75., 0.)];
    let mut out = vec![
        turned(v3(0., -40., -140.), Vec3::Y, &end)?,
        turned(v3(0., 820., -140.), v3(0., -1., 0.), &end)?,
        turned(v3(265., 200., -185.), v3(-1., 0., 0.), &side)?,
        turned(v3(-265., 200., -185.), Vec3::X, &side)?,
    ];
    let bolt = [(0., 0.), (0., 11.), (91., 11.), (91., 30.), (120., 30.), (120., 0.)];
    for l in lugs() {
        for h in l.holes {
            for x in [h[0], -h[0]] {
                out.push(turned(v3(x, h[1], 50.), v3(0., 0., -1.), &bolt)?);
            }
        }
    }
    Ok(out)
}

/// Every drilled hole: the top's tapped and dowel holes, the side pads', the foot's.
fn holes() -> R<Vec<Body>> {
    let mut out = Vec::new();
    let down = v3(0., 0., -1.);
    let top = [
        [35., 20.], [110., 20.], [185., 20.], [35., 760.], [110., 760.], [230., 60.], [230., 135.], [230., 210.],
        [230., 285.], [230., 360.], [207., 435.], [169., 500.], [155., 560.], [155., 635.], [155., 710.],
    ];
    for p in top {
        for x in [p[0], -p[0]] {
            out.push(drilled(v3(x, p[1], 0.), down, 5.05, 30.)?);
        }
    }
    for p in [[216., 25.], [-150., 755.]] {
        out.push(drilled(v3(p[0], p[1], 0.), down, 6., 25.)?);
    }
    let side = [
        [112., -185.], [288., -185.], [126.83, -145.], [126.83, -225.], [171.1, -117.], [171.1, -253.], [228.9, -117.],
        [228.9, -253.], [273.17, -145.], [273.17, -225.],
    ];
    for p in side {
        out.push(drilled(v3(265., p[0], p[1]), v3(-1., 0., 0.), 4.19, 25.)?);
        out.push(drilled(v3(-265., p[0], p[1]), Vec3::X, 4.19, 25.)?);
    }
    let foot = [
        [122., 128.], [122., 176.], [122., 224.], [122., 272.], [122., 320.], [122., 361.795], [25., 128.], [74., 128.],
        [25., 452.], [74.6423, 452.], [97.9523, 407.6],
    ];
    for p in foot {
        for x in [p[0], -p[0]] {
            out.push(drilled(v3(x, p[1], -360.), Vec3::Z, 4.19, 25.)?);
        }
    }
    Ok(out)
}

/// Says which feature an error came from.
fn at<T>(what: &str, r: R<T>) -> R<T> {
    r.map_err(|e| KernelError::Failed(format!("{what}: {e}")))
}

/// `body` less every one of `tools`, cut at once.
fn cut_all(body: &Body, tools: &[Body]) -> R<Body> {
    cut(body, &union_all(&tools.iter().collect::<Vec<_>>())?)
}

pub fn build() -> R<Body> {
    let mut body = at("the hollow body", hollow())?;
    for (k, l) in lugs().iter().enumerate() {
        body = at(&format!("lug {k}"), l.on(&body))?;
    }
    body = at("the side pads", side_padded(&body))?;
    body = at("the end pads", end_padded(&body))?;
    body = at("the foot", footed(&body))?;
    let tools = at("the foot's cuts", (|| Ok(vec![recess()?, slot()?, groove()?]))())?;
    body = at("the foot's cuts", cut_all(&body, &tools))?;
    body = at("the bores", bores().and_then(|t| cut_all(&body, &t)))?;
    at("the drilled holes", holes().and_then(|t| cut_all(&body, &t)))
}
