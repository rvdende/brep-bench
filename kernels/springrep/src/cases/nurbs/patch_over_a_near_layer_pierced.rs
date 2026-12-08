//! The block from the floor up to a quartic Bézier patch whose folded-back layer lies a few
//! ten-thousandths beneath the top face, its top the patch trimmed to 13/20 ≤ u ≤ 1; less the box
//! [2/5, 7/10] × [3/10, 3/5] × [−1, 3], a square hole straight through it.
use springrep::boolean::difference;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::nurbs::{ribbon, trimmed_prism};
use crate::shared::tangent::between;

pub fn build() -> Result<Brep, String> {
    let patch = ribbon(
        &[1., 0., -1. / 3., 0., 1.],
        &[0.799, 0.2005, 0.8, 0.1995, 0.801],
    )?;
    let block = trimmed_prism(patch, (0.65, 1.), (0., 1.), 0., "block")?;
    let hole = between([0.4, 0.3, -1.], [0.7, 0.6, 3.], "hole")?;
    difference(&block, &hole).map_err(e)
}
