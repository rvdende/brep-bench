//! A plate from the origin to (14, 8, 4), drilled down through by holes of radius 1.25 at
//! (3.5, 4) and (10.5, 4), then cross-drilled along x by a bore of radius 1.4 on y = 4.5, z = 2
//! (a cylinder running past both ends).
use crate::bench::{block, cut_each, cylinder, p3, v3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let plate = block(k, p3(0.0, 0.0, 0.0), p3(14.0, 8.0, 4.0))?;
    let h1 = cylinder(k, p3(3.5, 4.0, -1.0), v3(0.0, 0.0, 1.0), 1.25, 6.0)?;
    let h2 = cylinder(k, p3(10.5, 4.0, -1.0), v3(0.0, 0.0, 1.0), 1.25, 6.0)?;
    let drilled = cut_each(k, plate, &[h1, h2])?;
    let bore = cylinder(k, p3(-1.0, 4.5, 2.0), v3(1.0, 0.0, 0.0), 1.4, 16.0)?;
    cut_each(k, drilled, &[bore])
}
