//! The initial torus is centered at (3, 0, 2), with axis parallel to z, major radius 1 and tube
//! radius 0.22. The major radius is the radius of the circle through the tube's centers. It is a
//! ring torus, including its interior.
use crate::prelude::*;
use crate::sweeps::*;

pub fn build(s: &mut Scene) -> Built {
    tumbled_torus(s, [3.0, 0.0, 2.0], 0.22, 0.7, tumble_line(45.0, 20.0, 0.7071), -1.0, (-100.0, 100.0))
}
