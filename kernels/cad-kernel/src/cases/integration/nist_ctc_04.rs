//! NIST's Complex Test Case 4, a machined plate, built as its designer built it from numbers read
//! off the reference, in millimetres as NIST drew it.
//!
//! The plate is the plan from x = −250 to 250, y = 0 to 780 — its sides from (±250, 400) leaning
//! in at 130 in 75 to (±175, 530), on to y = 780 — its corners rounded to 25, 30 thick. Under it
//! hangs a body 40 deep, the plan moved 55 in, its corners rounded to 13, the rim of its floor
//! rounded to 5 and its root against the plate rounded to 5. Thirty bolt holes of radius 7 go
//! through the plate, countersunk 90° to a radius of 10; two dowel holes of radius 6.05 are drilled
//! 15 up into its underside. The top is cut by two pockets 15.811 deep (floor at z = 14.189), from
//! x = ±40 to ±180 and y = 87.702 to 687.702, their outer walls leaning in at the plate's slope
//! (through (±115, 491.987169669)) to x = ±115: a ball-end mill's of radius 5, so their corners and
//! the rims of their floors are rounded to 5. Under the body two pockets of the same mill, the
//! hexagons through (±79, 273), (±154, 273), (±154, 338), (±132, 403), (±101, 403) and (±79, 338)
//! (sides leaning 22 in 65), run up to z = −13.75, their mouths chamfered 5 at 45°; and a slot 50
//! wide runs in from the body's front wall to a round end about (0, 205), up to z = −14.875, the
//! rim of its ceiling rounded to 2.5. Two bosses hang from the floor between y = 305 and 455 and
//! 505 and 655, x = ±40, down to z = −90, their upright edges rounded to 4 and their roots to 4,
//! each grooved along its length 25 wide up to a round top about z = −65, drilled up 25 at six
//! points with holes of radius 3.325, and crossed at y = 402.5 (602.5), z = −78 by a hole of radius
//! 5. Two more, from x = ±65 to ±125 with a round end about (±95, 105), are cut off by a face
//! leaning 22° from the floor's line y = 225, their roots rounded to 5; each is drilled square to
//! that face along its middle line, 0, 30, 65 and 95 up the slope from its round end's centre:
//! holes of radius 5.1, 30 deep, at the ends, and between them holes of radius 6, 40 deep,
//! counterbored to 10 for 20. Every drilled hole ends in a 118° point.
//!
//! The pockets and the slot are each its cutter's path grown by the cutter's radius
//! (`offset::grown`, a ball's sweep): the outline moved in by the radius (a corner the outline
//! bends back at rounded to its own radius and the cutter's), standing from the floor up. Rolled,
//! the top pockets' floor rims are refused: their obtuse corners, rounded as tight as the ball,
//! leave the floor too short of the ball beside them. The rounds the kernel rolls (the body's,
//! the bosses' roots) are its exact rational nets, faces of B-splines where the reference has
//! cylinders and tori. Nothing of the part is left out.
use crate::sketch::{block, named};
use cad_kernel::boolean::{combined, combined_known, glued, Known, Op};
use cad_kernel::build::{disc, drafted, kept, prism, revolve, Profile, ProfileEdge};
use cad_kernel::fillet::roll;
use cad_kernel::geom::{tolerance, Frame, Rigid, V};
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{add, cross, scale, unit};
use std::f64::consts::{FRAC_PI_4, PI, TAU};

/// A drill point's half-angle (degrees): 118° points throughout.
const POINT: f64 = 59.;

/// The plate's plan, its corners sharp (anticlockwise), each rounded to `PLATE_CORNER`.
const PLATE_PLAN: [[f64; 2]; 8] = [[-250., 0.], [250., 0.], [250., 400.], [175., 530.],
    [175., 780.], [-175., 780.], [-175., 530.], [-250., 400.]];
const PLATE_CORNER: f64 = 25.;
const PLATE: f64 = 30.;
/// The body under the plate: its plan the plate's moved in, its corners' radius, its floor and
/// the rounds of its floor's rim and of its root.
const BODY_INSET: f64 = 55.;
const BODY_CORNER: f64 = 13.;
const BODY_FLOOR: f64 = -40.;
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

