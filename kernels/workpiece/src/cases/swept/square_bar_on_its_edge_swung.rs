//! The solid a square bar fills as it is swung a quarter turn about an axis it faces with an edge.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let side = 2.0 * 2.0_f64.sqrt();
    let bar = setup(s.cube(
        [6.0, 0.0, 1.5],
        [side, side, 3.0],
        rotation_z(std::f64::consts::FRAC_PI_4),
    ))?;
    swung(&bar, 0.0, 90.0, "swept")
}
