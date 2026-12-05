//! NIST CTC-01, the MBE PMI project's Complex Test Case 1: a machined plate, rebuilt from the
//! numbers read off NIST's STEP file (every dimension below is the file's own; none is read at
//! run time).
//!
//! The plate, 50 thick from z = −50 to 0, is its outline in plan swept up: a dog-bone of two ends
//! 150 × 450 with their outer and inner corners rounded to 50, joined by a bridge 500 × 250 whose
//! waists are rounded to 25, the right end's back corner cut at 45° from (400, 175) to
//! (350, 225); in the bridge's front edge two V-notches (flanks at 60° to the edge, tips rounded
//! to 10 about centres 30 in, at x = ±110) and in its back edge two slot notches 85 wide and 25
//! deep, their floor's corners rounded to 10, about x = ±150. Through it, as loops of the same
//! profile, the four Ø25 bolt holes at (±160, ±45), the obround slot (radius 20 about (−325, 0)
//! and (−245, 0)) and the window (100 × 50 about (285, 0), its corners rounded to 10). Under each
//! end, where it overhangs the bridge, a lug 50 deep: the end's outline beyond y = ±125, swept from
//! z = −100 to the underside. Each lug's root, along its wall at y = ±125 and up its wall at
//! x = ±250, is rounded to 10, mitred at the lug's corner; the round is kept within the plate's
//! outline, so that the waist's wall, carried down past the underside, cuts it off where it runs
//! into the waist (as the reference has it, the waist's cylinder from z = −60). The Ø35 lug holes
//! at (±325, ±175) are cut through lug and plate. On top, the hexagonal boss, 100 across its flats
//! (at x = ±50) and 50 high, its top's six edges chamfered 5 × 5 (`fillet::flat_along`) and its
//! foot rounded to 5, mitred at its corners. Into the front face two side drills Ø20 at x = ±30,
//! z = −25, their full diameter 45 deep, ending in a 118° point.
//!
//! The boss stands where NIST's model has it: its corner on +y at y = 57.735 exactly, so that the
//! regular hexagon's centre is 2.7e-5 short of the origin in y (its other corners in the file lie
//! on the same hexagon so moved).
//!
//! Every feature is built, and exactly: the boss with its chamfer and round, and each lug's round
//! before its end is cut off, agree with their closed forms to the last digits. The reference's
//! own mitres and the lug rounds' ends are B-spline curves fitted to the exact ones, so it
//! measures about 1 mm³ more than the exact solid (0.2 more at the boss and at each lug, read by
//! the kernel; 0.65 more in all, read by the harness): 4e-8 of its volume.
//!
//! Built by a workaround: the rounds at the lugs' roots and the boss's foot are concave edges that
//! meet at a sharp convex corner (the lug's or the hexagon's upright edge left sharp), where the
//! round goes on round the corner mitred. `fillet::roll` rolls each edge's round only to the
//! edge's ends (rolled together they leave the mitre's wedges out), and `rounds::rounded` refuses
//! a corner whose three edges are not all rounded; so each round is its section (the corner's
//! square less the round's quarter disc) swept along the edges and mitred at the corners
//! (`sketch::mitred`), and joined.
use crate::sketch::{mitred, named, polygon};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, revolve, Profile, ProfileEdge};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::{tolerance, Frame, V};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{add, cross, scale, sub, unit};
use std::f64::consts::{FRAC_PI_2, PI, SQRT_2, TAU};

/// The plate's top and underside, and the lugs' feet.
const TOP: f64 = 0.;
const UNDER: f64 = -50.;
const FOOT: f64 = -100.;

/// The V-notches in the front edge (y = −125): their tips' centres, the tip's radius, how far in
/// from the edge the tip's centre stands, and the flanks' angle to the edge.
const V_AT: [f64; 2] = [-110., 110.];
const V_TIP: f64 = 10.;
const V_DEPTH: f64 = 30.;
const V_FLANK: f64 = PI / 3.;

/// The slot notches in the back edge (y = 125): their middles, half their width, their depth, and
/// the radius of their floor's corners.
const SLOT_AT: [f64; 2] = [150., -150.];
const SLOT_HALF: f64 = 42.5;
const SLOT_DEPTH: f64 = 25.;
const SLOT_CORNER: f64 = 10.;

/// The holes through the plate: the bolt holes (Ø25) and the lug holes (Ø35, through the lugs too).
const BOLT: [f64; 2] = [160., 45.];
const BOLT_R: f64 = 12.5;
const LUG_HOLE: [f64; 2] = [325., 175.];
const LUG_HOLE_R: f64 = 17.5;

