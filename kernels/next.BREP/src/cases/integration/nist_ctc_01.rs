//! NIST's Complex Test Case 1, built from its features with the dimensions read off the reference:
//! a plate 50 thick (z = −50 to 0) on a dog-bone outline, a lug under each of its four ears down
//! to z = −100, a hexagonal boss on top, and the holes, slots and side drills cut through it.
//!
//! The outline is extruded the whole 100, and the underside is then relieved back to z = −50
//! everywhere but under the ears by two bars with rounded upper edges (one along x between
//! y = ±125, one along y between x = ±250): their rounds are the lugs' root fillets of radius 10,
//! mitred where the two bars cross at a lug's corner and ending on the curved waist walls. The
//! boss is a hexagon 100 across its flats and 50 tall, its top edges chamfered by 5 and its foot
//! filleted by 5: what six slabs, one to a flat, have in common.
use crate::solids::outline::Chain;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{
    boolean_operation, boolean_operation_nary, extrude_profile_brep, make_arc,
    make_cylinder_brep, make_line, revolve_profile_brep, BooleanOperation, BooleanOptions,
    BrepSolid, NurbsCurve, Vec3,
};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// A piece of the outline: a straight run to a point, or the shorter arc about a centre to one.
enum Piece {
    L(f64, f64),
    A((f64, f64), f64, f64),
}
use Piece::{A, L};

/// The plate's outline from (−350, 225), as NIST's top face runs it.
fn outline() -> Result<Chain, Refusal> {
    // A notch's root circle (radius 10 about (±110, −95)) meets its 60° walls at x = 110 ± 10 cos 30°,
    // y = −90, and the walls reach the edge y = −125 a further 35/√3 out.
    let near = 110.0 - 10.0 * (PI / 6.0).cos();
    let far = 110.0 + 10.0 * (PI / 6.0).cos();
    let run = 35.0 / 3f64.sqrt();
    let pieces = [
        A((-350.0, 175.0), -400.0, 175.0),
        L(-400.0, -175.0),
        A((-350.0, -175.0), -350.0, -225.0),
        L(-300.0, -225.0),
        A((-300.0, -175.0), -250.0, -175.0),
        L(-250.0, -150.0),
        A((-225.0, -150.0), -225.0, -125.0),
        L(-far - run, -125.0),
        L(-far, -90.0),
        A((-110.0, -95.0), -near, -90.0),
        L(-near + run, -125.0),
        L(near - run, -125.0),
        L(near, -90.0),
        A((110.0, -95.0), far, -90.0),
        L(far + run, -125.0),
        L(225.0, -125.0),
        A((225.0, -150.0), 250.0, -150.0),
        L(250.0, -175.0),
        A((300.0, -175.0), 300.0, -225.0),
        L(350.0, -225.0),
        A((350.0, -175.0), 400.0, -175.0),
        L(400.0, 175.0),
        L(350.0, 225.0),
        L(300.0, 225.0),
        A((300.0, 175.0), 250.0, 175.0),
        L(250.0, 150.0),
        A((225.0, 150.0), 225.0, 125.0),
        L(192.5, 125.0),
        L(192.5, 110.0),
        A((182.5, 110.0), 182.5, 100.0),
        L(117.5, 100.0),
        A((117.5, 110.0), 107.5, 110.0),
        L(107.5, 125.0),
        L(-107.5, 125.0),
        L(-107.5, 110.0),
        A((-117.5, 110.0), -117.5, 100.0),
        L(-182.5, 100.0),
        A((-182.5, 110.0), -192.5, 110.0),
        L(-192.5, 125.0),
        L(-225.0, 125.0),
        A((-225.0, 150.0), -250.0, 150.0),
        L(-250.0, 175.0),
        A((-300.0, 175.0), -300.0, 225.0),
        L(-350.0, 225.0),
    ];
    let mut chain = Chain::new();
    let mut at = (-350.0, 225.0);
    for piece in pieces {
        match piece {
            L(x, y) => {
                chain.line(at, (x, y))?;
                at = (x, y);
            }
            A(c, x, y) => {
                let (u, v) = ((at.0 - c.0, at.1 - c.1), (x - c.0, y - c.1));
                let ccw = u.0 * v.1 - u.1 * v.0 > 0.0;
                chain.arc(c, u.0.hypot(u.1), u.1.atan2(u.0), v.1.atan2(v.0), ccw)?;
                at = (x, y);
            }
        }
    }
    Ok(chain)
}

