//! NIST's Complex Test Case 1, a machined plate, built feature by feature from numbers read off
//! the reference (none at run time).
//!
//! The stock is the plate's dog-bone outline (lines and arcs: two ends 150 × 450 with corners
//! rounded to 50, a bridge 500 × 250 with waists rounded to 25, one corner cut at 45°, two
//! V-notches with tips rounded to 10 in the front edge and two slot notches in the back)
//! extruded from z = 0 down to −100. Its underside is milled back to z = −50 between y = ±125
//! and between x = ±250, which leaves a lug under each ear, its root rounded to 10, the rounds
//! mitred at the lug's corner and running out into the waists' walls. The boss is a hexagon 100
//! across its flats and 50 high, its foot rounded to 5, mitred at its corners, and its top edges
//! chamfered by 5 (cadrs's Chamfer), united with the plate. Then the cuts: the four
//! holes of 35 through the ears and lugs, the four of 25 through the bridge, the window, the
//! obround slot, and two side drills of 20, 45 deep to their shoulders, with 118° points (a
//! cylinder and the kernel's cone).
//!
//! A workaround: cadrs's Fillet carries a round past a sharp convex corner by rolling the ball
//! round it (a piece of a torus) and has no mitred corner, as the part's rounds have at the lugs'
//! corners and the hexagon's. So the lugs' rounds are made on the two cutters that mill the
//! underside (each a block with two edges filleted), which cross at each lug's corner, and the
//! boss with its foot's round is what six slabs have in common, the round drawn in each one's
//! section.
use crate::bench::{block, common, cone, cut_each, cylinder, p3, union, v3, P3};
use crate::shared::chamfer::chamfer;
use crate::shared::fillet::{edges_at_height, fillet};
use crate::shared::integration::Path;
use crate::Refusal;
use cadrs_kernel::{BodyId, ChamferSpec, DefaultKernel, Pick};

/// The plate's outline from (−350, 225), as NIST's top face runs it.
fn outline() -> Path {
    // A notch's root circle (radius 10 about (±110, −95)) meets its 60° walls at
    // x = 110 ± 10 cos 30°, y = −90, and the walls reach the edge y = −125 a further 35/√3 out.
    let near = 110.0 - 10.0 * 30f64.to_radians().cos();
    let far = 110.0 + 10.0 * 30f64.to_radians().cos();
    let run = 35.0 / 3f64.sqrt();
    Path::new(p3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), (-350.0, 225.0))
        .arc((-350.0, 175.0), (-400.0, 175.0))
        .line((-400.0, -175.0))
        .arc((-350.0, -175.0), (-350.0, -225.0))
        .line((-300.0, -225.0))
        .arc((-300.0, -175.0), (-250.0, -175.0))
        .line((-250.0, -150.0))
        .arc((-225.0, -150.0), (-225.0, -125.0))
        .line((-far - run, -125.0))
        .line((-far, -90.0))
        .arc((-110.0, -95.0), (-near, -90.0))
        .line((-near + run, -125.0))
        .line((near - run, -125.0))
        .line((near, -90.0))
        .arc((110.0, -95.0), (far, -90.0))
        .line((far + run, -125.0))
        .line((225.0, -125.0))
        .arc((225.0, -150.0), (250.0, -150.0))
        .line((250.0, -175.0))
        .arc((300.0, -175.0), (300.0, -225.0))
        .line((350.0, -225.0))
        .arc((350.0, -175.0), (400.0, -175.0))
        .line((400.0, 175.0))
        .line((350.0, 225.0))
        .line((300.0, 225.0))
        .arc((300.0, 175.0), (250.0, 175.0))
        .line((250.0, 150.0))
        .arc((225.0, 150.0), (225.0, 125.0))
        .line((192.5, 125.0))
        .line((192.5, 110.0))
        .arc((182.5, 110.0), (182.5, 100.0))
        .line((117.5, 100.0))
        .arc((117.5, 110.0), (107.5, 110.0))
        .line((107.5, 125.0))
        .line((-107.5, 125.0))
        .line((-107.5, 110.0))
        .arc((-117.5, 110.0), (-117.5, 100.0))
        .line((-182.5, 100.0))
        .arc((-182.5, 110.0), (-192.5, 110.0))
        .line((-192.5, 125.0))
        .line((-225.0, 125.0))
        .arc((-225.0, 150.0), (-250.0, 150.0))
        .line((-250.0, 175.0))
        .arc((-300.0, 175.0), (-300.0, 225.0))
        .line((-350.0, 225.0))
}

