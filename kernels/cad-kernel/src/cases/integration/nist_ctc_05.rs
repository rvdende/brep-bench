//! NIST CTC-05, re-modelled from the numbers its STEP file states (in inches, as written here, and
//! built in millimetres, each times 25.4).
//!
//! A turned body, its meridian turned once about z: the flange of radius 11 from z = 0 to 1, the
//! hub of radius 6 on it up to z = 5, its top edge chamfered 0.25, and the round of 0.25 at its
//! foot; the bore of radius 5 from below up to z = 4, its mouth chamfered 0.375; the flange's rim
//! cut flat at x = ±10.375. Across it along x the bar 5.5 wide, its crown the cylinder of radius 8
//! about y = 0, z = −5.75, milled flat at z = 2.15; the rounds of 0.25 at its walls' feet are drawn
//! in its section. Where the hub rises through the bar every edge is rounded to 0.25: into the
//! crown, a canal the kernel rolls (`fillet::roll`) round the whole meeting of the hub with the
//! crown's cylinder; into the flat, a torus; up each wall, a cylinder; and at each foot of a wall,
//! the ball touching the hub, the wall and the flange. Each round's piece is run on past the faces
//! it ends at and kept within the hub, the crown and the canal's piece, so that where a round goes
//! over a corner it leaves sharp (the crown's edge with a wall or with the flat) the two rounds
//! run on until they meet, as the reference's do. These four rounds are the file's rational
//! B-spline surfaces: the round between two cylinders square to each other, no surface in closed
//! form, which the kernel fits as its own.
//!
//! On the hub's top the block from z = 5 to 11: its front leaning back 12.5° through y = −3.33,
//! the wings 2 thick behind it out to x = ±3.5, between them the block out to x = ±2.5 and back to
//! the cylinder of radius 5 about x = 0, y = −2; its foot rounded to 0.25 all round, the rounds
//! meeting mitred where they turn a corner, as each side with the round of its foot run on (a
//! prism, or turned for the back) intersected with the others, the wings' and the middle's apart.
//! On it the shaft of radius 1.25 to z = 19, its foot rounded to 0.25 and its top chamfered 0.25.
//!
//! Cut from it: the ten holes of radius 0.375 on the circle of radius 8.75, counterbored 0.75 to
//! z = 0.5 (four of them at y = ±7.578 as the file rounds it); the slot 1.5 wide in each end of the
//! bar, its floor at z = 1.8, round about x = ±8, with holes of radius 0.15625 drilled to z = 0.6
//! at x = ±8 and ±9.25; three holes of radius 0.21095 drilled into each wing's end to x = ±2.3
//! along its middle; every drilled hole with a point of 118°; and the two glyphs engraved 0.08
//! deep in the side x = 2.5, the file's own lines and arcs. Everything the file holds is built.
//!
//! A workaround: the kernel rounds no chain of edges through corners it leaves sharp (`roll` cuts
//! each round off at the plane of the face its run ends at, where the reference runs the rounds
//! on until they meet), so every round but the canal is drawn into a section, and the rounds'
//! pieces are joined by hand: the ball corners, the pieces kept within the crowned hub, the
//! block's sides intersected. The round into the flat is turned through 80° about each end of
//! the bar, not once round: its Boolean with the canal's piece does not finish for a whole turn
//! (nor for 60° or 100°). The Booleans leave some faces split where their operands overlapped
//! (199 faces to the file's 156), the solid the same.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{block, disc, prism, revolve, Profile, ProfileEdge};
use cad_kernel::fillet::roll;
use cad_kernel::geom::{tolerance, Frame, V};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::cross;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The file's unit, the inch, in millimetres: every dimension below is in inches, as the file
/// states it.
const IN: f64 = 25.4;

const X: V = [1., 0., 0.];
const Y: V = [0., 1., 0.];
const Z: V = [0., 0., 1.];

/// The radius every round of the part is rounded to.
const ROUND: f64 = 0.25;

/// The flange: a disc of radius 11 from z = 0 to 1, its rim cut flat at x = ±10.375.
const FLANGE_RADIUS: f64 = 11.;
const FLANGE_TOP: f64 = 1.;
const FLAT_X: f64 = 10.375;
/// The hub: radius 6 from the flange to z = 5, its top edge chamfered 0.25 at 45°.
const HUB_RADIUS: f64 = 6.;
const HUB_TOP: f64 = 5.;
const HUB_CHAMFER: f64 = 0.25;
/// The bore from below: radius 5 up to z = 4, its mouth chamfered 0.375 at 45°.
const BORE_RADIUS: f64 = 5.;
const BORE_TOP: f64 = 4.;
const BORE_CHAMFER: f64 = 0.375;

