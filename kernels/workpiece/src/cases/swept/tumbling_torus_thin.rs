//! The initial torus is centered at (3, 0, 2), with axis parallel to z, major radius 1 and tube
//! radius 0.015. The major radius is the radius of the circle through the tube's centers. It is a
//! ring torus, including its interior.
use crate::prelude::*;
use crate::sweeps::*;

pub fn build(s: &mut Scene) -> Built {
    tumbled_torus(s, [3.0, 0.0, 2.0], 0.015, 0.25, tumble_line(45.0, 0.0, 0.5f64.sqrt()), -1.0, (-75.0, 75.0))
}
