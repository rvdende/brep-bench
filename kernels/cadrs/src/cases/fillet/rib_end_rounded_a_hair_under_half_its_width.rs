//! A rib, the block from the origin to (4, 8, 5), its end face y = 8's two upright edges rounded
//! to radius 1.99999995, 5·10⁻⁸ under half its width.
use crate::bench::{block, p3};
use crate::shared::fillet::fillet;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let rib = block(k, p3(0.0, 0.0, 0.0), p3(4.0, 8.0, 5.0))?;
    let a = k.edge_at(rib, p3(0.0, 8.0, 2.5))?;
    let b = k.edge_at(rib, p3(4.0, 8.0, 2.5))?;
    fillet(k, rib, &[a, b], 1.99999995)
}
