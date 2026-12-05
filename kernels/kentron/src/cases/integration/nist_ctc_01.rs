//! NIST's Complex Test Case 1, a machined plate, modelled anew in kentron from the numbers of
//! NIST's drawing (read off the reference's STEP file while writing this, nothing read at run
//! time), as a CAD user builds it:
//!
//! - The plate's outline, drawn by the pen on the plane z = 0: a dog-bone 800 by 450 whose ends
//!   (x beyond ±250) have their corners rounded to 50, but for the one at (400, 225), chamfered
//!   50 at 45°; its waist 250 wide (y = ±125), the waist's corners rounded inside to 25. Its
//!   lower edge has two V notches 50 deep at x = ±110, their sides at 60° and their root rounded
//!   to 10; its upper edge two notches 85 wide and 25 deep, from x = ±107.5 to ±192.5, their
//!   inner corners rounded to 10. The outline is extruded from z = −100 to 0.
//! - Pockets cut from below to z = −50: the waist (|x| < 250) and the band |y| < 125 between the
//!   lugs, leaving four lugs 50 deep under the ends' corners. The lugs' roots, where their inner
//!   walls meet the plate's underside, are rounded to 10, the rounds ending on the waist's curved
//!   walls.
//! - A hexagonal boss 100 across its flats on the top, 50 high, its top edges chamfered 5
//!   (kentron's chamfer) and its root rounded to 5.
//!
//! The two chains of rounds are built by Booleans, not kentron's fillet: each chain turns round a
//! sharp outside corner (a lug's, the boss's), where the two rounds are mitred, and kentron's
//! fillet does not yet join rounds at a corner (it stops each at the edge's end with a flat cap).
//! Each round is the band beside its walls less the cylinder the rolling ball's centre line
//! bounds, which is the same solid. (Flagged in `workarounds.toml`.)
//! - Holes right through: four of diameter 25 at (±160, ±45), four of diameter 35 at
//!   (±325, ±175) through the lugs, a slot 40 wide from x = −325 to −245 with round ends, and a
//!   slot 100 by 50 from x = 235 to 335 with its corners rounded to 10.
//! - Two drills into the waist's lower wall at x = ±30, z = −25: diameter 20, 45 deep, with a
//!   118° point.
use crate::bench::{d, edge_through, p, v};
use crate::Refusal;
use kentron::blend;
use kentron::boolean;
use kentron::math::{Axis, Direction, Frame};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::sketch::{self, Outcome, Step};
use kentron::sweep;
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

/// A drawing's plane parallel to the xy plane at height `z`.
fn level(z: f64) -> Frame {
    Frame::new(p(0.0, 0.0, z), Direction::Z, Direction::X)
}

/// The prism the pen's closed outline `steps` (on the plane z = `bottom`) sweeps up to `top`.
fn prism(m: &mut Model, steps: &[Step], bottom: f64, top: f64) -> kentron::Result<Shape> {
    let face = sketch::profile(m, level(bottom), steps, Outcome::Face)?;
    Ok(sweep::extrude(m, face, v(0.0, 0.0, top - bottom))?.shape)
}

