//! The block from the floor up to the bicubic Bézier patch z = 1/2 + ∛(xy), singular at (0, 0,
//! 1/2) alone, its top the patch trimmed to 11/20 ≤ u, v ≤ 1; the part where
//! −x + y + z/10 ≤ 13/250, cut by a plane passing 0.002 from the pinch.
use springrep::boolean::split;
use springrep::geom::NurbsSurface;
use springrep::math::Vec3;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::nurbs::trimmed_prism;

pub fn build() -> Result<Brep, String> {
    let x = [-1., 1., -1., 1.];
    let s = [-1., -1. / 3., 1. / 3., 1.];
    let ctrl: Vec<Vec3> = (0..4)
        .flat_map(|i| (0..4).map(move |j| Vec3::new(x[i], x[j], 0.5 + s[i] * s[j])))
        .collect();
    let bezier = vec![0., 0., 0., 0., 1., 1., 1., 1.];
    let patch = NurbsSurface::new((3, 3), (bezier.clone(), bezier), (4, 4), ctrl, None)
        .map_err(e)?;
    let block = trimmed_prism(patch, (0.55, 1.), (0.55, 1.), 0., "block")?;
    // the plane −x + y + z/10 = 13/250 through (0, 0, 0.52); keep the side its normal points from
    let (_, kept) = split(&block, Vec3::new(0., 0., 0.52), Vec3::new(-1., 1., 0.1)).map_err(e)?;
    Ok(kept)
}
