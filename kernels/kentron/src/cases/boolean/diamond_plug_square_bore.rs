//! The box [-2, 2] × [-2, 2] × [0, 1] with the square bore [-1, 1] × [-1, 1] cut through it, fused
//! with the diamond prism on the corners (±3/2, 0), (0, ±3/2) over the same height: one solid with
//! four triangular openings through it.
use crate::bench::{p, v};
use crate::shared::fillet::prism;
use crate::Refusal;
use kentron::boolean;
use kentron::primitives::Cuboid;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let stock = Cuboid::from_corners(p(-2.0, -2.0, 0.0), p(2.0, 2.0, 1.0)).build(m)?;
    let bore = Cuboid::from_corners(p(-1.0, -1.0, 0.0), p(1.0, 1.0, 1.0)).build(m)?;
    let stock = boolean::difference(m, stock, bore)?;
    let diamond = [p(1.5, 0.0, 0.0), p(0.0, 1.5, 0.0), p(-1.5, 0.0, 0.0), p(0.0, -1.5, 0.0)];
    let plug = prism(m, &diamond, v(0.0, 0.0, 1.0))?;
    Ok(boolean::union(m, stock, plug)?)
}
