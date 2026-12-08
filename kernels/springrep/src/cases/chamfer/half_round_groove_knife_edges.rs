//! A block from the origin to (10, 10, 30) less the cylinder of radius 5 along y through
//! (5, y, 30): the half-round groove takes the whole top and meets each side wall tangentially, two
//! knife edges of 0°, both chamfered 3 on both faces, each distance in a straight line from the edge.
use springrep::blend::chamfer;
use springrep::boolean::difference;
use springrep::math::Vec3;
use springrep::primitive::{block, cylinder};
use springrep::topo::Brep;

use crate::shared::{at, e, frame};

pub fn build() -> Result<Brep, String> {
    let body = block(&at([0., 0., 0.]), Vec3::new(10., 10., 30.), "block").map_err(e)?;
    // the groove's cylinder runs along y, past both ends of the block
    let axis = frame([5., -1., 30.], [0., 1., 0.], [1., 0., 0.])?;
    let groove = cylinder(&axis, 5., 12., "groove").map_err(e)?;
    let grooved = difference(&body, &groove).map_err(e)?;
    // the knife edges: where the walls x = 0 (`u_min`) and x = 10 (`u_max`) meet the groove
    let pairs = [("block.u_min", "groove.side"), ("block.u_max", "groove.side")];
    chamfer(&grooved, &pairs, 3., "chamfer").map_err(e)
}