/// The bar across the flange along x: 5.5 wide, its crown the cylinder of radius 8 about the line
/// y = 0, z = −5.75, milled flat at z = 2.15.
const BAR_HALF: f64 = 2.75;
const CROWN_RADIUS: f64 = 8.;
const CROWN_AXIS: f64 = -5.75;
const BAR_FLAT: f64 = 2.15;
/// How far either way from x = 0 the bar and the crown are drawn before the flats cut them.
const BAR_REACH: f64 = 10.6;

/// The block on the hub, up to z = 11: its front leaning back 12.5° from upright through
/// y = −3.33 at the hub's top; the wings behind it, 2 thick square to it, out to x = ±3.5; the
/// middle out to x = ±2.5, its back the cylinder of radius 5 about x = 0, y = −2.
const BLOCK_TOP: f64 = 11.;
const LEAN: f64 = 12.5;
const FRONT_Y: f64 = -3.33;
const WING: f64 = 2.;
const WING_X: f64 = 3.5;
const MIDDLE_X: f64 = 2.5;
const BACK_Y: f64 = -2.;
const BACK_RADIUS: f64 = 5.;
/// Where the block's sections start, inside the hub, and how far up they run before the block's
/// top cuts them.
const BLOCK_FOOT: f64 = 4.5;
const BLOCK_REACH: f64 = 11.5;

/// The shaft on the block: radius 1.25 up to z = 19, its top chamfered 0.25.
const SHAFT_RADIUS: f64 = 1.25;
const SHAFT_TOP: f64 = 19.;
const SHAFT_CHAMFER: f64 = 0.25;

/// A drill's point: 118° included.
const POINT: f64 = 59.;

/// The flange's ten holes, on the circle of radius 8.75 every 30° but where the bar crosses it:
/// radius 0.375 through, counterbored radius 0.75 from the top down to z = 0.5. Their centres as
/// the file has them, those 60° from the bar placed by y = ±7.578, rounded.
const HOLES: [[f64; 2]; 10] = [
    [7.577722283, 4.375], [4.374518945, 7.578], [0., 8.75], [-4.374518945, 7.578],
    [-7.577722283, 4.375], [-7.577722283, -4.375], [-4.374518945, -7.578], [0., -8.75],
    [4.374518945, -7.578], [7.577722283, -4.375]];
const HOLE_RADIUS: f64 = 0.375;
const COUNTERBORE_RADIUS: f64 = 0.75;
const COUNTERBORE_FLOOR: f64 = 0.5;

/// The slot milled into each end of the bar: 1.5 wide, its round end about x = ±8, its floor at
/// z = 1.8; and in its floor the holes drilled radius 0.15625 to z = 0.6, at x = ±8 and ±9.25.
const SLOT_HALF: f64 = 0.75;
const SLOT_END: f64 = 8.;
const SLOT_FLOOR: f64 = 1.8;
const SLOT_HOLES: [f64; 2] = [8., 9.25];
const SLOT_HOLE_RADIUS: f64 = 0.15625;
const SLOT_HOLE_DEPTH: f64 = 0.6;

/// The holes drilled into each wing's end x = ±3.5 to x = ±2.3, radius 0.21095: their axes' (y, z),
/// up the wing's middle.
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

/// One step of a section in its plane's own coordinates (inches): a line, or an arc about a centre
/// of a radius, counter-clockwise from one angle to another.
enum Step {
    Line([f64; 2], [f64; 2]),
    Arc([f64; 2], f64, f64, f64),
}
use Step::{Arc as A, Line as L};

/// A point in inches, in millimetres.
fn mm(p: V) -> V { p.map(|x| x * IN) }

/// The section `steps` in the plane through `o` (inches) spanned by `u` and `v`, facing `u × v`.
fn section(o: V, u: V, v: V, steps: &[Step]) -> Profile {
    let n = cross(u, v);
    let at = |p: [f64; 2]| mm([0, 1, 2].map(|k| o[k] + p[0] * u[k] + p[1] * v[k]));
    let edges = steps.iter().map(|s| match *s {
        Step::Line(a, b) => ProfileEdge::Line { a: at(a), b: at(b) },
        Step::Arc(c, r, a0, a1) =>
            ProfileEdge::Arc { frame: Frame::new(at(c), n, u), r: r * IN, span: Some([a0, a1]) },
    }).collect();
    Profile { origin: at([0., 0.]), normal: n, loops: vec![edges], names: Vec::new() }
}

