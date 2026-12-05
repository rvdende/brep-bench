//! A plate, the box from (−10, −10, 0) to (10, 10, 4), with an annular cut made right through it by
//! a core drill pushed along its own leaning axis.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 4.0])?;
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    let u = Point3::new(sin, 0.0, cos);
    // From 18 to 6 before (0, 0, 2) along u, between 1.5 and 2.5 from it.
    let start = Point3::new(0.0, 0.0, 2.0) - u * 18.0;
    let outer = rod_along(s, start.to_array(), u.to_array(), 12.0, 2.5)?;
    let inner = rod_along(s, (start - u).to_array(), u.to_array(), 14.0, 1.5)?;
    let tube = apply(Op::Cut, &outer, &inner)?;
    let cut = pushed(&tube, u * 24.0, "cut")?;
    apply(Op::Cut, &plate, &cut)
}
