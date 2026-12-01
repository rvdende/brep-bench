//! A cylinder of radius 2 along x from −13 to 13, united with one of radius 5.5 parallel to y
//! from −13 to 13 on the axis x = 0, z = 7.499995: they overlap 5·10⁻⁶ deep about (0, 0, 2).
use crate::bench::{cylinder, p3, union, v3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let a = cylinder(k, p3(-13.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), 2.0, 26.0)?;
    let b = cylinder(k, p3(0.0, -13.0, 7.499995), v3(0.0, 1.0, 0.0), 5.5, 26.0)?;
    union(k, a, b)
}
