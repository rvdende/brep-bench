//! The common part of two cylinders of radius 3.5 and length 14 crossing at right angles: one
//! along x from −7 to 7, the other parallel to y from −7 to 7 on the axis x = 0, z = 0.0002.
use crate::bench::{common, cylinder, p3, v3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let a = cylinder(k, p3(-7.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), 3.5, 14.0)?;
    let b = cylinder(k, p3(0.0, -7.0, 0.0002), v3(0.0, 1.0, 0.0), 3.5, 14.0)?;
    common(k, a, b)
}
