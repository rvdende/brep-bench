//! NIST's complex test case 4 modelled anew, every dimension read off NIST's model of it (the
//! STEP file beside the case), in millimetres:
//!
//! - the plate, z = 0 to 30, its outline the polygon (±250, 0), (±250, 400), (±175, 530),
//!   (±175, 780), its corners rounded 25;
//! - under it the boss, z = −40 to 0, its outline the plate's moved 55 in, its corners rounded
//!   13, its root on the plate and its bottom edge both rounded 5;
//! - under the boss two lugs, x = ±40 and y = 305 to 455 and 505 to 655, down to z = −90, their
//!   corners rounded 4 and their roots 4; each split by a slot 25 wide up to z = −65 and round
//!   above, a hole of radius 5 across it at y = 402.5 or 602.5, z = −78, and six holes of radius
//!   3.325 drilled 25 up from below at x = ±26.25;
//! - under the boss two tabs, x = 65 to 125 and their mirror image, from a half round of radius
//!   30 about (±95, 105) back to y = 225, their roots rounded 5, their undersides the plane
//!   leaning 22° up to the boss's bottom at y = 225; each with four holes square to it, 0, 30,
//!   65 and 95 along it from the round's centre: two of radius 5.1 drilled 30 deep, and two of
//!   radius 6 drilled 40 deep counterbored to radius 10 20 deep;
//! - into the boss from below two pockets up to z = −13.75 on the polygon (79, 273), (154, 273),
//!   (154, 338), (132, 403), (101, 403), (79, 338) and its mirror image, corners rounded 5, their
//!   ceilings' edges rounded 5 and their mouths chamfered 5; and a slot 50 wide up to
//!   z = −14.875 from the boss's side at y = 55 to its round end about (0, 205), its ceiling's
//!   edges rounded 2.5;
//! - into the plate from above two pockets down to z = 14.189 on the polygon (40, 87.702),
//!   (180, 87.702), (180, 379.3205030023), (115, 491.987169669), (115, 687.702), (40, 687.702)
//!   and its mirror image, corners rounded 5, their floors' edges rounded 5;
//! - and through the plate thirty holes of radius 7 countersunk 3 at 45°, and two holes of
//!   radius 6.05 drilled 15 up from below.
//!
//! Every drilled hole ends in a point of 118°. The slanting sides of the outlines all run 15
//! across to 26 along.
use crate::bench::{edge_through, p};
use crate::shared::parts::xz_plane;
use crate::Refusal;
use kentron::blend;
use kentron::boolean;
use kentron::make;
use kentron::math::{Axis, Direction, Frame, Point, Transform, Vector};
use kentron::modify::{self, TransformOptions};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::sketch::{self, Outcome, Step};
use kentron::sweep;
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

/// The prism from z = `z0` to `z1` of the polygon through `corners` (x, y), its corners
/// rounded by `radius` (kentron's rounding of a wire's corners, `blend::fillet_wire_2d`).
fn rounded_prism(m: &mut Model, corners: &[(f64, f64)], radius: f64, z0: f64, z1: f64) -> kentron::Result<Shape> {
    let mut sides = Vec::with_capacity(corners.len());
    for (i, &(x, y)) in corners.iter().enumerate() {
        let (u, w) = corners[(i + 1) % corners.len()];
        sides.push(make::edge_between(m, p(x, y, z0), p(u, w, z0))?);
    }
    let wire = make::wire(m, &sides)?;
    let wire = blend::fillet_wire_2d(m, wire, radius, None)?;
    let face = make::planar_face(m, wire)?;
    Ok(sweep::extrude(m, face, Vector::new(0.0, 0.0, z1 - z0))?.shape)
}

/// The polygon `corners` (x, y) and its mirror image in the plane x = 0.
fn mirrored(corners: &[(f64, f64)]) -> [Vec<(f64, f64)>; 2] {
    [corners.to_vec(), corners.iter().rev().map(|&(x, y)| (-x, y)).collect()]
}

/// The solid an outline (r, z) turns about the z axis.
fn turned(m: &mut Model, outline: &[(f64, f64)]) -> kentron::Result<Shape> {
    let mut steps = vec![Step::Start(outline[0].0, outline[0].1)];
    steps.extend(outline[1..].iter().map(|&(r, z)| Step::To(r, z)));
    let face = sketch::profile(m, xz_plane(0.0), &steps, Outcome::Face)?;
    Ok(sweep::revolve(m, face, Axis::Z, TAU)?.shape)
}

/// The length of a drill's 118° point on a hole of radius `r`.
fn point(r: f64) -> f64 {
    r / 59f64.to_radians().tan()
}

