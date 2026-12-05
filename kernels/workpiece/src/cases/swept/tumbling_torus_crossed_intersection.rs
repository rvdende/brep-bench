//! Make two swept solids A and B from the same torus: center (3, 0, 2), axis parallel to z, major
//! radius 1, tube radius 0.22, including its interior.
use crate::prelude::*;
use crate::sweeps::*;

pub fn build(s: &mut Scene) -> Built {
    // The two tumbles, the second the first with its second turn the other way.
    let line = tumble_line(45.0, 20.0, 0.7071);
    let a = tumbled_torus(s, [3.0, 0.0, 2.0], 0.22, 0.7, line, -1.0, (-100.0, 100.0))?;
    let b = tumbled_torus(s, [3.0, 0.0, 2.0], 0.22, 0.7, line, 1.0, (-100.0, 100.0))?;
    apply(Op::Intersect, &a, &b)
}
