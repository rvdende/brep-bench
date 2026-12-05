//! The solid a torus fills as it tumbles: it turns about one axis while being watched from a frame
//! that turns about another.
use crate::prelude::*;
use crate::sweeps::*;

pub fn build(s: &mut Scene) -> Built {
    tumbled_torus(s, [3.0, 0.0, 2.0], 0.5, 0.25, (Point3::new(0.0, 0.5, 0.5), Point3::X), -1.0, (-75.0, 75.0))
}