/// The steps of an outline walked through its corners: each arc's radius its first corner's
/// distance from its centre, and its end where that circle crosses the ray to the next corner, so
/// that every step begins where the one before it ends.
fn outline(corners: &[Corner]) -> Vec<Step> {
    let mut at = corners[0].0;
    let mut steps = Vec::with_capacity(corners.len());
    for (k, &(_, arc)) in corners.iter().enumerate() {
        let next = corners[(k + 1) % corners.len()].0;
        match arc {
            None => { steps.push(L(at, next)); at = next; }
            Some((c, ccw)) => {
                let r = (at[0] - c[0]).hypot(at[1] - c[1]);
                let a = (at[1] - c[1]).atan2(at[0] - c[0]);
                let b = (next[1] - c[1]).atan2(next[0] - c[0]);
                // counter-clockwise from its first end to its last, or from its last to its first
                let (a0, a1) = if ccw { (a, b) } else { (b, a) };
                let a1 = a0 + (a1 - a0).rem_euclid(TAU);
                steps.push(A(c, r, a0, a1));
                at = [c[0] + r * b.cos(), c[1] + r * b.sin()];
            }
        }
    }
    steps
}

/// The flange and the hub, the round of the hub's foot into the flange and the chamfer of its top
/// drawn in their meridian, turned once about z.
fn turned() -> Result<Brep, String> {
    let (r, t, h, c, f) = (FLANGE_RADIUS, FLANGE_TOP, HUB_RADIUS, HUB_CHAMFER, ROUND);
    let meridian = section([0.; 3], X, Z, &[
        L([0., 0.], [r, 0.]), L([r, 0.], [r, t]), L([r, t], [h + f, t]),
        A([h + f, t + f], f, PI, 1.5 * PI),
        L([h, t + f], [h, HUB_TOP - c]), L([h, HUB_TOP - c], [h - c, HUB_TOP]),
        L([h - c, HUB_TOP], [0., HUB_TOP]), L([0., HUB_TOP], [0., 0.]),
    ]);
    Ok(revolve(&meridian, [0.; 3], Z, TAU)?)
}

/// The bore and the chamfer of its mouth, as the tool that turns them: its meridian turned once.
fn bore() -> Result<Brep, String> {
    let (r, c) = (BORE_RADIUS, BORE_CHAMFER);
    let meridian = section([0.; 3], X, Z, &[
        L([0., -0.1], [r + c + 0.1, -0.1]), L([r + c + 0.1, -0.1], [r, c]),
        L([r, c], [r, BORE_TOP]),
        L([r, BORE_TOP], [0., BORE_TOP]), L([0., BORE_TOP], [0., -0.1]),
    ]);
    Ok(revolve(&meridian, [0.; 3], Z, TAU)?)
}

/// The bar up to its flat, from inside the flange, with the rounds of its walls' feet into the
/// flange's top: its section swept along x. Its crown is the crowned hub's (`crowned`).
fn bar() -> Result<Brep, String> {
    let (w, f, t) = (BAR_HALF, ROUND, FLANGE_TOP);
    let p = section([-BAR_REACH, 0., 0.], Y, Z, &[
        L([-w - f, 0.5], [w + f, 0.5]), L([w + f, 0.5], [w + f, t]),
        A([w + f, t + f], f, PI, 1.5 * PI),
        L([w, t + f], [w, BAR_FLAT]), L([w, BAR_FLAT], [-w, BAR_FLAT]),
        L([-w, BAR_FLAT], [-w, t + f]),
        A([-w - f, t + f], f, -FRAC_PI_2, 0.),
        L([-w - f, t], [-w - f, 0.5]),
    ]);
    Ok(prism(&p, 0., 2. * BAR_REACH * IN)?)
}

