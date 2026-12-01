//! A block from the origin to (10, 6, 4), united with a copy whose faces each stand a hair off
//! its own (10⁻⁸ to 10⁻⁵, some out and some in).
use crate::bench::{block, p3, union};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let a = block(k, p3(0.0, 0.0, 0.0), p3(10.0, 6.0, 4.0))?;
    let b = block(k, p3(-1e-7, 2e-7, -1e-5), p3(10.0 + 1e-6, 6.0 - 1e-8, 4.0 + 5e-8))?;
    union(k, a, b)
}