/// The plate's outline, anticlockwise from (−350, −225).
fn outline() -> Vec<Step> {
    use Step::{Arc, Forward, Heading, Start, To};
    let half_v = 50.0 * 30f64.to_radians().tan(); // a V notch's half width at its mouth
    let v_side = 50.0 / 60f64.to_radians().sin() - 10.0 / 30f64.to_radians().tan(); // to its root's round
    let v_notch = |at: f64| {
        vec![To(at - half_v, -125.0), Heading(60.0), Forward(v_side), Arc { radius: -10.0, angle: 120.0 }, Forward(v_side)]
    };
    let mut steps = vec![Start(-350.0, -225.0), To(-300.0, -225.0), Arc { radius: 50.0, angle: 90.0 }, To(-250.0, -150.0),
        Arc { radius: -25.0, angle: 90.0 }];
    steps.extend(v_notch(-110.0));
    steps.extend(v_notch(110.0));
    steps.extend([To(225.0, -125.0), Arc { radius: -25.0, angle: 90.0 }, To(250.0, -175.0), Arc { radius: 50.0, angle: 90.0 },
        To(350.0, -225.0), Arc { radius: 50.0, angle: 90.0 }, To(400.0, 175.0), To(350.0, 225.0), To(300.0, 225.0),
        Arc { radius: 50.0, angle: 90.0 }, To(250.0, 150.0), Arc { radius: -25.0, angle: 90.0 }]);
    for (outer, inner) in [(192.5, 107.5), (-107.5, -192.5)] {
        let corner = if outer > 0.0 { 117.5 } else { -182.5 };
        steps.extend([To(outer, 125.0), To(outer, 110.0), Arc { radius: -10.0, angle: 90.0 }, To(corner, 100.0),
            Arc { radius: -10.0, angle: 90.0 }, To(inner, 125.0)]);
    }
    steps.extend([To(-225.0, 125.0), Arc { radius: -25.0, angle: 90.0 }, To(-250.0, 175.0), Arc { radius: 50.0, angle: 90.0 },
        To(-350.0, 225.0), Arc { radius: 50.0, angle: 90.0 }, To(-400.0, -175.0), Arc { radius: 50.0, angle: 90.0 }]);
    steps
}