/// The right top pocket's walls, its corners sharp (anticlockwise): its outer wall leaning in at
/// the plate's slope through (115, 491.987169669). Its mill's radius rounds its corners and its
/// floor's rim.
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
/// ceiling, and the round of its ceiling's rim (its cutter's corner).
const SLOT: f64 = 25.;
const SLOT_END: f64 = 205.;
const SLOT_CEILING: f64 = -14.875;
const SLOT_ROUND: f64 = 2.5;

/// The first of the bosses under the body: its half-width, its ends and its bottom; the second
/// is the first moved `LOWER_PITCH` along y. Its upright edges' and its root's rounds.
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
/// the line of the floor its face leans from and how far (degrees), and its root's round.
const LEAN_SIDES: [f64; 2] = [65., 125.];
const LEAN_END: f64 = 105.;
const LEAN_FROM: f64 = 225.;
const LEAN: f64 = 22.;
const LEAN_ROOT: f64 = 5.;
/// Its holes, each how far up the slope from under the round end's centre, and its bores
/// (radius, depth from the face) in turn.
const LEAN_HOLES: [(f64, &[(f64, f64)]); 4] = [(0., &[(5.1, 30.)]),
    (30., &[(10., 20.), (6., 40.)]), (65., &[(10., 20.), (6., 40.)]), (95., &[(5.1, 30.)])];

pub fn build() -> Result<Brep, String> {
    let mut part = Work { solid: plate_and_body()?, known: None };

    // the bolt holes, countersunk from the top, and the dowel holes
    let bolt = turned([0., 0., PLATE], [0., 0., -1.], &[[0., -1.], [COUNTERSINK + 1., -1.],
        [BOLT, COUNTERSINK - BOLT], [BOLT, PLATE + 1.], [0., PLATE + 1.]])?;
    for [x, y] in BOLTS {
        for x in [x, -x] {
            let at = Rigid { t: [x, y, 0.], ..Rigid::identity() };
            part.apply(&bolt.moved(&at), Op::Cut, "a bolt hole")?;
        }
    }
    for [x, y] in DOWELS {
        let dowel = turned([x, y, 0.], [0., 0., 1.], &drilled(&[(DOWEL, DOWEL_DEPTH)]))?;
        part.apply(&dowel, Op::Cut, "a dowel hole")?;
    }

    // the pockets and the slot
    let top = milled(&top_pocket(), MILL, TOP_FLOOR, PLATE + 1.)
        .map_err(|e| format!("the top pocket: {e}"))?;
    let under = under_pocket()?;
    for (pocket, what) in [(&top, "a top pocket"), (&under, "a pocket under the body")] {
        part.apply(pocket, Op::Cut, what)?;
        part.apply(&pocket.reflected(&mirror())?, Op::Cut, what)?;
    }
    part.apply(&slot()?, Op::Cut, "the slot")?;

    // the bosses under the body, each joined to the floor with its root rounds
    let (boss, root) = lower_boss()?;
    for dy in [0., LOWER_PITCH] {
        let m = Rigid { t: [0., dy, 0.], ..Rigid::identity() };
        part.apply(&boss.moved(&m), Op::Union, "a boss under the body")?;
        part.apply(&root.moved(&m), Op::Union, "a boss's root")?;
    }
    let (boss, root, holes) = leaning_boss()?;
    for mirrored in [false, true] {
        let placed = |b: &Brep| if mirrored { b.reflected(&mirror()) } else { Ok(b.clone()) };
        part.apply(&placed(&boss)?, Op::Union, "a leaning boss")?;
        part.apply(&placed(&root)?, Op::Union, "a leaning boss's root")?;
        for hole in &holes { part.apply(&placed(hole)?, Op::Cut, "a leaning boss's hole")?; }
    }
    Ok(part.solid)
}

