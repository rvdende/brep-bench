//! The box (−2, −2, 0)..(2, 2, 1) bored through by the square (−1, −1)..(1, 1) (the cutter runs
//! from z = −1 to z = 2, past both faces), fused with the prism of height 1 on the diamond with
//! corners (3/2, 0), (0, 3/2), (−3/2, 0) and (0, −3/2), from z = 0 to z = 1: one solid with four
//! triangular openings through its full height.
use crate::solids::boolean::{cut, union};
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let stock = make_box_brep(p(-2.0, -2.0, 0.0), 4.0, 4.0, 1.0)?;
    let bore = make_box_brep(p(-1.0, -1.0, -1.0), 2.0, 2.0, 3.0)?;
    let bored = cut(&stock, &bore)?;
    let diamond = polygon(&[p(1.5, 0.0, 0.0), p(0.0, 1.5, 0.0), p(-1.5, 0.0, 0.0), p(0.0, -1.5, 0.0)])?;
    let plug = extrude_profile_brep(&diamond, p(0.0, 0.0, 1.0), 1.0)?;
    Ok(union(&bored, &plug)?)
}