/// The hub run down through the crown's whole cylinder, the round of the loop where their sides
/// meet rolled by the kernel and filled in: what bounds every round where the hub meets the bar.
/// Kept within it, a piece is under the crown or under the canal of that round.
fn crowned() -> Result<Brep, String> {
    let hub = prism(&disc(mm([0., 0., -2.]), Z, HUB_RADIUS * IN), 0., 5.5 * IN)?;
    let end = disc(mm([-BAR_REACH, 0., CROWN_AXIS]), X, CROWN_RADIUS * IN);
    let crown = prism(&end, 0., 2. * BAR_REACH * IN)?;
    let both = combined(&hub, &crown, Op::Union, 0.)?;
    let at = mm([HUB_RADIUS, 0., CROWN_AXIS + CROWN_RADIUS]);
    let round = roll(&both, at, ROUND * IN, tolerance(both.size()))
        .map_err(|e| format!("the round of the hub into the bar's crown: {e}"))?;
    Ok(combined(&both, &round.piece, Op::Union, 0.)?)
}

/// Where the round of a wall of the bar into the hub (upright, about the line `k`) meets the
/// rounds of the wall's foot and the hub's foot, at the corner (`sx`, `sy`): the ball touching the
/// hub, the wall and the flange. The prism between the hub, the wall and the two planes through
/// `k` square to the wall and to the hub, less the ball and the upright round's cylinder above it,
/// from inside the flange to above the crown (which then bounds it).
fn corner(sx: f64, sy: f64) -> Result<Brep, String> {
    let f = ROUND;
    let k = [sx * ((HUB_RADIUS + f).powi(2) - (BAR_HALF + f).powi(2)).sqrt(), sy * (BAR_HALF + f)];
    // run a little into the hub and into the bar, which hold it there
    let (hub, wall) = (HUB_RADIUS - 0.05, BAR_HALF - 0.05);
    let foot = [sx * (hub * hub - wall * wall).sqrt(), sy * wall];
    let toward = [k[0] * hub / (HUB_RADIUS + f), k[1] * hub / (HUB_RADIUS + f)];
    let p = section([0., 0., 0.9], X, Y, &[
        L(k, [k[0], sy * wall]), L([k[0], sy * wall], foot), L(foot, toward), L(toward, k),
    ]);
    let quad = prism(&p, 0., 1.7 * IN)?;
    let z = FLANGE_TOP + f;
    let cutter = section([k[0], k[1], 0.], X, Z, &[
        L([0., z - f], [0., 3.]), L([0., 3.], [f, 3.]), L([f, 3.], [f, z]),
        A([0., z], f, -FRAC_PI_2, 0.),
    ]);
    let cutter = revolve(&cutter, mm([k[0], k[1], 0.]), Z, TAU)?;
    Ok(combined(&quad, &cutter, Op::Cut, 0.)?)
}

/// The round of the hub into the bar's flat, its section from inside the hub and below the flat,
/// turned from the angle `a0` through `w` about z.
fn flat_round(a0: f64, w: f64) -> Result<Brep, String> {
    let (h, f) = (HUB_RADIUS, ROUND);
    let p = section([0.; 3], [a0.cos(), a0.sin(), 0.], Z, &[
        L([h - 0.1, 2.], [h + f, 2.]), L([h + f, 2.], [h + f, BAR_FLAT]),
        A([h + f, BAR_FLAT + f], f, PI, 1.5 * PI),
        L([h, BAR_FLAT + f], [h - 0.1, BAR_FLAT + f]), L([h - 0.1, BAR_FLAT + f], [h - 0.1, 2.]),
    ]);
    Ok(revolve(&p, [0.; 3], Z, w)?)
}

/// The flange, the hub and the bar with every round where they meet.
fn body() -> Result<Brep, String> {
    let crown = crowned()?;
    let mut core = bar()?;
    for (sx, sy) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
        core = combined(&core, &corner(sx, sy)?, Op::Union, 0.)
            .map_err(|e| format!("a ball corner: {e}"))?;
    }
    let core = combined(&core, &crown, Op::Common, 0.)
        .map_err(|e| format!("the bar under its crown: {e}"))?;
    let mut body = combined(&turned()?, &core, Op::Union, 0.)
        .map_err(|e| format!("the bar on the flange: {e}"))?;
    // the round into the flat about each end of the bar, kept under the crown's round where the two
    // cross: turned through 80°, as the Boolean with the canal finishes for that sector (for a
    // whole turn, or 60° or 100°, it runs on without end)
    let w = 40f64.to_radians();
    for a0 in [-w, PI - w] {
        let round = combined(&flat_round(a0, 2. * w)?, &crown, Op::Common, 0.)
            .map_err(|e| format!("the round of the hub into the flat: {e}"))?;
        body = combined(&body, &round, Op::Union, 0.)
            .map_err(|e| format!("the round into the flat on: {e}"))?;
    }
    body = combined(&body, &bore()?, Op::Cut, 0.).map_err(|e| format!("the bore: {e}"))?;
    for x0 in [FLAT_X, -12.] {
        let flat = block(mm([x0, -12., -1.]), mm([x0 + 12. - FLAT_X, 12., 3.]))?;
        body = combined(&body, &flat, Op::Cut, 0.)
            .map_err(|e| format!("a flat of the flange: {e}"))?;
    }
    Ok(body)
}