/// The obround slot: its two ends' centres on y = 0 and its radius; the window: its corners and
/// the radius of its rounds.
const OBROUND: [f64; 2] = [-325., -245.];
const OBROUND_R: f64 = 20.;
const WINDOW: [[f64; 2]; 2] = [[235., -25.], [335., 25.]];
const WINDOW_R: f64 = 10.;

/// The lug roots' round.
const LUG_ROUND: f64 = 10.;

/// The hexagonal boss: across its flats (at x = ±50), where its corner on +y stands, its height,
/// its top's chamfer and its foot's round.
const HEX_FLATS: f64 = 100.;
const HEX_CORNER: f64 = 57.735;
const HEX_HEIGHT: f64 = 50.;
const HEX_CHAMFER: f64 = 5.;
const HEX_ROUND: f64 = 5.;

/// The side drills into the front face: their axes (x, z), radius, the depth they keep their full
/// diameter to from the front face, and their point's included angle.
const DRILL_X: [f64; 2] = [-30., 30.];
const DRILL_Z: f64 = -25.;
const DRILL_R: f64 = 10.;
const DRILL_DEPTH: f64 = 45.;
const DRILL_POINT: f64 = 118. * PI / 180.;
const FRONT: f64 = -125.;

/// A corner of an outline, and the centre of the arc on to the next corner where there is one.
type Corner = ([f64; 2], Option<[f64; 2]>);

/// The arc about `c` from `p` to `q` in the plane z = `z`, the shorter way round.
fn arc(c: [f64; 2], p: [f64; 2], q: [f64; 2], z: f64) -> ProfileEdge {
    let r = (p[0] - c[0]).hypot(p[1] - c[1]);
    let a = (p[1] - c[1]).atan2(p[0] - c[0]);
    let b = (q[1] - c[1]).atan2(q[0] - c[0]);
    let d = (b - a).rem_euclid(TAU);
    let span = if d <= PI { [a, a + d] } else { [b, b + TAU - d] };
    let frame = Frame::new([c[0], c[1], z], [0., 0., 1.], [1., 0., 0.]);
    ProfileEdge::Arc { frame, r, span: Some(span) }
}

/// The closed walk through `corners` in the plane z = `z`.
fn walk(corners: &[Corner], z: f64) -> Vec<ProfileEdge> {
    let n = corners.len();
    (0..n).map(|k| {
        let (p, c) = corners[k];
        let q = corners[(k + 1) % n].0;
        match c {
            None => ProfileEdge::Line { a: [p[0], p[1], z], b: [q[0], q[1], z] },
            Some(c) => arc(c, p, q, z),
        }
    }).collect()
}

/// The whole circle of radius `r` about `c` in the plane z = `z`.
fn circle(c: [f64; 2], r: f64, z: f64) -> Vec<ProfileEdge> {
    let frame = Frame::new([c[0], c[1], z], [0., 0., 1.], [1., 0., 0.]);
    vec![ProfileEdge::Arc { frame, r, span: None }]
}

/// A region in the plane z = 0, facing up.
fn region(loops: Vec<Vec<ProfileEdge>>) -> Profile {
    Profile { origin: [0., 0., 0.], normal: [0., 0., 1.], loops, names: Vec::new() }
}

/// The V-notch about x = `x` in the front edge, walked from left to right.
fn v_notch(x: f64) -> [Corner; 4] {
    let (tip, edge) = (FRONT + V_DEPTH, FRONT);
    let (s, c) = (V_FLANK - FRAC_PI_2).sin_cos();
    // the flanks touch the tip's circle at its points square to them, and run out to the edge
    let touch = [V_TIP * c, tip - V_TIP * s];
    let out = touch[0] + (touch[1] - edge) / V_FLANK.tan();
    [([x - out, edge], None), ([x - touch[0], touch[1]], Some([x, tip])),
     ([x + touch[0], touch[1]], None), ([x + out, edge], None)]
}

/// The slot notch about x = `x` in the back edge, walked from right to left.
fn slot_notch(x: f64) -> [Corner; 6] {
    let (edge, floor, r, h) = (-FRONT, -FRONT - SLOT_DEPTH, SLOT_CORNER, SLOT_HALF);
    [([x + h, edge], None), ([x + h, floor + r], Some([x + h - r, floor + r])),
     ([x + h - r, floor], None), ([x - h + r, floor], Some([x - h + r, floor + r])),
     ([x - h, floor + r], None), ([x - h, edge], None)]
}

