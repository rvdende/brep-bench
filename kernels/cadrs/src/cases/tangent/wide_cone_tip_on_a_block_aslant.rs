//! The block from (−10, −10, −4) to (10, 10, 0), united with a solid cone standing on its apex
//! at the origin, its base a disc of radius 3 that is 3 along the axis (1, 0.3, 3).
use crate::bench::{block, cone, p3, union, v3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(-10.0, -10.0, -4.0), p3(10.0, 10.0, 0.0))?;
    let tip = cone(k, p3(0.0, 0.0, 0.0), v3(1.0, 0.3, 3.0), 0.0, 3.0, 3.0)?;
    union(k, b, tip)
}