/// A side of the block leaning back `LEAN` through (`y0`, `HUB_TOP`), its material behind it
/// (toward +y) if `front`, else ahead of it, with the round of its foot into the hub's top run on
/// along x: the section in (y, z) of everything on its material's side and of the round's piece.
fn leaning(y0: f64, front: bool) -> Profile {
    let (s, c) = LEAN.to_radians().sin_cos();
    let f = ROUND;
    let side = |z: f64| y0 + (z - HUB_TOP) * s / c;
    // the round's centre stands `f` off the hub's top and off the side, in the void (`g` its way)
    let g = if front { -1. } else { 1. };
    let cy = y0 + g * f * (1. + g * s) / c;
    let touch = [cy - g * f * c, HUB_TOP + f + g * f * s];
    let far = if front { 4. } else { -5. };
    let lean = LEAN.to_radians();
    let (a0, a1) = if front { (-FRAC_PI_2, -lean) } else { (PI - lean, 1.5 * PI) };
    section([-4., 0., 0.], Y, Z, &[
        L([cy, BLOCK_FOOT], [cy, HUB_TOP]), A([cy, HUB_TOP + f], f, a0, a1),
        L(touch, [side(BLOCK_REACH), BLOCK_REACH]),
        L([side(BLOCK_REACH), BLOCK_REACH], [far, BLOCK_REACH]),
        L([far, BLOCK_REACH], [far, BLOCK_FOOT]), L([far, BLOCK_FOOT], [cy, BLOCK_FOOT]),
    ])
}

/// The sides x = ±`x` up to the block's top, with the rounds of their feet run on along y: the
/// section in (x, z).
fn sides(x: f64) -> Profile {
    let (f, t) = (ROUND, BLOCK_TOP);
    section([0., 5., 0.], X, Z, &[
        L([-x - f, BLOCK_FOOT], [x + f, BLOCK_FOOT]), L([x + f, BLOCK_FOOT], [x + f, HUB_TOP]),
        A([x + f, HUB_TOP + f], f, PI, 1.5 * PI),
        L([x, HUB_TOP + f], [x, t]), L([x, t], [-x, t]), L([-x, t], [-x, HUB_TOP + f]),
        A([-x - f, HUB_TOP + f], f, -FRAC_PI_2, 0.),
        L([-x - f, HUB_TOP], [-x - f, BLOCK_FOOT]),
    ])
}

/// The block with the round of its foot: the wings, between the front and their backs and their
/// ends, and the middle, between the front, its sides and its back, each side's prism (the back's
/// meridian turned) with its round run on, intersected, so that the rounds meet mitred where they
/// turn a corner.
fn block_on_hub() -> Result<Brep, String> {
    let (f, b) = (ROUND, BACK_RADIUS);
    let front = prism(&leaning(FRONT_Y, true), 0., 8. * IN)?;
    let backs = prism(&leaning(FRONT_Y + WING / LEAN.to_radians().cos(), false), 0., 8. * IN)?;
    let ends = prism(&sides(WING_X), 0., 10. * IN)?;
    let sides = prism(&sides(MIDDLE_X), 0., 10. * IN)?;
    let back = section([0., BACK_Y, 0.], X, Z, &[
        L([0., BLOCK_FOOT], [b + f, BLOCK_FOOT]), L([b + f, BLOCK_FOOT], [b + f, HUB_TOP]),
        A([b + f, HUB_TOP + f], f, PI, 1.5 * PI),
        L([b, HUB_TOP + f], [b, BLOCK_REACH]), L([b, BLOCK_REACH], [0., BLOCK_REACH]),
        L([0., BLOCK_REACH], [0., BLOCK_FOOT]),
    ]);
    let back = revolve(&back, mm([0., BACK_Y, 0.]), Z, TAU)?;
    let wings = combined(&combined(&front, &backs, Op::Common, 0.)?, &ends, Op::Common, 0.)?;
    let middle = combined(&combined(&front, &sides, Op::Common, 0.)?, &back, Op::Common, 0.)?;
    Ok(combined(&wings, &middle, Op::Union, 0.)?)
}