/// The plate and the body under it: the body's floor's rim rounded, then its root where it meets
/// the plate's underside.
fn plate_and_body() -> Result<Brep, String> {
    let plate = prism(&outline(&rounded(&PLATE_PLAN, PLATE_CORNER), 0.).0, 0., PLATE)?;
    let plan = rounded(&inset(&PLATE_PLAN, BODY_INSET), BODY_CORNER);
    let (floor, rim) = outline(&plan, BODY_FLOOR);
    let body = prism(&floor, 0., -BODY_FLOOR)?;
    let body = rim_rounded(&body, &rim, BODY_ROUND)
        .map_err(|e| format!("the body's floor's rim: {e}"))?;
    let part = combined(&plate, &body, Op::Union, 0.)?;
    let root: Vec<V> = rim.iter().map(|p| [p[0], p[1], 0.]).collect();
    rim_rounded(&part, &root, BODY_ROUND).map_err(|e| format!("the body's root: {e}"))
}

/// The cutter of a pocket a ball-end mill of radius `r` cuts along the walls `walls` (sharp,
/// anticlockwise) to its end at the height `end`, from `open`: the path of the mill's centre — the
/// walls moved in by `r`, each corner where they bend back rounded to `2r`, so the wall there is
/// rounded to `r` — standing from `r` short of the end to the open side, grown by `r`.
fn milled(walls: &[[f64; 2]], r: f64, end: f64, open: f64) -> Result<Brep, String> {
    let path = inset(walls, r);
    let path: Vec<Corner> = (0..path.len())
        .map(|k| (path[k], if convex(&path, k) { 0. } else { 2. * r }))
        .collect();
    let centre = end + r * (open - end).signum();
    let core = prism(&outline(&path, centre).0, 0., open - centre)?;
    Ok(grown(&core, r, Join::Round)?)
}

/// The right pocket under the body (the left its mirror image): milled up to its ceiling from
/// under the floor, and its mouth's chamfer — the walls rounded as the mill leaves them, moved out
/// by the chamfer and 1 more 1 under the floor, drafted 45° in up to the walls themselves the
/// chamfer's depth into the body.
fn under_pocket() -> Result<Brep, String> {
    let pocket = milled(&UNDER_POCKET, MILL, UNDER_CEILING, BODY_FLOOR - 2. * UNDER_CHAMFER)
        .map_err(|e| format!("the pocket under the body: {e}"))?;
    let past = UNDER_CHAMFER + 1.;
    let mouth = rounded(&inset(&UNDER_POCKET, -past), MILL + past);
    let chamfer = drafted(&outline(&mouth, BODY_FLOOR - 1.).0, 0., past, FRAC_PI_4)?;
    Ok(combined(&pocket, &chamfer, Op::Union, 0.)?)
}

/// The slot's cutter: its outline moved in by its round, standing from under the floor to the
/// round under its ceiling, grown by the round.
fn slot() -> Result<Brep, String> {
    let w = SLOT - SLOT_ROUND;
    let z = SLOT_CEILING - SLOT_ROUND;
    let frame = Frame::new([0., SLOT_END, z], [0., 0., 1.], [1., 0., 0.]);
    // its sides from y = 40, outside the body, to its round end
    let edges = vec![
        ProfileEdge::Line { a: [-w, 40., z], b: [w, 40., z] },
        ProfileEdge::Line { a: [w, 40., z], b: [w, SLOT_END, z] },
        ProfileEdge::Arc { frame, r: w, span: Some([0., PI]) },
        ProfileEdge::Line { a: [-w, SLOT_END, z], b: [-w, 40., z] },
    ];
    let p = Profile { origin: [0., 0., z], normal: [0., 0., 1.], loops: vec![edges],
                      names: Vec::new() };
    let core = prism(&p, BODY_FLOOR - 2. * SLOT_ROUND - z, 0.)?;
    grown(&core, SLOT_ROUND, Join::Round).map_err(|e| format!("the slot: {e}"))
}

