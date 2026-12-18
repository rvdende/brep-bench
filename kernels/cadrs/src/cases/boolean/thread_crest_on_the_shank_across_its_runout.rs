//! An M8 shank (turned: plain at radius 4 to z = 7.5, its core running out in a cone to the minor
//! radius r₁ = 4 − 5√3·1.25/16 at z = 10.625, the core to its flat end at 18.125) united with its
//! thread's ridge (pitch 1.25, the metric basic profile, right-handed, centred on
//! z = 1.25(k + φ/2π)) from z = 6.25 to 15.625, cut square at both.
use crate::bench::{common, union};
use crate::shared::thread::{ridge, turned_outline};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let (pitch, major) = (1.25, 4.0);
    let minor = major - 5.0 * 3f64.sqrt() * pitch / 16.0;
    let shank = turned_outline(
        k,
        &[[0.0, 0.0], [major, 0.0], [major, 7.5], [minor, 10.625], [minor, 18.125], [0.0, 18.125]],
    )?;
    // From its centre at z = 5 (k = 4), nine turns: past both cuts.
    let thread = ridge(k, pitch, major, minor, 5.0, 9.0)?;
    let span = turned_outline(k, &[[0.0, 6.25], [5.0, 6.25], [5.0, 15.625], [0.0, 15.625]])?;
    let thread = common(k, thread, span)?;
    union(k, shank, thread)
}
