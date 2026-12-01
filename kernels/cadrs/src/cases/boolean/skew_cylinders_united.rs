//! Two cylinders of radius 7.5 and length 30, united: one on the z axis from z = −15 to 15, the
//! other from (−10, −8, 5) 30 along (6, 3, −1), askew to it.
use crate::bench::{cylinder, p3, union, v3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let a = cylinder(k, p3(0.0, 0.0, -15.0), v3(0.0, 0.0, 1.0), 7.5, 30.0)?;
    let b = cylinder(k, p3(-10.0, -8.0, 5.0), v3(6.0, 3.0, -1.0), 7.5, 30.0)?;
    union(k, a, b)
}