/// The plate's outline, anticlockwise from its left end's left side.
fn outline() -> Vec<Corner> {
    let mut o: Vec<Corner> = vec![
        ([-400., 175.], None), ([-400., -175.], Some([-350., -175.])), ([-350., -225.], None),
        ([-300., -225.], Some([-300., -175.])), ([-250., -175.], None),
        ([-250., -150.], Some([-225., -150.])), ([-225., -125.], None)];
    o.extend(v_notch(V_AT[0]));
    o.extend(v_notch(V_AT[1]));
    o.extend([
        ([225., -125.], Some([225., -150.])), ([250., -150.], None),
        ([250., -175.], Some([300., -175.])), ([300., -225.], None),
        ([350., -225.], Some([350., -175.])), ([400., -175.], None),
        ([400., 175.], None), ([350., 225.], None),
        ([300., 225.], Some([300., 175.])), ([250., 175.], None),
        ([250., 150.], Some([225., 150.])), ([225., 125.], None)]);
    o.extend(slot_notch(SLOT_AT[0]));
    o.extend(slot_notch(SLOT_AT[1]));
    o.extend([
        ([-225., 125.], Some([-225., 150.])), ([-250., 150.], None),
        ([-250., 175.], Some([-300., 175.])), ([-300., 225.], None),
        ([-350., 225.], Some([-350., 175.]))]);
    o
}

/// The obround slot's loop.
fn obround() -> Vec<ProfileEdge> {
    let [a, b] = OBROUND;
    let r = OBROUND_R;
    let half = |x: f64, from: f64| ProfileEdge::Arc {
        frame: Frame::new([x, 0., 0.], [0., 0., 1.], [1., 0., 0.]), r,
        span: Some([from, from + PI]) };
    vec![ProfileEdge::Line { a: [a, -r, 0.], b: [b, -r, 0.] }, half(b, -FRAC_PI_2),
         ProfileEdge::Line { a: [b, r, 0.], b: [a, r, 0.] }, half(a, FRAC_PI_2)]
}

/// The window's loop.
fn window() -> Vec<ProfileEdge> {
    let ([x0, y0], [x1, y1], r) = (WINDOW[0], WINDOW[1], WINDOW_R);
    walk(&[([x0 + r, y0], None), ([x1 - r, y0], Some([x1 - r, y0 + r])), ([x1, y0 + r], None),
           ([x1, y1 - r], Some([x1 - r, y1 - r])), ([x1 - r, y1], None),
           ([x0 + r, y1], Some([x0 + r, y1 - r])), ([x0, y1 - r], None),
           ([x0, y0 + r], Some([x0 + r, y0 + r]))], 0.)
}

/// Each of the four places (±x, ±y).
fn four(p: [f64; 2]) -> [[f64; 2]; 4] {
    [[p[0], p[1]], [-p[0], p[1]], [-p[0], -p[1]], [p[0], -p[1]]]
}

/// The plate: its outline less the bolt holes, the obround and the window, swept from the underside
/// to the top.
fn plate() -> Result<Brep, String> {
    let mut loops = vec![walk(&outline(), 0.)];
    loops.extend(four(BOLT).map(|c| circle(c, BOLT_R, 0.)));
    loops.push(obround());
    loops.push(window());
    prism(&region(loops), UNDER, TOP).map_err(|e| format!("the plate: {e}"))
}

/// A lug's outline, the end's beyond the bridge: the back right one's with its corner chamfered,
/// or each other's the back right one's with its corner rounded, mirrored by `sx` and `sy`.
fn lug_outline(sx: f64, sy: f64) -> Vec<Corner> {
    if sx > 0. && sy > 0. {
        return vec![([250., 125.], None), ([400., 125.], None), ([400., 175.], None),
                    ([350., 225.], None), ([300., 225.], Some([300., 175.])), ([250., 175.], None)];
    }
    let m = |p: [f64; 2]| [sx * p[0], sy * p[1]];
    vec![(m([250., 125.]), None), (m([250., 175.]), Some(m([300., 175.]))),
         (m([300., 225.]), None), (m([350., 225.]), Some(m([350., 175.]))),
         (m([400., 175.]), None), (m([400., 125.]), None)]
}

/// The section of a concave round of radius `r` in the corner at `p` between a face along `out`
/// and a wall along `down`: the square of side `r` in the corner less the round's quarter disc.
fn round_section(p: V, out: V, down: V, r: f64) -> Profile {
    let normal = cross(down, out);
    let (a, b) = (add(p, scale(out, r)), add(p, scale(down, r)));
    let frame = Frame::new(add(a, scale(down, r)), normal, scale(down, -1.));
    Profile { origin: p, normal, names: Vec::new(), loops: vec![vec![
        ProfileEdge::Line { a: p, b: a },
        ProfileEdge::Arc { frame, r, span: Some([0., FRAC_PI_2]) },
        ProfileEdge::Line { a: b, b: p }]] }
}

