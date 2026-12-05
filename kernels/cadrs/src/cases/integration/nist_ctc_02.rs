//! NIST's Complex Test Case 2, a cast housing, built feature by feature from numbers read off the
//! reference (none at run time).
//!
//! * **The shell**: its plan at z = 0 (a wide hexagon run on into a narrow rectangle) extruded
//!   down to the floor at z = −330, its walls leaning 2° in as they go down (cadrs's Draft), every
//!   edge but the top's rounded to 25 in one Fillet, the two inside corners with the rest.
//! * **The cavity**: the same on the plan moved in by the wall of 40 (40 / cos 2° in plan), its
//!   floor at z = −290, cut away.
//! * **The foot** under the floor: a hexagon at z = −360, its walls leaning 3° out as they rise,
//!   its root filled to 10 against the floor, the fills mitred at its corners. In its face a
//!   recess (round a hexagon of circles of 8, drafted 3°, up to z = −330), the rim of its ceiling
//!   rounded to 8 eased through its tighter corners (a variable Fillet); a slot through into the
//!   cavity; and a groove 8 wide and 8 deep round the recess.
//! * **The end pads**: a circle of 200 on the faces y = −40 and 820, run 60 into the walls
//!   growing 3° (the kernel's cone), their roots filled to 10. **The side pads**: an ellipse 240
//!   by 180 on the faces x = ±265, run 35 into the walls growing 3° (Draft), filled to 10.
//! * **The lugs**, two each side: drafted 3° from their top at z = 40, their side walls splayed
//!   10° in plan, their floor rising 5° outward to z = −40 at their rim, the wide one notched;
//!   every edge rounded to 10 in one Fillet, stood back above the body's top, their roots
//!   filled to 10 against the wall and to 6 under the step at their back.
//! * **The bores** through the pads (their meridians revolved), the lugs' spot-faced bolt holes
//!   and **the drilled holes**, each with its 118° point.
//!
//! Every feature of the part is built, but not every blend as the part has it: the part's are
//! B-spline surfaces whose shape is not stated by any dimension (where an inside corner's fill
//! runs into the floor's round, where the recess's round is eased through its corners, the side
//! pad's drafted flank), and here they are the ones cadrs's Fillet and Draft make. The recess's
//! round is taken as 8 at the middle of each side falling linearly to the corner's own radius at
//! its ends. So the solid is near the part and not the part.
//!
//! A workaround: the foot's root fills meet mitred at the foot's sharp corners, which cadrs's
//! Fillet does not make (it rolls round such a corner), so the foot is what six slabs have in
//! common, each wall's section drawn with its fill and extruded along the wall.
use crate::bench::{block, common, cone, cut, cut_each, cylinder, extrude, mirrored, p3, union, v3, P3, V3};
use crate::shared::draft::{drafted, is_side};
use crate::shared::fillet::{fillet, fillet_variable};
use crate::shared::integration::Path;
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, CurveKind, DefaultKernel, FilletLaw, Kernel, Loop, Pick, Plane, Profile, SurfaceKind};

const X: V3 = V3::new(1.0, 0.0, 0.0);
const Y: V3 = V3::new(0.0, 1.0, 0.0);
const Z: V3 = V3::new(0.0, 0.0, 1.0);

/// The shell's draft in degrees, its wall, its floor and the round of its edges.
const DRAFT: f64 = 2.0;
const WALL: f64 = 40.0;
const BOTTOM: f64 = -330.0;
const ROUND: f64 = 25.0;
/// The shell's plan at z = 0, anticlockwise from above.
const PLAN: [(f64, f64); 8] = [
    (-250.0, 0.0), (250.0, 0.0), (250.0, 400.0), (175.0, 530.0),
    (175.0, 780.0), (-175.0, 780.0), (-175.0, 530.0), (-250.0, 400.0),
];

/// Says which feature the kernel declined.
fn at<T>(what: &str, r: Result<T, Refusal>) -> Result<T, Refusal> {
    r.map_err(|e| Refusal::from(format!("{what}: {e}")))
}

