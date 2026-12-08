//! The flat cone with its base the disk of radius 6.5 at z = 0 and its apex at (0, 0, 3.5), its
//! foot rounded to radius 0.15; the round then deleted, the base and the side meeting again.
use springrep::blend::fillet;
use springrep::primitive::cone;
use springrep::topo::Brep;

use crate::shared::edit::delete_feature;
use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    // radius 6.5 at the base, an apex (radius 0) 3.5 above it
    let flat = cone(&at([0., 0., 0.]), 6.5, 0., 3.5, "cone").map_err(e)?;
    let rounded = fillet(&flat, &[("cone.bottom", "cone.side")], 0.15, "round").map_err(e)?;
    delete_feature(&rounded, "round")
}
