//! #3DBenchy tumbled along a spline: the solid the boat of `integration/benchy` fills as it rolls,
//! pitches and yaws about (0, 0, 15) while that point is carried along a cubic Bézier curve.
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

/// Refused: the boat to tumble is `integration/benchy`'s, which cadrs refuses (it builds only a
/// likeness of it, not the original's 1385 faces), so there is no boat of the reference's to sweep.
pub fn build(_k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    Err(Refusal::from(
        "cadrs refuses integration/benchy (it builds only a likeness of #3DBenchy), so it has no boat to tumble",
    ))
}