/// `tool` (built about the z axis) turned by `turn` about the x axis and moved to `at`.
fn placed(m: &mut Model, tool: Shape, turn: f64, at: Point) -> kentron::Result<Shape> {
    let motion = Transform::translation(at - Point::ORIGIN) * Transform::rotation(Axis::X, turn);
    modify::transform(m, tool, &motion, TransformOptions::default())
}

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    // The plate.
    let plate = rounded_prism(
        m,
        &[(-250.0, 0.0), (250.0, 0.0), (250.0, 400.0), (175.0, 530.0), (175.0, 780.0), (-175.0, 780.0), (-175.0, 530.0), (-250.0, 400.0)],
        25.0,
        0.0,
        30.0,
    )?;
    // The boss: the plate's outline moved 55 in (the slanting sides on 26x + 15y = c, c less
    // 55 times the root of 26² + 15²).
    let slant = 12500.0 - 55.0 * 901f64.sqrt();
    let on_slant = |x: f64| (slant - 26.0 * x) / 15.0;
    let boss_outline = [
        (-195.0, 55.0),
        (195.0, 55.0),
        (195.0, on_slant(195.0)),
        (120.0, on_slant(120.0)),
        (120.0, 725.0),
        (-120.0, 725.0),
        (-120.0, on_slant(120.0)),
        (-195.0, on_slant(195.0)),
    ];
    let boss = rounded_prism(m, &boss_outline, 13.0, -40.0, 5.0)?;
    let body = boolean::union(m, plate, boss)?;
    let rims = [edge_through(m, body, p(0.0, 55.0, 0.0))?, edge_through(m, body, p(0.0, 55.0, -40.0))?];
    let body = blend::fillet(m, body, &rims, 5.0)?;

    // The lugs, their roots rounded 4.
    let mut body = body;
    for y in [305.0, 505.0] {
        let lug = rounded_prism(m, &[(-40.0, y), (40.0, y), (40.0, y + 150.0), (-40.0, y + 150.0)], 4.0, -90.0, -39.0)?;
        body = boolean::union(m, body, lug)?;
    }
    let roots = [edge_through(m, body, p(0.0, 305.0, -40.0))?, edge_through(m, body, p(0.0, 505.0, -40.0))?];
    let body = blend::fillet(m, body, &roots, 4.0)?;

    // The tabs: each first a stadium running on past y = 225, its root rounded 5, then cut off
    // below the leaning plane through y = 225, z = −40.
    let lean = 22f64.to_radians();
    let mut body = body;
    for sx in [-1.0, 1.0] {
        let end = Cylinder::new(30.0, 71.0).with_frame(Frame::from_z(p(sx * 95.0, 105.0, -110.0), Direction::Z)).build(m)?;
        let far = Cylinder::new(30.0, 71.0).with_frame(Frame::from_z(p(sx * 95.0, 230.0, -110.0), Direction::Z)).build(m)?;
        let side = Cuboid::from_corners(p(sx * 95.0 - 30.0, 105.0, -110.0), p(sx * 95.0 + 30.0, 230.0, -39.0)).build(m)?;
        let tab = boolean::union(m, end, side)?;
        let tab = boolean::union(m, tab, far)?;
        body = boolean::union(m, body, tab)?;
    }
    let roots = [edge_through(m, body, p(65.0, 150.0, -40.0))?, edge_through(m, body, p(-65.0, 150.0, -40.0))?];
    let body = blend::fillet(m, body, &roots, 5.0)?;
    // Below the leaning plane, drawn in the plane x = −140 and run across both tabs.
    let below = |y: f64| -40.0 - (225.0 - y) * lean.tan();
    let yz = Frame::new(p(-140.0, 0.0, 0.0), Direction::X, Direction::Y);
    let wedge = [Step::Start(225.0, -40.0), Step::To(300.0, -40.0), Step::To(300.0, -130.0), Step::To(60.0, -130.0), Step::To(60.0, below(60.0))];
    let wedge = sketch::profile(m, yz, &wedge, Outcome::Face)?;
    let wedge = sweep::extrude(m, wedge, Vector::new(280.0, 0.0, 0.0))?.shape;
    let middle = Cuboid::from_corners(p(-50.0, 0.0, -140.0), p(50.0, 400.0, 0.0)).build(m)?;
    let wedge = boolean::difference(m, wedge, middle)?;
    let body = boolean::difference(m, body, wedge)?;

    // The pockets from below, their ceilings rounded, then their mouths chamfered.
    let mut body = body;
    for outline in mirrored(&[(79.0, 273.0), (154.0, 273.0), (154.0, 338.0), (132.0, 403.0), (101.0, 403.0), (79.0, 338.0)]) {
        let tool = rounded_prism(m, &outline, 5.0, -45.0, -13.75)?;
        let x = outline[0].0.signum() * 116.5;
        let top = edge_through(m, tool, p(x, 273.0, -13.75))?;
        let tool = blend::fillet(m, tool, &[top], 5.0)?;
        body = boolean::difference(m, body, tool)?;
        let mouth = edge_through(m, body, p(x, 273.0, -40.0))?;
        body = blend::chamfer(m, body, &[mouth], 5.0)?;
    }
    // The slot from below, its ceiling's edges rounded 2.5.
    let slot = {
        let run = Cuboid::from_corners(p(-25.0, 40.0, -45.0), p(25.0, 205.0, -14.875)).build(m)?;
        let end = Cylinder::new(25.0, 30.125).with_frame(Frame::from_z(p(0.0, 205.0, -45.0), Direction::Z)).build(m)?;
        let slot = boolean::union(m, run, end)?;
        let ceiling = edge_through(m, slot, p(25.0, 150.0, -14.875))?;
        blend::fillet(m, slot, &[ceiling], 2.5)?
    };
    let body = boolean::difference(m, body, slot)?;
    // The pockets from above, their floors rounded.
    let mut body = body;
    for outline in mirrored(&[(40.0, 87.702), (180.0, 87.702), (180.0, 379.3205030023), (115.0, 491.987169669), (115.0, 687.702), (40.0, 687.702)]) {
        let tool = rounded_prism(m, &outline, 5.0, 14.189, 35.0)?;
        let floor = edge_through(m, tool, p(outline[0].0.signum() * 110.0, 87.702, 14.189))?;
        let tool = blend::fillet(m, tool, &[floor], 5.0)?;
        body = boolean::difference(m, body, tool)?;
    }

    // The slots and holes, cut all at once.
    let mut cuts = Vec::new();
    for y in [305.0, 505.0] {
        let plane = Frame::new(p(0.0, y - 5.0, 0.0), Direction::NEG_Y, Direction::X);
        let steps = [
            Step::Start(-12.5, -95.0),
            Step::To(12.5, -95.0),
            Step::To(12.5, -65.0),
            Step::Heading(90.0),
            Step::Arc { radius: 12.5, angle: 180.0 },
        ];
        let clevis = sketch::profile(m, plane, &steps, Outcome::Face)?;
        cuts.push(sweep::extrude(m, clevis, Vector::new(0.0, 160.0, 0.0))?.shape);
        let across = Cylinder::new(5.0, 90.0).with_frame(Frame::from_z(p(-45.0, y + 97.5, -78.0), Direction::X)).build(m)?;
        cuts.push(across);
        for x in [-26.25, 26.25] {
            for dy in [30.0, 75.0, 120.0] {
                let hole = turned(m, &[(0.0, -91.0), (3.325, -91.0), (3.325, -65.0), (0.0, -65.0 + point(3.325))])?;
                cuts.push(placed(m, hole, 0.0, p(x, y + dy, 0.0))?);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        for (s, counterbored) in [(0.0, false), (30.0, true), (65.0, true), (95.0, false)] {
            let hole = if counterbored {
                turned(m, &[(0.0, -1.0), (10.0, -1.0), (10.0, 20.0), (6.0, 20.0), (6.0, 40.0), (0.0, 40.0 + point(6.0))])?
            } else {
                turned(m, &[(0.0, -1.0), (5.1, -1.0), (5.1, 30.0), (0.0, 30.0 + point(5.1))])?
            };
            let mouth = p(sx * 95.0, 105.0 + s * lean.cos(), below(105.0) + s * lean.sin());
            cuts.push(placed(m, hole, lean, mouth)?);
        }
    }
    let holes = [
        (35.0, 20.0), (110.0, 20.0), (185.0, 20.0), (230.0, 60.0), (230.0, 135.0), (230.0, 210.0), (230.0, 285.0),
        (230.0, 360.0), (207.0, 435.0), (169.0, 500.0), (155.0, 560.0), (155.0, 635.0), (155.0, 710.0), (110.0, 760.0),
        (35.0, 760.0),
    ];
    for (x, y) in holes {
        for sx in [-1.0, 1.0] {
            let hole = turned(m, &[(0.0, -1.0), (7.0, -1.0), (7.0, 27.0), (11.0, 31.0), (0.0, 31.0)])?;
            cuts.push(placed(m, hole, 0.0, p(sx * x, y, 0.0))?);
        }
    }
    for (x, y) in [(223.588, 25.0), (-148.588, 752.095)] {
        let dowel = turned(m, &[(0.0, -1.0), (6.05, -1.0), (6.05, 15.0), (0.0, 15.0 + point(6.05))])?;
        cuts.push(placed(m, dowel, 0.0, p(x, y, 0.0))?);
    }
    let cuts = boolean::union_all(m, &cuts)?;
    Ok(boolean::difference(m, body, cuts)?)
}