/// The polygon `points` (anticlockwise) with every side moved `d` in.
fn inset(points: &[(f64, f64)], d: f64) -> Vec<(f64, f64)> {
    let n = points.len();
    // each side as a point on it, moved in, and its direction
    let side = |k: usize| {
        let (a, b) = (points[k % n], points[(k + 1) % n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy);
        ((a.0 - d * dy / l, a.1 + d * dx / l), (dx / l, dy / l))
    };
    (0..n)
        .map(|k| {
            // where the side before corner k meets the side after it
            let ((p, u), (q, v)) = (side(k + n - 1), side(k));
            let t = ((q.0 - p.0) * v.1 - (q.1 - p.1) * v.0) / (u.0 * v.1 - u.1 * v.0);
            (p.0 + t * u.0, p.1 + t * u.1)
        })
        .collect()
}

/// The prism on `plan` from z = 0 down to `floor`, its walls leaning 2° in as they go down
/// (cadrs's Draft about the top), every edge but the top's rounded to 25 in one Fillet.
fn tub(k: &mut DefaultKernel, plan: &[(f64, f64)], floor: f64) -> Result<BodyId, Refusal> {
    let corners: Vec<[f64; 2]> = plan.iter().map(|q| [q.0, q.1]).collect();
    let prism = extrude(k, &Profile::of(Plane::xy(0.0), vec![Loop::polygon(&corners)]), floor)?;
    let sides = k.faces_where(prism, &is_side)?;
    let leaning = at("the draft", drafted(k, prism, sides, DRAFT, -Z, p3(0.0, 0.0, 0.0)))?;
    let top = |p: &P3| p.z.abs() < 1e-7;
    let edges = k.edges_where(leaning, &|e| !(top(&e.start) && top(&e.mid) && top(&e.end)))?;
    at("the rounds of 25", fillet(k, leaning, &edges, ROUND))
}

/// The draft of the foot and of the recess in it, in degrees.
const FEATURE_DRAFT: f64 = 3.0;
/// The foot's outline at z = −360, anticlockwise from above, and the round of its root.
const FOOT: [(f64, f64); 6] =
    [(-135.0, 115.0), (135.0, 115.0), (135.0, 365.0), (82.5, 465.0), (-82.5, 465.0), (-135.0, 365.0)];
const FOOT_FACE: f64 = -360.0;
const FOOT_ROOT: f64 = 10.0;
/// The round of the pads' roots against the walls.
const PAD_ROOT: f64 = 10.0;
/// The recess in the foot's face: the centres its outline at z = −360 runs round at a radius of
/// 8, and the round of its ceiling's rim.
const RECESS: [(f64, f64); 6] =
    [(82.0, 168.0), (82.0, 351.9332), (50.4649, 412.0), (-50.4649, 412.0), (-82.0, 351.9332), (-82.0, 168.0)];
const RECESS_CORNER: f64 = 8.0;
const RECESS_ROUND: f64 = 8.0;

/// The foot under the floor, z = −360 to −330, its walls leaning 3° out as they rise, its root
/// filled to 10 against the floor, the fills mitred at the foot's corners: what six slabs have
/// in common, one to a wall, each the wall's section (the face, the leaning wall, the root's
/// arc up to the floor) extruded along the wall.
fn foot(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let (s, c) = FEATURE_DRAFT.to_radians().sin_cos();
    let rise = BOTTOM - FOOT_FACE;
    // in a wall's section (out from its foot, up from the face): the root's centre, and where
    // its arc leaves the wall
    let centre = ((FOOT_ROOT + (rise - FOOT_ROOT) * s) / c, rise - FOOT_ROOT);
    let leaves = (centre.0 - FOOT_ROOT * c, centre.1 + FOOT_ROOT * s);
    let n = FOOT.len();
    let mut foot = None;
    for i in 0..n {
        let (a, b) = (FOOT[i], FOOT[(i + 1) % n]);
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        let (along, out) = (v3((b.0 - a.0) / l, (b.1 - a.1) / l, 0.0), v3((b.1 - a.1) / l, -(b.0 - a.0) / l, 0.0));
        let slab = Path::new(p3(a.0, a.1, FOOT_FACE) - along * 300.0, out, Z, (-400.0, 0.0))
            .line((0.0, 0.0))
            .line(leaves)
            .arc(centre, (centre.0, rise))
            .line((centre.0, rise + 10.0))
            .line((-400.0, rise + 10.0))
            .extruded(k, along, 600.0 + l)?;
        foot = Some(match foot {
            None => slab,
            Some(f) => common(k, f, slab)?,
        });
    }
    foot.ok_or_else(|| Refusal::from("no foot"))
}

/// The outline a convex polygon of `centres` (anticlockwise) grows to at distance `r`, its
/// corners rounded, on the plane z = `h`.
fn grown(h: f64, centres: &[(f64, f64)], r: f64) -> Path {
    let n = centres.len();
    let out = |k: usize| {
        let (a, b) = (centres[k % n], centres[(k + 1) % n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy);
        (dy / l, -dx / l)
    };
    let off = |c: (f64, f64), d: (f64, f64)| (c.0 + r * d.0, c.1 + r * d.1);
    let mut path = Path::new(p3(0.0, 0.0, h), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), off(centres[0], out(0)));
    for k in 0..n {
        let b = centres[(k + 1) % n];
        path = path.line(off(b, out(k))).arc(b, off(b, out(k + 1)));
    }
    path
}

/// The lugs' top, the height their floor stands at at their rim, its rise outward in degrees,
/// the splay of their side walls in plan in degrees, the round of their edges and of their roots
/// against the body, and the round under the step at their back.
const LUG_TOP: f64 = 40.0;
const LUG_FLOOR: f64 = -40.0;
const FLOOR_RISE: f64 = 5.0;
const SIDE_SPLAY: f64 = 10.0;
const LUG_ROUND: f64 = 10.0;
const STEP_ROUND: f64 = 6.0;

/// A lug on the +x side: `outline` at its top, z = 40 (anticlockwise from above), its sides
/// leaning 3° in as they go down (cadrs's Draft about the top), cut by its floor (rising 5°
/// outward to z = −40 at x = `rim`), every edge rounded to 10 in one Fillet, cut off at z = 40
/// and stood back to x = `step` above the body's top.
fn lug(k: &mut DefaultKernel, outline: &[(f64, f64)], rim: f64, step: f64) -> Result<BodyId, Refusal> {
    let corners: Vec<[f64; 2]> = outline.iter().map(|q| [q.0, q.1]).collect();
    let above = LUG_TOP + 15.0;
    let prism = extrude(k, &Profile::of(Plane::xy(above), vec![Loop::polygon(&corners)]), -200.0)?;
    let sides = k.faces_where(prism, &is_side)?;
    let leaning = at("the draft", drafted(k, prism, sides, FEATURE_DRAFT, -Z, p3(0.0, 0.0, LUG_TOP)))?;
    let floor = |x: f64| LUG_FLOOR - (rim - x) * FLOOR_RISE.to_radians().tan();
    let under = Path::new(p3(0.0, -100.0, 0.0), X, Z, (100.0, floor(100.0)))
        .line((450.0, floor(450.0)))
        .line((450.0, -300.0))
        .line((100.0, -300.0))
        .extruded(k, Y, 1000.0)?;
    let floored = at("the floor", cut(k, leaning, under))?;
    let top = |p: &P3| (p.z - above).abs() < 1e-7;
    let edges = k.edges_where(floored, &|e| !(top(&e.start) && top(&e.mid) && top(&e.end)))?;
    let round = at("the rounds of 10", fillet(k, floored, &edges, LUG_ROUND))?;
    let over = block(k, p3(0.0, -100.0, LUG_TOP), p3(500.0, 900.0, above + 10.0))?;
    let back = block(k, p3(0.0, -100.0, 0.0), p3(step, 900.0, above + 10.0))?;
    cut_each(k, round, &[over, back])
}

/// The solid turned about the line through `o` along the unit vector `a` from its meridian,
/// given as (distance along the axis, radius) pairs.
fn turned(k: &mut DefaultKernel, o: P3, a: V3, meridian: &[(f64, f64)]) -> Result<BodyId, Refusal> {
    let side = if a.z.abs() > 0.9 { X } else { Z };
    let mut path = Path::new(o, a, side, meridian[0]);
    for &to in &meridian[1..] {
        path = path.line(to);
    }
    path.turned(k, Axis::new(o, a))
}

/// A hole drilled `depth` deep at `o` along `a` (into the part) with a drill of radius `r`, its
/// point of 118°, the drill started 5 before `o`.
fn drilled(k: &mut DefaultKernel, o: P3, a: V3, r: f64, depth: f64) -> Result<BodyId, Refusal> {
    let tip = depth + r / 59f64.to_radians().tan();
    turned(k, o, a, &[(-5.0, 0.0), (-5.0, r), (depth, r), (tip, 0.0)])
}

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    // The hollow body: the outer shell less the cavity, its plan the shell's moved in by the
    // wall, measured square to the leaning wall.
    let shell = at("the shell", tub(k, &PLAN, BOTTOM))?;
    let cavity = at("the cavity", tub(k, &inset(&PLAN, WALL / DRAFT.to_radians().cos()), BOTTOM + WALL))?;
    let body = at("the cavity", cut(k, shell, cavity))?;
    let foot = at("the foot", foot(k))?;
    let body = at("the foot", union(k, body, foot))?;

    // The recess in the foot's face: its outline round circles of 8 at z = −360, its walls
    // leaning 3° in as they rise (cadrs's Draft about the face) to its ceiling at z = −330.
    let recess = grown(FOOT_FACE - 10.0, &RECESS, RECESS_CORNER).extruded(k, Z, 10.0 + BOTTOM - FOOT_FACE)?;
    let sides = k.faces_where(recess, &is_side)?;
    let recess = at("the recess's draft", drafted(k, recess, sides, FEATURE_DRAFT, Z, p3(0.0, 0.0, FOOT_FACE)))?;
    let body = at("the recess", cut(k, body, recess))?;
    let rim = |p: &P3| (p.z - BOTTOM).abs() < 1e-7 && p.x.abs() < 95.0 && p.y > 155.0 && p.y < 425.0;
    let edges = k.edges_where(body, &|e| rim(&e.start) && rim(&e.mid) && rim(&e.end))?;
    // Its ceiling's rim is rounded to 8, wider than its corners there (their radius of 8 at the
    // face less 30 tan 3°), so the round is eased through them: 8 at the middle of each side,
    // falling to the corner's own radius at each end of it, and that all round each corner.
    let corner = RECESS_CORNER - (BOTTOM - FOOT_FACE) * FEATURE_DRAFT.to_radians().tan();
    let all = k.edges(body)?;
    let laws: Vec<FilletLaw> = edges
        .into_iter()
        .map(|edge| {
            let straight = all.iter().any(|e| e.id == edge && e.curve == CurveKind::Line);
            let radii = if straight {
                vec![(0.0, corner), (0.5, RECESS_ROUND), (1.0, corner)]
            } else {
                vec![(0.0, corner), (1.0, corner)]
            };
            FilletLaw { edge, radii }
        })
        .collect();
    let body = at("the recess's ceiling round, 8 eased through its tighter corners", fillet_variable(k, body, &laws))?;

    // The slot through the recess's ceiling into the cavity (the rectangle x ±35, y 196 to 376
    // with its corners rounded to 15, and the circle of 120 about (0, 286)), and the groove 8
    // wide and 8 deep in the foot's face round the recess.
    let slot = grown(-340.0, &[(20.0, 211.0), (20.0, 361.0), (-20.0, 361.0), (-20.0, 211.0)], 15.0).extruded(k, Z, 60.0)?;
    let round = cylinder(k, p3(0.0, 286.0, -340.0), Z, 60.0, 60.0)?;
    let ring = [(91.0, 159.0), (91.0, 354.1521), (55.9048, 421.0), (-55.9048, 421.0), (-91.0, 354.1521), (-91.0, 159.0)];
    let (plane, outer) = grown(-365.0, &ring, 18.0).closed();
    let (_, inner) = grown(-365.0, &ring, 10.0).closed();
    let groove = extrude(k, &Profile::with_holes(plane, outer, vec![inner]), 13.0)?;
    let body = at("the slot and the groove", cut_each(k, body, &[slot, round, groove]))?;

    // The end pads: a circle of 200 on the faces y = −40 and 820 about the line x = 0, z = −140,
    // run 60 into the walls growing 3° (the kernel's cone), filled to 10 against the walls.
    let grow = FEATURE_DRAFT.to_radians().tan();
    let mut body = body;
    for (face, into, edge) in [(-40.0, Y, 2.36), (820.0, -Y, 777.64)] {
        let pad = cone(k, p3(0.0, face, -140.0), into, 100.0, 100.0 + 60.0 * grow, 60.0)?;
        body = at("an end pad", union(k, body, pad))?;
        let root = k.edge_at(body, p3(72.28, edge, -67.72))?;
        body = at("an end pad's root", fillet(k, body, &[root], PAD_ROOT))?;
    }
    // The side pads: an ellipse 240 by 180 about (±265, 200, −185) on the plane x = ±265, run
    // 35 back into the wall growing 3° all round (cadrs's Draft about the pad's face), filled
    // to 10 against the wall.
    for sx in [1.0, -1.0] {
        let face = Plane::new(p3(sx * 265.0, 200.0, -185.0), Y, X * sx);
        let pad = extrude(k, &Profile::of(face, vec![Loop::ellipse([0.0, 0.0], 120.0, 90.0)]), -35.0)?;
        let flank = k.faces_where(pad, &|f| f.kind != SurfaceKind::Plane)?;
        let pad = at("a side pad's draft", drafted(k, pad, flank, FEATURE_DRAFT, X * sx, p3(sx * 265.0, 200.0, -185.0)))?;
        body = at("a side pad", union(k, body, pad))?;
        let root = k.edge_at(body, p3(sx * 245.79, 285.56, -120.65))?;
        body = at("a side pad's root", fillet(k, body, &[root], PAD_ROOT))?;
    }

    // The lugs, two each side: stood on the wall, their roots against it filled to 10 (one
    // Fillet from the root under the floor, which runs on round the lug's rounds and up its
    // sides) and the step at their back, on the body's top, to 6.
    let splay = SIDE_SPLAY.to_radians().tan();
    let wide = [
        (225.0, 50.0 - 115.0 * splay), (340.0, 50.0), (340.0, 140.0), (305.0, 140.0 + 35.0 * splay),
        (305.0, 260.0 - 35.0 * splay), (340.0, 260.0), (340.0, 350.0), (225.0, 350.0 + 115.0 * splay),
    ];
    let narrow = [(150.0, 574.0 - 115.0 * splay), (265.0, 574.0), (265.0, 690.0), (150.0, 690.0 + 115.0 * splay)];
    for (outline, rim, step, wall, middle) in [(&wide[..], 340.0, 270.0, 250.0, 200.0), (&narrow[..], 265.0, 195.0, 175.0, 632.0)] {
        let right = at("a lug", lug(k, outline, rim, step))?;
        let left = mirrored(k, right, p3(0.0, 0.0, 0.0), X)?;
        // where the lug's floor meets the body's wall
        let floor = |x: f64| LUG_FLOOR - (rim - x) * FLOOR_RISE.to_radians().tan();
        let x = wall + floor(wall) * DRAFT.to_radians().tan();
        for (lug, sx) in [(right, 1.0), (left, -1.0)] {
            body = at("a lug", union(k, body, lug))?;
            let root = k.edge_at(body, p3(sx * x, middle, floor(x)))?;
            body = at("a lug's root", fillet(k, body, &[root], LUG_ROUND))?;
            let back = k.edge_at(body, p3(sx * step, middle, 0.0))?;
            body = at("a lug's step", fillet(k, body, &[back], STEP_ROUND))?;
        }
    }

    // The bores through the pads, stepped: each its meridian (how far in from the pad's face,
    // its radius) turned about the pad's axis.
    let end = [(-10.0, 0.0), (-10.0, 60.0), (8.0, 60.0), (8.0, 20.0), (57.0, 20.0), (57.0, 37.5), (65.0, 37.5), (65.0, 57.5), (100.0, 57.5), (100.0, 0.0)];
    let side = [(-10.0, 0.0), (-10.0, 50.0), (8.0, 50.0), (8.0, 26.0), (40.0, 26.0), (40.0, 57.5), (75.0, 57.5), (75.0, 0.0)];
    let mut cuts = vec![
        turned(k, p3(0.0, -40.0, -140.0), Y, &end)?,
        turned(k, p3(0.0, 820.0, -140.0), -Y, &end)?,
        turned(k, p3(265.0, 200.0, -185.0), -X, &side)?,
        turned(k, p3(-265.0, 200.0, -185.0), X, &side)?,
    ];
    // the lugs' bolt holes, 22 through, spot-faced to 60 from below up to z = −41
    for (x, y) in [(302.0, 97.0), (302.0, 302.0), (227.0, 635.0)] {
        for x in [x, -x] {
            let hole = [(0.0, 0.0), (0.0, 11.0), (91.0, 11.0), (91.0, 30.0), (120.0, 30.0), (120.0, 0.0)];
            cuts.push(turned(k, p3(x, y, 50.0), -Z, &hole)?);
        }
    }
    // Every drilled hole, each with its 118° point: the top's thirty tapped holes (10.1, 30
    // deep) and two dowel holes (12, 25 deep), ten in each side pad and twenty-two in the foot
    // (8.38, 25 deep).
    let top = [
        (35.0, 20.0), (110.0, 20.0), (185.0, 20.0), (35.0, 760.0), (110.0, 760.0), (230.0, 60.0), (230.0, 135.0),
        (230.0, 210.0), (230.0, 285.0), (230.0, 360.0), (207.0, 435.0), (169.0, 500.0), (155.0, 560.0),
        (155.0, 635.0), (155.0, 710.0),
    ];
    for (x, y) in top {
        for x in [x, -x] {
            cuts.push(drilled(k, p3(x, y, 0.0), -Z, 5.05, 30.0)?);
        }
    }
    for (x, y) in [(216.0, 25.0), (-150.0, 755.0)] {
        cuts.push(drilled(k, p3(x, y, 0.0), -Z, 6.0, 25.0)?);
    }
    let pad = [
        (112.0, -185.0), (288.0, -185.0), (126.83, -145.0), (126.83, -225.0), (171.1, -117.0), (171.1, -253.0),
        (228.9, -117.0), (228.9, -253.0), (273.17, -145.0), (273.17, -225.0),
    ];
    for (y, z) in pad {
        cuts.push(drilled(k, p3(265.0, y, z), -X, 4.19, 25.0)?);
        cuts.push(drilled(k, p3(-265.0, y, z), X, 4.19, 25.0)?);
    }
    let under = [
        (122.0, 128.0), (122.0, 176.0), (122.0, 224.0), (122.0, 272.0), (122.0, 320.0), (122.0, 361.795),
        (25.0, 128.0), (74.0, 128.0), (25.0, 452.0), (74.6423, 452.0), (97.9523, 407.6),
    ];
    for (x, y) in under {
        for x in [x, -x] {
            cuts.push(drilled(k, p3(x, y, FOOT_FACE), Z, 4.19, 25.0)?);
        }
    }
    at("the bores and the drilled holes", cut_each(k, body, &cuts))
}
