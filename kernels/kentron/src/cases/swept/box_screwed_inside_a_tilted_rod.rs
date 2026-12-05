//! The rod and tunnel of `swept/box-screwed-inside-a-rod` turned rigidly about the origin so that
//! the rod's axis is w = (1, 2, 2)/3: the cylinder of radius 5 about the line through the origin
//! along w, from the origin to 20w, with a sealed helical tunnel inside it: everything the cube
//! 2.5 ≤ p·u ≤ 3.5, |p·v| ≤ 0.5, 2 ≤ p·w ≤ 3 passes through as it is carried along the screw about
//! that line, right-handed about w, rising 4 along w a turn, from a turn of 0° to 720°, cut;
//! u = (2, −2, 1)/3 and v = (2, 1, −2)/3.
//!
//! The box's sweep is kentron's cut by a sweep of a solid (`sweep::cut`, one screw), cut from the rod.
use crate::shared::swept::{tilted, tilted_direction};
use kentron::math::{Axis, Frame};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::sweep::{self, RigidMotion};
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let (u, w) = (tilted_direction(1.0, 0.0, 0.0), tilted_direction(0.0, 0.0, 1.0));
    let rod = Cylinder::new(5.0, 20.0).with_frame(Frame::new(tilted(0.0, 0.0, 0.0), w, u)).build(m)?;
    // the cube's edges along u, v and w (the frame's y is w × u = v), its corner 2.5u − 0.5v + 2w
    let block = Cuboid::new(1.0, 1.0, 1.0).with_frame(Frame::new(tilted(2.5, -0.5, 2.0), w, u)).build(m)?;
    let screw = RigidMotion::Screw { axis: Axis::new(tilted(0.0, 0.0, 0.0), w), lead: 4.0, from: 0.0, to: 2.0 * TAU };
    sweep::cut(m, rod, block, &screw)
}
