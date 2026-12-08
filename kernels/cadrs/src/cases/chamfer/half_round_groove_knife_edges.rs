//! A block from the origin to (10, 10, 30) less the cylinder of radius 5 along y through
//! (5, y, 30): the half-round groove takes the whole top and meets each side wall tangentially, two
//! knife edges of 0°, both chamfered 3 on both faces, each distance in a straight line from the edge.
//!
//! The groove is cadrs's cylinder primitive, run past both ends of the block and cut; both knife
//! edges are picked by the point at their middle and chamfered in one Chamfer feature of two
//! distances, measured along each face (`ChamferMeasure::Offset`): 3 down the wall, and round the
//! groove the arc 5·2·asin(3/10) whose chord is 3.
use crate::bench::{block, cut, cylinder, p3, v3};
use crate::shared::chamfer::chamfer_with;
use crate::Refusal;
use cadrs_kernel::{BodyId, ChamferOpts, ChamferSpec, DefaultKernel, Pick};

const RADIUS: f64 = 5.0;
const DISTANCE: f64 = 3.0;

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 30.0))?;
    let groove = cylinder(k, p3(5.0, -1.0, 30.0), v3(0.0, 1.0, 0.0), RADIUS, 12.0)?;
    let grooved = cut(k, b, groove)?;
    let knives = k.edges_at(grooved, &[p3(0.0, 5.0, 30.0), p3(10.0, 5.0, 30.0)])?;
    // The arc round the groove whose chord from the edge is DISTANCE.
    let round_groove = RADIUS * 2.0 * (DISTANCE / (2.0 * RADIUS)).asin();
    // The first distance on each edge's first face, the wall.
    let opts = ChamferOpts::new(ChamferSpec::TwoDistances(DISTANCE, round_groove));
    chamfer_with(k, grooved, &knives, &opts)
}
