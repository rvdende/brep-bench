//! A block 10 × 10 × 30, its top cut away by a cylinder of radius 5 along y, tangent to the side
//! walls at their tops: the two knife edges it leaves chamfered by 3 on both faces, in a straight line from the edge.
use crate::shared::fillet::half_round_groove;
use crate::Refusal;
use kentron::blend;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let (grooved, knives) = half_round_groove(m)?;
    Ok(blend::chamfer(m, grooved, &knives, 3.0)?)
}
