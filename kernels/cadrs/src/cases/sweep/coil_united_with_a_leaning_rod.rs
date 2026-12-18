//! A coil (the disc of radius 0.5 about (7, 0, 0.75) in the plane y = 0 carried along a screw
//! about the z axis, right-handed, two turns rising 2.5 a turn, staying in the half-plane through
//! the axis) united with the rod of radius 2 from (2.5, −6.5, 0.5) 15 along (−1, 2.5, 1).
//!
//! The coil is cadrs's Screw feature of the disc; the rod a circle extruded.
use crate::bench::{cylinder, p3, union, v3};
use crate::shared::swept::z_axis;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Kernel, Loop, Plane, Profile, ScrewSpec};
use std::f64::consts::TAU;

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let disc = Profile::of(Plane::xz(0.0), vec![Loop::circle([7.0, 0.75], 0.5)]);
    let spec = ScrewSpec { axis: z_axis(), rise: 2.5 / TAU, angle: 2.0 * TAU };
    let coil = k.screw(&disc, &spec)?.first()?;
    let rod = cylinder(k, p3(2.5, -6.5, 0.5), v3(-1.0, 2.5, 1.0), 2.0, 15.0)?;
    union(k, coil, rod)
}