/// The lug at (`sx`, `sy`) from its foot to the underside, and the round at its root: its section
/// swept along the lug's wall at y = ±125 from the end's side and up its wall at x = ±250 to where
/// the waist begins, mitred at the lug's corner, and kept within `outline` (the plate's outline
/// swept through the round's depth), which the waist's wall cuts it off by.
fn lug(sx: f64, sy: f64, outline: &Brep) -> Result<Brep, String> {
    let body = prism(&region(vec![walk(&lug_outline(sx, sy), 0.)]), FOOT, UNDER)?;
    let path = [[sx * 400., sy * 125., UNDER], [sx * 250., sy * 125., UNDER],
                [sx * 250., sy * 150., UNDER]];
    let section = round_section(path[0], [0., -sy, 0.], [0., 0., -1.], LUG_ROUND);
    let round = mitred(&section, &path, false, LUG_ROUND * SQRT_2)?;
    let round = combined(&round, outline, Op::Common, 0.)
        .map_err(|e| format!("its round cut off: {e}"))?;
    combined(&body, &round, Op::Union, 0.).map_err(|e| format!("its round joined: {e}"))
}

/// The hexagonal boss's corners on the plate's top, anticlockwise from the one on +y.
fn hex_corners() -> [V; 6] {
    let r = HEX_FLATS / 3f64.sqrt();
    let y = HEX_CORNER - r;
    let mut c = [[0.; 3]; 6];
    for (k, p) in c.iter_mut().enumerate() {
        let a = FRAC_PI_2 + k as f64 * PI / 3.;
        *p = [r * a.cos(), y + r * a.sin(), TOP];
    }
    c
}

/// The boss, its top's edges chamfered.
fn boss() -> Result<Brep, String> {
    let c = hex_corners();
    let mut hex = prism(&polygon(&c), TOP, TOP + HEX_HEIGHT)?;
    for k in 0..6 {
        let m = scale(add(c[k], c[(k + 1) % 6]), 0.5);
        let at = [m[0], m[1], TOP + HEX_HEIGHT];
        hex = named(hex);
        let flat = flat_along(&hex, at, [HEX_CHAMFER, HEX_CHAMFER], None, tolerance(hex.size()))
            .map_err(|e| format!("the boss's chamfer at {at:?}: {e}"))?;
        hex = combined(&hex, &flat, Op::Cut, 0.)?;
    }
    Ok(hex)
}

/// The round at the boss's foot, its section swept round the hexagon, mitred at its corners.
fn boss_round() -> Result<Brep, String> {
    let c = hex_corners();
    // the first side's outward normal: square to it, to the right of the anticlockwise walk
    let d = unit(sub(c[1], c[0]));
    let out = [d[1], -d[0], 0.];
    let section = round_section(c[0], out, [0., 0., 1.], HEX_ROUND);
    mitred(&section, &c, true, HEX_ROUND * SQRT_2)
}

/// A side drill about x = `x`: its full diameter to `DRILL_DEPTH` in from the front face, then its
/// point; begun outside the face.
fn drill(x: f64) -> Result<Brep, String> {
    let (start, full) = (FRONT - 5., FRONT + DRILL_DEPTH);
    let apex = full + DRILL_R / (DRILL_POINT / 2.).tan();
    let section = polygon(&[[x, start, DRILL_Z], [x + DRILL_R, start, DRILL_Z],
                            [x + DRILL_R, full, DRILL_Z], [x, apex, DRILL_Z]]);
    Ok(revolve(&section, [x, 0., DRILL_Z], [0., 1., 0.], TAU)?)
}

pub fn build() -> Result<Brep, String> {
    let mut part = plate()?;
    // the plate's outline through the depth of the lugs' rounds, which keeps them within it
    let depth = (UNDER - 2. * LUG_ROUND, UNDER + LUG_ROUND);
    let outline = prism(&region(vec![walk(&outline(), 0.)]), depth.0, depth.1)?;
    for (sx, sy) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
        let lug = lug(sx, sy, &outline).map_err(|e| format!("the lug at ({sx}, {sy}): {e}"))?;
        part = combined(&part, &lug, Op::Union, 0.)
            .map_err(|e| format!("the lug at ({sx}, {sy}) joined: {e}"))?;
    }
    let boss = combined(&boss()?, &boss_round()?, Op::Union, 0.)
        .map_err(|e| format!("the boss's round: {e}"))?;
    part = combined(&part, &boss, Op::Union, 0.).map_err(|e| format!("the boss joined: {e}"))?;
    for c in four(LUG_HOLE) {
        let hole = prism(&region(vec![circle(c, LUG_HOLE_R, 0.)]), FOOT - 1., TOP + 1.)?;
        part = combined(&part, &hole, Op::Cut, 0.)
            .map_err(|e| format!("the lug hole at {c:?}: {e}"))?;
    }
    for x in DRILL_X {
        part = combined(&part, &drill(x)?, Op::Cut, 0.)
            .map_err(|e| format!("the drill at x = {x}: {e}"))?;
    }
    Ok(part)
}