/// A relief bar: the section from `-half` to `half` across `across`, from z = −110 up to
/// z = −50, its two upper edges rounded by 10, at `foot` and extruded `length` along `along`.
fn relief_bar(foot: Vec3, across: Vec3, along: Vec3, half: f64, length: f64) -> Result<BrepSolid, Refusal> {
    let z = p(0.0, 0.0, 1.0);
    let at = |a: f64, h: f64| foot.add(across.scale(a)).add(z.scale(h));
    let section: Vec<NurbsCurve> = vec![
        make_line(at(-half, -110.0), at(half, -110.0))?,
        make_line(at(half, -110.0), at(half, -60.0))?,
        make_arc(at(half - 10.0, -60.0), across, z, 10.0, 0.0, FRAC_PI_2)?,
        make_line(at(half - 10.0, -50.0), at(-half + 10.0, -50.0))?,
        make_arc(at(-half + 10.0, -60.0), across, z, 10.0, FRAC_PI_2, PI)?,
        make_line(at(-half, -60.0), at(-half, -110.0))?,
    ];
    Ok(extrude_profile_brep(&section, along, length)?)
}

/// A closed chain of lines and arcs at height `z`, extruded `depth` down: a slot's cutter.
fn slot(pieces: &[(Option<(f64, f64)>, (f64, f64), (f64, f64))], z: f64, depth: f64) -> Result<BrepSolid, Refusal> {
    let (x, y) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0));
    let mut curves = Vec::new();
    for &(centre, from, to) in pieces {
        match centre {
            None => curves.push(make_line(p(from.0, from.1, z), p(to.0, to.1, z))?),
            Some(c) => {
                // anticlockwise from `from` to `to`
                let a = (from.1 - c.1).atan2(from.0 - c.0);
                let mut b = (to.1 - c.1).atan2(to.0 - c.0);
                while b <= a {
                    b += TAU;
                }
                let r = (from.0 - c.0).hypot(from.1 - c.1);
                curves.push(make_arc(p(c.0, c.1, z), x, y, r, a, b)?);
            }
        }
    }
    Ok(extrude_profile_brep(&curves, p(0.0, 0.0, -1.0), depth)?)
}

