//! The rib from the origin to (4, 8, 5), the two upright edges of its end y = 8 each rounded to
//! radius 1.99999995, 5·10⁻⁸ under half its width: a strip 10⁻⁷ wide is left of the end.
use springrep::blend::fillet;
use springrep::math::Vec3;
use springrep::primitive::block;
use springrep::topo::Brep;

use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let rib = block(&at([0., 0., 0.]), Vec3::new(4., 8., 5.), "rib").map_err(e)?;
    // the end y = 8 (v_max) with the side x = 0 (u_min) and the side x = 4 (u_max)
    let edges = [("rib.v_max", "rib.u_min"), ("rib.v_max", "rib.u_max")];
    fillet(&rib, &edges, 1.99999995, "round").map_err(e)
}
