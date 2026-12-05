//! The rod and tunnel of `swept/box-screwed-inside-a-rod`, a hundred times larger: the cylinder of
//! radius 500 about the z axis from z = 0 to z = 2000, with a sealed helical tunnel inside it:
//! everything the box 250 ≤ x ≤ 350, |y| ≤ 50, 200 ≤ z ≤ 300 passes through as it is carried along
//! the screw about the z axis, right-handed, rising 400 a turn, from a turn of 0° to 720°, cut.
//!
//! The box's sweep is kentron's cut by a sweep of a solid (`sweep::cut`, one screw), cut from the rod.
use crate::bench::p;
use kentron::math::Axis;
use kentron::primitives::{Cuboid, Cylinder};
use kentron::sweep::{self, RigidMotion};
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let rod = Cylinder::new(500.0, 2000.0).build(m)?;
    let block = Cuboid::from_corners(p(250.0, -50.0, 200.0), p(350.0, 50.0, 300.0)).build(m)?;
    let screw = RigidMotion::Screw { axis: Axis::Z, lead: 400.0, from: 0.0, to: 2.0 * TAU };
    sweep::cut(m, rod, block, &screw)
}