/// A side drill of radius 10 along +y from y = −135 to its shoulder at y = −80, with a 118° point.
fn drill(x: f64) -> Result<BrepSolid, Refusal> {
    let tip = -80.0 + 10.0 / 59f64.to_radians().tan();
    let at = |r: f64, y: f64| p(x + r, y, -25.0);
    let section = [
        make_line(at(0.0, -135.0), at(10.0, -135.0))?,
        make_line(at(10.0, -135.0), at(10.0, -80.0))?,
        make_line(at(10.0, -80.0), at(0.0, tip))?,
        make_line(at(0.0, tip), at(0.0, -135.0))?,
    ];
    Ok(revolve_profile_brep(&section, p(x, 0.0, -25.0), p(0.0, 1.0, 0.0), TAU)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let (x, y, z) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), p(0.0, 0.0, 1.0));
    let stock = extrude_profile_brep(&outline()?.curves, z.scale(-1.0), 100.0)?;
    // The underside, relieved to z = −50 everywhere but under the ears.
    let relieved = boolean_operation_nary(
        &[
            stock,
            relief_bar(p(-410.0, 0.0, 0.0), y, x, 125.0, 820.0)?,
            relief_bar(p(0.0, -235.0, 0.0), x, y, 250.0, 470.0)?,
        ],
        BooleanOperation::Subtract,
    )?;

    // The boss with its chamfer and foot fillet, as what six slabs have in common: each is one
    // flat's section (the foot round of radius 5 from the plate's top, the wall 50 from the axis,
    // the chamfer of 5 at the top) extruded along the flat, so the rounds and the chamfers mitre
    // where neighbouring slabs cross. It stands on the plate's top.
    let mut slabs = Vec::new();
    for k in 0..6 {
        let a = k as f64 * TAU / 6.0;
        let (out, along) = (p(a.cos(), a.sin(), 0.0), p(-a.sin(), a.cos(), 0.0));
        let at = |d: f64, h: f64| out.scale(d).add(z.scale(h)).sub(along.scale(100.0));
        let section = [
            make_line(at(50.0, 45.0), at(50.0, 5.0))?,
            make_arc(at(55.0, 5.0), out, z, 5.0, PI, 1.5 * PI)?,
            make_line(at(55.0, 0.0), at(-80.0, 0.0))?,
            make_line(at(-80.0, 0.0), at(-80.0, 50.0))?,
            make_line(at(-80.0, 50.0), at(45.0, 50.0))?,
            make_line(at(45.0, 50.0), at(50.0, 45.0))?,
        ];
        slabs.push(extrude_profile_brep(&section, along, 200.0)?);
    }
    let boss = boolean_operation_nary(&slabs, BooleanOperation::Intersect)?;
    let with_boss = boolean_operation(&relieved, &boss, BooleanOperation::Union, &BooleanOptions::default())?;

    // Everything cut through: the ear holes (through the lugs too), the plate holes, the two
    // slots and the two side drills.
    let mut parts = vec![with_boss];
    for (cx, cy) in [(325.0, 175.0), (-325.0, 175.0), (-325.0, -175.0), (325.0, -175.0)] {
        parts.push(make_cylinder_brep(p(cx, cy, -110.0), z, 17.5, 120.0)?);
    }
    for (cx, cy) in [(160.0, 45.0), (-160.0, 45.0), (-160.0, -45.0), (160.0, -45.0)] {
        parts.push(make_cylinder_brep(p(cx, cy, -60.0), z, 12.5, 70.0)?);
    }
    // The rounded rectangle x = 235..335, y = −25..25, corners of radius 10.
    parts.push(slot(
        &[
            (None, (245.0, -25.0), (325.0, -25.0)),
            (Some((325.0, -15.0)), (325.0, -25.0), (335.0, -15.0)),
            (None, (335.0, -15.0), (335.0, 15.0)),
            (Some((325.0, 15.0)), (335.0, 15.0), (325.0, 25.0)),
            (None, (325.0, 25.0), (245.0, 25.0)),
            (Some((245.0, 15.0)), (245.0, 25.0), (235.0, 15.0)),
            (None, (235.0, 15.0), (235.0, -15.0)),
            (Some((245.0, -15.0)), (235.0, -15.0), (245.0, -25.0)),
        ],
        10.0,
        70.0,
    )?);
    // The obround x = −345..−225, y = −20..20.
    parts.push(slot(
        &[
            (None, (-325.0, -20.0), (-245.0, -20.0)),
            (Some((-245.0, 0.0)), (-245.0, -20.0), (-245.0, 20.0)),
            (None, (-245.0, 20.0), (-325.0, 20.0)),
            (Some((-325.0, 0.0)), (-325.0, 20.0), (-325.0, -20.0)),
        ],
        10.0,
        70.0,
    )?);
    parts.push(drill(30.0)?);
    parts.push(drill(-30.0)?);
    Ok(boolean_operation_nary(&parts, BooleanOperation::Subtract)?)
}
