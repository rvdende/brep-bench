//! A plate, the box from (−15, −15, 0) to (15, 15, 4), with a hole punched through it by an
//! ellipsoid pushed aslant wholly through it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-15.0, -15.0, 0.0], [15.0, 15.0, 4.0])?;
    // The unit ball stretched by 3, 2 and 1.5 along x, y and z.
    let centre = Point3::new(-2.0, -1.5, -4.0);
    let round = ball(s, [0.0; 3], 1.0, ID)?;
    let stretch = Point3::new(3.0, 2.0, 1.5);
    let ellipsoid = given(round.mapped(&|p| p * stretch + centre, false, 3.0))?;
    let hole = pushed(&ellipsoid, Point3::new(4.0, 3.0, 12.0), "hole")?;
    apply(Op::Cut, &plate, &hole)
}