/// The rectangle from (`x0`, `y0`) to (`x1`, `y1`) with its corners rounded to `r`, from z = 10
/// down 70: a slot's cutter.
fn slot(k: &mut DefaultKernel, [x0, y0, x1, y1]: [f64; 4], r: f64) -> Result<BodyId, Refusal> {
    let mut path = Path::new(p3(0.0, 0.0, 10.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), (x0 + r, y0))
        .line((x1 - r, y0))
        .turn((x1 - r, y0 + r), 90.0);
    if y1 - y0 > 2.0 * r {
        path = path.line((x1, y1 - r));
    }
    path = path.turn((x1 - r, y1 - r), 90.0).line((x0 + r, y1)).turn((x0 + r, y1 - r), 90.0);
    if y1 - y0 > 2.0 * r {
        path = path.line((x0, y0 + r));
    }
    path.turn((x0 + r, y0 + r), 90.0).extruded(k, v3(0.0, 0.0, -1.0), 70.0)
}

/// A side drill of radius 10 along +y from y = −135 to its shoulder at y = −80, with a 118°
/// point.
fn drill(k: &mut DefaultKernel, x: f64) -> Result<[BodyId; 2], Refusal> {
    let along = v3(0.0, 1.0, 0.0);
    let shank = cylinder(k, p3(x, -135.0, -25.0), along, 10.0, 55.0)?;
    let point = cone(k, p3(x, -80.0, -25.0), along, 10.0, 0.0, 10.0 / 59f64.to_radians().tan())?;
    Ok([shank, point])
}

/// A relief cutter: the block from `min` to `max` with the two long edges of its top, through
/// `a` and `b`, rounded to 10 (cadrs's Fillet).
fn relief(k: &mut DefaultKernel, min: P3, max: P3, a: P3, b: P3) -> Result<BodyId, Refusal> {
    let bar = block(k, min, max)?;
    let edges = [k.edge_at(bar, a)?, k.edge_at(bar, b)?];
    fillet(k, bar, &edges, 10.0)
}

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let up = v3(0.0, 0.0, 1.0);
    let stock = outline().extruded(k, -up, 100.0)?;
    // The underside, milled back to z = −50 everywhere but under the ears. The lugs' root
    // rounds are the cutters' own: cadrs's Fillet of the roots themselves rolls round each
    // lug's sharp corner in a torus, where the part's rounds meet there mitred.
    let along_x = relief(
        k,
        p3(-410.0, -125.0, -110.0),
        p3(410.0, 125.0, -50.0),
        p3(0.0, -125.0, -50.0),
        p3(0.0, 125.0, -50.0),
    )?;
    let along_y = relief(
        k,
        p3(-250.0, -235.0, -110.0),
        p3(250.0, 235.0, -50.0),
        p3(-250.0, 0.0, -50.0),
        p3(250.0, 0.0, -50.0),
    )?;
    let plate = cut_each(k, stock, &[along_x, along_y])?;

    // The boss: a hexagon 100 across its flats (at x = ±50), 50 high, standing where NIST's
    // model has it, its corner on +y at y = 57.735; its foot's round of 5 mitred at its corners,
    // so it is what six slabs have in common, one to a flat, each the flat's section (the
    // plate's top, the round, the wall) extruded along the flat. Its top's edges are then
    // chamfered by 5.
    let centre = p3(0.0, 57.735 - 100.0 / 3f64.sqrt(), 0.0);
    let mut boss = None;
    for n in 0..6 {
        let a = (60.0 * n as f64).to_radians();
        let (out, along) = (v3(a.cos(), a.sin(), 0.0), v3(-a.sin(), a.cos(), 0.0));
        let slab = Path::new(centre - along * 100.0, out, up, (50.0, 50.0))
            .line((50.0, 5.0))
            .arc((55.0, 5.0), (55.0, 0.0))
            .line((-80.0, 0.0))
            .line((-80.0, 50.0))
            .line((50.0, 50.0))
            .extruded(k, along, 200.0)?;
        boss = Some(match boss {
            None => slab,
            Some(b) => common(k, b, slab)?,
        });
    }
    let boss = boss.ok_or("no boss")?;
    let rim = edges_at_height(k, boss, 50.0)?;
    let boss = chamfer(k, boss, &rim, ChamferSpec::EqualDistance(5.0))?;
    let with_boss = union(k, plate, boss)?;

    // Everything cut through: the ear holes (through the lugs too), the bridge's holes, the
    // window, the obround slot and the two side drills.
    let mut cuts = Vec::new();
    for (cx, cy) in [(325.0, 175.0), (-325.0, 175.0), (-325.0, -175.0), (325.0, -175.0)] {
        cuts.push(cylinder(k, p3(cx, cy, -110.0), up, 17.5, 120.0)?);
    }
    for (cx, cy) in [(160.0, 45.0), (-160.0, 45.0), (-160.0, -45.0), (160.0, -45.0)] {
        cuts.push(cylinder(k, p3(cx, cy, -60.0), up, 12.5, 70.0)?);
    }
    cuts.push(slot(k, [235.0, -25.0, 335.0, 25.0], 10.0)?);
    cuts.push(slot(k, [-345.0, -20.0, -225.0, 20.0], 20.0)?);
    cuts.extend(drill(k, 30.0)?);
    cuts.extend(drill(k, -30.0)?);
    cut_each(k, with_boss, &cuts)
}