/// The first boss under the body: the block with its upright edges rounded, less the groove, the
/// holes up into it and the hole across it; and its root's rounds, rolled against the block
/// standing on a slab of the body's floor.
fn lower_boss() -> Result<(Brep, Brep), String> {
    let [w, y0, y1, bottom] = LOWER;
    let corners = rounded(&[[-w, y0], [w, y0], [w, y1], [-w, y1]], LOWER_CORNER);
    let (plan, rim) = outline(&corners, bottom);
    let stock = prism(&plan, 0., BODY_FLOOR - bottom)?;
    // the groove: its section in the plane y = y0 − 5, swept along the boss and past both ends
    let (gy, under) = (y0 - 5., bottom - 1.);
    let arc = Frame::new([0., gy, GROOVE_TOP], [0., 1., 0.], [1., 0., 0.]);
    let edges = vec![
        ProfileEdge::Line { a: [-GROOVE, gy, under], b: [GROOVE, gy, under] },
        ProfileEdge::Line { a: [GROOVE, gy, under], b: [GROOVE, gy, GROOVE_TOP] },
        ProfileEdge::Arc { frame: arc, r: GROOVE, span: Some([-PI, 0.]) },
        ProfileEdge::Line { a: [-GROOVE, gy, GROOVE_TOP], b: [-GROOVE, gy, under] },
    ];
    let section = Profile { origin: [0., gy, 0.], normal: [0., 1., 0.], loops: vec![edges],
                            names: Vec::new() };
    let mut boss = combined(&stock, &prism(&section, 0., y1 - y0 + 10.)?, Op::Cut, 0.)?;
    for [x, y] in LOWER_HOLES {
        let bore = drilled(&[(LOWER_HOLE, LOWER_HOLE_DEPTH)]);
        let hole = turned([x, y, bottom], [0., 0., 1.], &bore)?;
        boss = combined(&boss, &hole, Op::Cut, 0.)?;
    }
    let [cy, cz, cr] = CROSS_HOLE;
    let across = prism(&disc([-w - 1., cy, cz], [1., 0., 0.], cr), 0., 2. * w + 2.)?;
    let boss = combined(&boss, &across, Op::Cut, 0.)?;
    let slab = block([-w - 20., y0 - 20., BODY_FLOOR], [w + 20., y1 + 20., BODY_FLOOR + 10.])?;
    let stood = combined(&slab, &stock, Op::Union, 0.)?;
    let root: Vec<V> = rim.iter().map(|q| [q[0], q[1], BODY_FLOOR]).collect();
    let [fill, _] = rounds(&stood, &root, LOWER_ROOT).map_err(|e| format!("a boss's root: {e}"))?;
    Ok((boss, fill.ok_or("a boss with no root")?))
}

/// The right leaning boss: its plan hung from the floor and kept above its leaning face; its
/// root's rounds, rolled against it standing on a slab of the floor before it is cut, kept above
/// that face too; and its holes.
fn leaning_boss() -> Result<(Brep, Brep, Vec<Brep>), String> {
    let [x0, x1] = LEAN_SIDES;
    let (c, r) = ((x0 + x1) / 2., (x1 - x0) / 2.);
    // its plan from the round end to past the line its face leans from
    let (far, bottom) = (LEAN_FROM + 15., -110.);
    let arc = Frame::new([c, LEAN_END, bottom], [0., 0., 1.], [1., 0., 0.]);
    let edges = vec![
        ProfileEdge::Line { a: [x1, LEAN_END, bottom], b: [x1, far, bottom] },
        ProfileEdge::Line { a: [x1, far, bottom], b: [x0, far, bottom] },
        ProfileEdge::Line { a: [x0, far, bottom], b: [x0, LEAN_END, bottom] },
        ProfileEdge::Arc { frame: arc, r, span: Some([PI, TAU]) },
    ];
    let plan = Profile { origin: [0., 0., bottom], normal: [0., 0., 1.], loops: vec![edges],
                         names: Vec::new() };
    let stock = prism(&plan, 0., BODY_FLOOR - bottom)?;
    let (s, co) = LEAN.to_radians().sin_cos();
    let (on, up) = ([0., LEAN_FROM, BODY_FLOOR], [0., -s, co]);
    let boss = kept(&stock, on, up, 0.)?;
    let slab = block([x0 - 20., LEAN_END - r - 20., BODY_FLOOR],
                     [x1 + 20., far + 20., BODY_FLOOR + 10.])?;
    let stood = combined(&slab, &stock, Op::Union, 0.)?;
    let mid = (LEAN_END + far) / 2.;
    let root = [[x1, mid, BODY_FLOOR], [c, LEAN_END - r, BODY_FLOOR], [x0, mid, BODY_FLOOR]];
    let [fill, _] = rounds(&stood, &root, LEAN_ROOT)
        .map_err(|e| format!("a leaning boss's root: {e}"))?;
    let root = kept(&fill.ok_or("a leaning boss with no root")?, on, up, 0.)?;
    // the face's point under the round end's centre, and the way up its slope
    let foot = [c, LEAN_END, BODY_FLOOR - (LEAN_FROM - LEAN_END) * s / co];
    let slope = [0., co, s];
    let holes = LEAN_HOLES.iter()
        .map(|&(along, bores)| turned(add(foot, scale(slope, along)), up, &drilled(bores)))
        .collect::<Result<Vec<_>, String>>()?;
    Ok((boss, root, holes))
}