/// A drill of `radius` along +y from y = `from`, its body to y = `to` and then its point, a cone
/// of half-angle `half_angle`°, about the line x = `x`, z = `z`.
fn drill(m: &mut Model, x: f64, z: f64, radius: f64, from: f64, to: f64, half_angle: f64) -> kentron::Result<Shape> {
    use Step::{Start, To};
    // The half section in the plane z = `z`, u along y and v out from the axis along x.
    let plane = Frame::new(p(x, 0.0, z), Direction::NEG_Z, Direction::Y);
    let tip = to + radius / half_angle.to_radians().tan();
    let half = [Start(from, 0.0), To(from, radius), To(to, radius), To(tip, 0.0)];
    let face = sketch::profile(m, plane, &half, Outcome::Face)?;
    Ok(sweep::revolve(m, face, Axis::new(p(x, 0.0, z), Direction::Y), TAU)?.shape)
}

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    use Step::{Arc, Start, To};
    let slab = prism(m, &outline(), -100.0, 0.0)?;
    let band = Cuboid::from_corners(p(-450.0, -125.0, -110.0), p(450.0, 125.0, -50.0)).build(m)?;
    let waist = Cuboid::from_corners(p(-250.0, -250.0, -110.0), p(250.0, 250.0, -50.0)).build(m)?;
    let pockets = boolean::union(m, band, waist)?;
    let plate = boolean::difference(m, slab, pockets)?;

    // The lugs' roots, rounded to 10 along each lug's inner wall y = ±125 and along its wall
    // x = ±250 as far as the waist's round, the two rounds mitred round the lug's corner: the
    // L-shaped band 10 wide beside the two walls, under the plate, less the cylinders of the
    // rounds (each rolled on past the corner, so that there each cuts what lies nearer the
    // other's wall) and trimmed to the plate's outline.
    let mut rounds = Vec::new();
    for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let along_x = Cuboid::from_corners(p(sx * 240.0, sy * 115.0, -60.0), p(sx * 400.0, sy * 125.0, -50.0)).build(m)?;
        let along_y = Cuboid::from_corners(p(sx * 240.0, sy * 115.0, -60.0), p(sx * 250.0, sy * 200.0, -50.0)).build(m)?;
        let band = boolean::union(m, along_x, along_y)?;
        let x_axis = Frame::from_z(p(sx * 450.0, sy * 115.0, -60.0), Direction::new(-sx, 0.0, 0.0));
        let y_axis = Frame::from_z(p(sx * 240.0, sy * 100.0, -60.0), Direction::new(0.0, sy, 0.0));
        let rolled = [Cylinder::new(10.0, 300.0).with_frame(x_axis).build(m)?, Cylinder::new(10.0, 150.0).with_frame(y_axis).build(m)?];
        let rolled = boolean::union_all(m, &rolled)?;
        let round = boolean::difference(m, band, rolled)?;
        rounds.push(boolean::intersection(m, round, slab)?);
    }

    // The hexagonal boss, 50 from its axis to each flat, its corners on the y axis, its top
    // edges chamfered 5.
    let hexagon = |apothem: f64| -> Vec<Step> {
        let corner = apothem / 30f64.to_radians().cos();
        std::iter::once(Start(0.0, corner))
            .chain((1..6).map(|k| {
                let a = (90.0 + 60.0 * k as f64).to_radians();
                To(corner * a.cos(), corner * a.sin())
            }))
            .collect()
    };
    let boss = prism(m, &hexagon(50.0), 0.0, 50.0)?;
    let top = (0..6)
        .map(|k| {
            let a = (60.0 * k as f64).to_radians();
            edge_through(m, boss, p(50.0 * a.cos(), 50.0 * a.sin(), 50.0))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let boss = blend::chamfer(m, boss, &top, 5.0)?;
    // Its root rounded to 5, the rounds mitred at its corners: the hexagonal ring 5 wide round
    // it on the plate, 5 high, less the cylinder of each side's round.
    let ring = prism(m, &hexagon(55.0), 0.0, 5.0)?;
    let inside = prism(m, &hexagon(50.0), -1.0, 6.0)?;
    let mut rolled = vec![inside];
    for k in 0..6 {
        let a = (60.0 * k as f64).to_radians();
        let start = p(55.0 * a.cos() + 50.0 * a.sin(), 55.0 * a.sin() - 50.0 * a.cos(), 5.0);
        let along = d(-a.sin(), a.cos(), 0.0);
        rolled.push(Cylinder::new(5.0, 100.0).with_frame(Frame::from_z(start, along)).build(m)?);
    }
    let rolled = boolean::union_all(m, &rolled)?;
    rounds.push(boolean::difference(m, ring, rolled)?);

    let mut solids = vec![plate, boss];
    solids.extend(rounds);
    let part = boolean::union_all(m, &solids)?;

    // Everything cut right through, and the drills.
    let mut cuts = Vec::new();
    for (x, y, radius, bottom) in [(160.0, 45.0, 12.5, -60.0), (325.0, 175.0, 17.5, -110.0)] {
        for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let axis = Frame::from_z(p(sx * x, sy * y, bottom), Direction::Z);
            cuts.push(Cylinder::new(radius, 20.0 - bottom).with_frame(axis).build(m)?);
        }
    }
    let round_slot = [Start(-325.0, -20.0), To(-245.0, -20.0), Arc { radius: 20.0, angle: 180.0 }, To(-325.0, 20.0),
        Arc { radius: 20.0, angle: 180.0 }];
    cuts.push(prism(m, &round_slot, -60.0, 10.0)?);
    let square_slot = [Start(245.0, -25.0), To(325.0, -25.0), Arc { radius: 10.0, angle: 90.0 }, To(335.0, 15.0),
        Arc { radius: 10.0, angle: 90.0 }, To(245.0, 25.0), Arc { radius: 10.0, angle: 90.0 }, To(235.0, -15.0),
        Arc { radius: 10.0, angle: 90.0 }];
    cuts.push(prism(m, &square_slot, -60.0, 10.0)?);
    for x in [-30.0, 30.0] {
        cuts.push(drill(m, x, -25.0, 10.0, -135.0, -80.0, 59.0)?);
    }
    let cuts = boolean::union_all(m, &cuts)?;
    Ok(boolean::difference(m, part, cuts)?)
}
