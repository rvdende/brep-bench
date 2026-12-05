//! The rod and bar of `swept/spline-bar-screwed-through-rod`, ten times larger: a rod, the cylinder
//! of radius 50 about the z axis from z = 0 to z = 200, threaded by a bar whose section is the
//! closed uniform periodic cubic B-spline in the plane y = 0 through the control points (x, z)
//! (35, 0), (45, −15), (80, −15), (120, −10), (120, 10), (80, 15), (45, 15), carried from y = −80 to
//! y = 80, screwed about the z axis, right-handed, rising 60 a turn, from a turn of −90° to +1350°.
//! Everything the bar passes through, cut.
//!
//! The bar is the spline's face extruded; its sweep is kentron's sweep of a solid
//! (`sweep::solid`, one screw), cut from the rod.
use crate::bench::p;
use kentron::geometry::curve::{BSplineCurve, Curve};
use kentron::make;
use kentron::math::{Axis, Direction, Vector};
use kentron::primitives::Cylinder;
use kentron::sweep::{self, RigidMotion};
use kentron::topology::{Model, Shape};
use std::f64::consts::FRAC_PI_2;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let rod = Cylinder::new(50.0, 200.0).build(m)?;
    let xz = [(35.0, 0.0), (45.0, -15.0), (80.0, -15.0), (120.0, -10.0), (120.0, 10.0), (80.0, 15.0), (45.0, 15.0)];
    let poles = xz.iter().map(|&(x, z)| p(x, -80.0, z)).collect();
    let knots = (0..=xz.len()).map(|k| k as f64).collect();
    let section = BSplineCurve::try_new_periodic(poles, knots, vec![1; xz.len() + 1], 3)?;
    let edge = make::edge_from_curve(m, Curve::BSpline(section))?;
    let wire = make::wire(m, &[edge])?;
    let face = make::planar_face(m, wire)?;
    let bar = sweep::extrude(m, face, Vector::new(0.0, 160.0, 0.0))?.shape;
    let screw = RigidMotion::Screw { axis: Axis::new(p(0.0, 0.0, 0.0), Direction::Z), lead: 60.0, from: -FRAC_PI_2, to: 1350f64.to_radians() };
    sweep::cut(m, rod, bar, &screw)
}
