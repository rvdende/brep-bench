//! #3DBenchy tumbled along a spline: the solid the boat of `integration/benchy` fills as it rolls,
//! pitches and yaws about (0, 0, 15) while that point is carried along a cubic Bézier curve.
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

/// Refused: cadrs's runner does not sweep the boat yet.
pub fn build(_k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    Err(Refusal::from("cadrs's runner does not sweep the boat of integration/benchy yet"))
}
