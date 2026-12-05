//! A block, the box from (−3, −3, −3) to (3, 3, 3), with a sealed void inside it: everything the
//! cube from (−1, −1, −1) to (1, 1, 1) passes through as it turns a whole turn about its own long
//! diagonal, cut.
//!
//! kentron's cut by a sweep of a solid (`sweep::cut`, one whole turn about an axis through the cube). The
//! cones and the hyperboloid the cube's edges sweep are each swept several times over; kentron
//! takes each once.
use crate::bench::{d, p};
use kentron::math::Axis;
use kentron::primitives::Cuboid;
use kentron::sweep::{self, RigidMotion};
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let block = Cuboid::from_corners(p(-3.0, -3.0, -3.0), p(3.0, 3.0, 3.0)).build(m)?;
    let cube = Cuboid::from_corners(p(-1.0, -1.0, -1.0), p(1.0, 1.0, 1.0)).build(m)?;
    let diagonal = Axis::new(p(0.0, 0.0, 0.0), d(1.0, 1.0, 1.0));
    sweep::cut(m, block, cube, &RigidMotion::Turn { axis: diagonal, from: 0.0, to: TAU })
}