/// The shaft, the round of its foot into the block's top and the chamfer of its top drawn in its
/// meridian, turned once.
fn shaft() -> Result<Brep, String> {
    let (r, f, c, t, b) = (SHAFT_RADIUS, ROUND, SHAFT_CHAMFER, SHAFT_TOP, BLOCK_TOP);
    let meridian = section([0.; 3], X, Z, &[
        L([0., b - 0.1], [r + f, b - 0.1]), L([r + f, b - 0.1], [r + f, b]),
        A([r + f, b + f], f, PI, 1.5 * PI),
        L([r, b + f], [r, t - c]), L([r, t - c], [r - c, t]), L([r - c, t], [0., t]),
        L([0., t], [0., b - 0.1]),
    ]);
    Ok(revolve(&meridian, [0.; 3], Z, TAU)?)
}

/// The drill for a hole of radius `r` along `axis` (out of the material) through `at`: from the
/// ordinate `top` along it down to `depth`, its point beyond; its section turned once.
fn drill(at: V, axis: V, r: f64, top: f64, depth: f64) -> Result<Brep, String> {
    let tip = depth - r / POINT.to_radians().tan();
    let across = if axis[2].abs() > 0.9 { X } else { Z };
    let p = section(at, axis, across, &[
        L([top, 0.], [top, r]), L([top, r], [depth, r]), L([depth, r], [tip, 0.]),
        L([tip, 0.], [top, 0.]),
    ]);
    Ok(revolve(&p, mm(at), axis, TAU)?)
}

/// `part` with the holes, the slots and the engraving cut from it.
fn cut(mut part: Brep) -> Result<Brep, String> {
    let cut = |part: &Brep, tool: Result<Brep, String>, what: &str| -> Result<Brep, String> {
        combined(part, &tool?, Op::Cut, 0.).map_err(|e| format!("{what}: {e}"))
    };
    for [x, y] in HOLES {
        let through = disc(mm([x, y, -0.1]), Z, HOLE_RADIUS * IN);
        part = cut(&part, prism(&through, 0., 1.2 * IN).map_err(String::from), "a bolt hole")?;
        let floor = disc(mm([x, y, COUNTERBORE_FLOOR]), Z, COUNTERBORE_RADIUS * IN);
        part = cut(&part, prism(&floor, 0., 0.6 * IN).map_err(String::from), "a counterbore")?;
    }
    for s in [1., -1.] {
        let (e, w, out) = (s * SLOT_END, SLOT_HALF, s * 11.);
        // the round end, the half circle on the slot's inner side
        let a0 = if s > 0. { FRAC_PI_2 } else { -FRAC_PI_2 };
        let round = A([e, 0.], w, a0, a0 + PI);
        let slot = section([0., 0., SLOT_FLOOR], X, Y, &[
            L([e, -w], [out, -w]), L([out, -w], [out, w]), L([out, w], [e, w]), round,
        ]);
        part = cut(&part, prism(&slot, 0., 1. * IN).map_err(String::from), "a slot")?;
        for x in SLOT_HOLES {
            let tool =
                drill([s * x, 0., 0.], Z, SLOT_HOLE_RADIUS, SLOT_FLOOR + 0.1, SLOT_HOLE_DEPTH);
            part = cut(&part, tool, "a hole in a slot")?;
        }
        for [y, z] in CROSS {
            let tool = drill([0., y, z], [s, 0., 0.], CROSS_RADIUS, WING_X + 0.1, CROSS_DEPTH);
            part = cut(&part, tool, "a hole in a wing")?;
        }
    }
    for glyph in GLYPHS {
        let floor = section([ENGRAVED_FLOOR, 0., 0.], Y, Z, &outline(glyph));
        part = cut(&part, prism(&floor, 0., 0.2 * IN).map_err(String::from), "the engraving")?;
    }
    Ok(part)
}

pub fn build() -> Result<Brep, String> {
    let mut part = body()?;
    part = combined(&part, &block_on_hub()?, Op::Union, 0.).map_err(|e| format!("the block: {e}"))?;
    part = combined(&part, &shaft()?, Op::Union, 0.).map_err(|e| format!("the shaft: {e}"))?;
    cut(part)
}
