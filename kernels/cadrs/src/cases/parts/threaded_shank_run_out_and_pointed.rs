//! An M6 screw's shank 16 long (turned: plain at radius 3 to z = 0.5, its core running out to
//! the minor radius r₁ = 3 − 5√3/16 at z = 3, a 45° point from r₁ at 15.8 to r₁ − 0.2 at 16)
//! united with its thread's ridge (pitch 1, the metric basic profile, right-handed, centred on
//! z = k + 1/2 + φ/2π) from z = 0.5, cut off at the point by the cone through (r₁ − 0.2, 16) at
//! 45°.
use crate::bench::{common, union};
use crate::shared::thread::{ridge, turned_outline};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let (pitch, major) = (1.0, 3.0);
    let minor = major - 5.0 * 3f64.sqrt() / 16.0;
    let shank = turned_outline(
        k,
        &[
            [0.0, 0.0],
            [major, 0.0],
            [major, 0.5],
            [minor, 3.0],
            [minor, 15.8],
            [minor - 0.2, 16.0],
            [0.0, 16.0],
        ],
    )?;
    // From its centre at z = −0.5, eighteen turns: past both ends.
    let thread = ridge(k, pitch, major, minor, -0.5, 18.0)?;
    // Up from z = 0.5, inside the point's cone (ρ ≤ r₁ − 0.2 + 16 − z), within radius 4.
    let tip = minor - 0.2;
    let top = 16.0 - (4.0 - tip);
    let keep = turned_outline(k, &[[0.0, 0.5], [4.0, 0.5], [4.0, top], [tip, 16.0], [0.0, 16.0]])?;
    let thread = common(k, thread, keep)?;
    union(k, shank, thread)
}
