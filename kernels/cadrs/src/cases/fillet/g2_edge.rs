//! The box from the origin to (20, 10, 10), the edge where its top meets its end x = 20 blended
//! curvature-continuously, 3 from the edge on each face.
//!
//! cadrs's Fillet with a curvature (G2) section of magnitude 0.8, size 3: its quintic's inner
//! poles lie 0.4 and 0.8 of the way from each contact to the corner, which is the quartic of the
//! case (contact, halfway, corner, halfway, contact) raised to degree five.
use crate::bench::{block, p3};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, FilletProfile, FilletSpec, Kernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(0.0, 0.0, 0.0), p3(20.0, 10.0, 10.0))?;
    let edge = k.edge_at(b, p3(20.0, 5.0, 10.0))?;
    let spec = FilletSpec {
        profile: FilletProfile::Curvature { magnitude: 0.8 },
        ..FilletSpec::radius(3.0)
    };
    Ok(k.fillet_with(b, &[edge], &spec)?.first()?)
}
