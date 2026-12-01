//! A solid cone, its apex at the origin and its base a disc of radius 5 that is 8 along the axis
//! (1, −0.3, 6), united with the ball of radius 2 about (0, 0, −2): they touch at the origin.
use crate::bench::{ball, cone, p3, union, v3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let tip = cone(k, p3(0.0, 0.0, 0.0), v3(1.0, -0.3, 6.0), 0.0, 5.0, 8.0)?;
    let b = ball(k, p3(0.0, 0.0, -2.0), 2.0)?;
    union(k, tip, b)
}
