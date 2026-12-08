//! Two cylinders of radius 7.5 and length 30, united: one on the z axis from z = −15 to 15, the
//! other from (−10, −8, 5) along (6, 3, −1), askew to it, the two meeting only wall to wall.
use crate::solids::*;

pub fn build() -> R<Body> {
    let a = zcyl(0.0, 0.0, 7.5, -15.0, 15.0)?;
    let u = v3(6.0, 3.0, -1.0) * (1.0 / 46f64.sqrt());
    let b = solidcraft_kernel::cylinder(v3(-10.0, -8.0, 5.0), u, 7.5, 30.0)?;
    union(&a, &b)
}
