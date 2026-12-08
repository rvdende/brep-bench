//! A block from the origin to (10, 10, 30) less the cylinder of radius 5 along y through
//! (5, y, 30): the half-round groove takes the whole top and meets each side wall tangentially, two
//! knife edges of 0°, both rounded to radius 3.
//!
//! The groove is cadrs's cylinder primitive, run past both ends of the block and cut; both knife
//! edges are picked by the point at their middle and filleted in one Fillet feature.
use crate::bench::{block, cut, cylinder, p3, v3};
use crate::shared::fillet::fillet;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 30.0))?;
    let groove = cylinder(k, p3(5.0, -1.0, 30.0), v3(0.0, 1.0, 0.0), 5.0, 12.0)?;
    let grooved = cut(k, b, groove)?;
    let knives = k.edges_at(grooved, &[p3(0.0, 5.0, 30.0), p3(10.0, 5.0, 30.0)])?;
    fillet(k, grooved, &knives, 3.0)
}