/// A solid being worked: each Boolean in turn hands on what it knows of the faces it leaves.
struct Work { solid: Brep, known: Option<Known> }

impl Work {
    fn apply(&mut self, operand: &Brep, op: Op, what: &str) -> Result<(), String> {
        let (solid, known) = combined_known(&self.solid, self.known.as_ref(), operand, op, 0.)
            .map_err(|e| format!("{what}: {e}"))?;
        self.solid = solid;
        self.known = Some(known);
        Ok(())
    }
}

/// The mirror in the plane x = 0.
fn mirror() -> Rigid { Rigid { r: [[-1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], t: [0.; 3] } }

/// A corner of an outline: the sharp vertex, and the radius it is rounded to (none where sharp).
type Corner = ([f64; 2], f64);

/// Every corner of `corners` rounded to `r`.
fn rounded(corners: &[[f64; 2]], r: f64) -> Vec<Corner> {
    corners.iter().map(|&p| (p, r)).collect()
}

/// Whether the outline `corners` (anticlockwise) turns left at corner `k`, round its material.
fn convex(corners: &[[f64; 2]], k: usize) -> bool {
    let n = corners.len();
    let (a, p, b) = (corners[(k + n - 1) % n], corners[k], corners[(k + 1) % n]);
    (p[0] - a[0]) * (b[1] - p[1]) - (p[1] - a[1]) * (b[0] - p[0]) > 0.
}

/// The outline `corners` (anticlockwise) moved `d` in, each side along its own normal, its corners
/// where the moved sides meet.
fn inset(corners: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = corners.len();
    // side k moved in: a point of it and its direction (inward is the direction turned left)
    let side = |k: usize| {
        let (a, b) = (corners[k], corners[(k + 1) % n]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        ([a[0] - t[1] * d, a[1] + t[0] * d], t)
    };
    (0..n).map(|k| {
        let ((p, u), (q, v)) = (side((k + n - 1) % n), side(k));
        // p + s u = q + w v
        let s = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / (u[0] * v[1] - u[1] * v[0]);
        [p[0] + s * u[0], p[1] + s * u[1]]
    }).collect()
}

/// The closed outline through `corners`, each rounded to its radius by an arc tangent to both its
/// sides, in the plane z = `z` facing +z; and the middle of each of its edges (its arcs and its
/// sides, in order round it), where a rim along it is picked.
fn outline(corners: &[Corner], z: f64) -> (Profile, Vec<V>) {
    let n = corners.len();
    let along = |a: [f64; 2], b: [f64; 2]| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    // each corner's ends, where its arc leaves the side before and meets the side after (the
    // vertex itself where it is sharp), and its arc's centre and span
    let ends: Vec<([f64; 2], [f64; 2], Option<([f64; 2], [f64; 2])>)> = (0..n).map(|k| {
        let (p, r) = corners[k];
        if r == 0. { return (p, p, None); }
        let d1 = along(corners[(k + n - 1) % n].0, p);
        let d2 = along(p, corners[(k + 1) % n].0);
        let turn = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
        let t = r * (turn.abs() / 2.).tan();
        let s = [p[0] - d1[0] * t, p[1] - d1[1] * t];
        let e = [p[0] + d2[0] * t, p[1] + d2[1] * t];
        // the centre stands off the side before toward the way the outline turns
        let toward = if turn > 0. { [-d1[1], d1[0]] } else { [d1[1], -d1[0]] };
        let c = [s[0] + toward[0] * r, s[1] + toward[1] * r];
        let (a0, a1) = ((s[1] - c[1]).atan2(s[0] - c[0]), (e[1] - c[1]).atan2(e[0] - c[0]));
        // its span anticlockwise, the short way round
        let mut span = if (a1 - a0).rem_euclid(TAU) > PI { [a1, a0] } else { [a0, a1] };
        if span[1] < span[0] { span[1] += TAU; }
        (s, e, Some((c, span)))
    }).collect();
    let (mut edges, mut middles) = (Vec::new(), Vec::new());
    for k in 0..n {
        let (_, e, arc) = ends[k];
        if let Some((c, span)) = arc {
            let r = corners[k].1;
            let frame = Frame::new([c[0], c[1], z], [0., 0., 1.], [1., 0., 0.]);
            edges.push(ProfileEdge::Arc { frame, r, span: Some(span) });
            let m = (span[0] + span[1]) / 2.;
            middles.push([c[0] + r * m.cos(), c[1] + r * m.sin(), z]);
        }
        let s = ends[(k + 1) % n].0;
        edges.push(ProfileEdge::Line { a: [e[0], e[1], z], b: [s[0], s[1], z] });
        middles.push([(e[0] + s[0]) / 2., (e[1] + s[1]) / 2., z]);
    }
    let p = Profile { origin: [0., 0., z], normal: [0., 0., 1.], loops: vec![edges],
                      names: Vec::new() };
    (p, middles)
}

/// The rounds of `r` along the edges of `part` through the points of `rim`, each rolled against
/// `part` as it stands (every face named apart first: a roll reads faces of one name as pieces of
/// one face): the pieces that fill concave edges and those that come off convex ones, each kind
/// joined into one solid where each piece ends in the section the next begins in.
fn rounds(part: &Brep, rim: &[V], r: f64) -> Result<[Option<Brep>; 2], String> {
    let part = named(part.clone());
    let tol = tolerance(part.size());
    let rolled = rim.iter()
        .map(|&at| roll(&part, at, r, tol).map_err(|e| format!("the edge at {at:?}: {e}")))
        .collect::<Result<Vec<_>, String>>()?;
    let mut out = [None, None];
    for (kind, concave) in [true, false].into_iter().enumerate() {
        for round in rolled.iter().filter(|round| round.concave == concave) {
            out[kind] = Some(match out[kind].take() {
                None => round.piece.clone(),
                Some(joined) => match glued(&joined, &round.piece, tol) {
                    Some(g) => g,
                    None => combined(&joined, &round.piece, Op::Union, 0.)?,
                },
            });
        }
    }
    Ok(out)
}

/// `part` with the edges through the points of `rim` rounded to `r` (`rounds`): the fill joined
/// to it, the cut taken off it.
fn rim_rounded(part: &Brep, rim: &[V], r: f64) -> Result<Brep, String> {
    let [fill, cut] = rounds(part, rim, r)?;
    let mut out = part.clone();
    if let Some(f) = fill { out = combined(&out, &f, Op::Union, 0.)?; }
    if let Some(c) = cut { out = combined(&out, &c, Op::Cut, 0.)?; }
    Ok(out)
}

/// The solid turned once about the line through `entry` along `axis`, its meridian the polygon
/// through the `(radius, depth)` points, the depth from `entry` along `axis`, its first and last
/// points on the axis: a drill's body.
fn turned(entry: V, axis: V, meridian: &[[f64; 2]]) -> Result<Brep, String> {
    let a = unit(axis);
    let side = if a[2].abs() < 0.9 { [0., 0., 1.] } else { [1., 0., 0.] };
    let u = unit(cross(cross(a, side), a));
    let at = |[r, s]: [f64; 2]| add(add(entry, scale(a, s)), scale(u, r));
    let n = meridian.len();
    let edges = (0..n)
        .map(|k| ProfileEdge::Line { a: at(meridian[k]), b: at(meridian[(k + 1) % n]) })
        .collect();
    let p = Profile { origin: entry, normal: unit(cross(a, u)), loops: vec![edges],
                      names: Vec::new() };
    Ok(revolve(&p, entry, a, TAU)?)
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
