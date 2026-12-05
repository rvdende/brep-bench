//! The initial torus is centered at (2.02, 0, 1), with axis parallel to z, major radius 1 and tube
//! radius 0.08. The major radius is the radius of the circle through the tube's centers. It is a
//! ring torus, including its interior.
use crate::prelude::*;
use crate::sweeps::*;

pub fn build(s: &mut Scene) -> Built {
    tumbled_torus(s, [2.02, 0.0, 1.0], 0.08, 1.01, tumble_line(1.0, 89.0, 0.0), -1.0, (-180.0, 180.0))
}
