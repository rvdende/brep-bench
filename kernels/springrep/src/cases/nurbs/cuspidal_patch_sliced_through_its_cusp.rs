//! The block from the floor up to a cubic Bézier patch that runs on to a cusp a hundredth past
//! the top face, its top the patch trimmed to 11/20 ≤ u ≤ 1; the part on or below the plane
//! z = 11y/10, which passes through the cusp.
use springrep::boolean::split;
use springrep::math::Vec3;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::nurbs::{ribbon, trimmed_prism};

pub fn build() -> Result<Brep, String> {
    let patch = ribbon(&[1., -1. / 3., -1. / 3., 1.], &[-0.5, 1.5, -0.5, 1.5])?;
    let block = trimmed_prism(patch, (0.55, 1.), (0., 1.), 0., "block")?;
    let (_, below) = split(&block, Vec3::ZERO, Vec3::new(0., -1.1, 1.)).map_err(e)?;
    Ok(below)
}
