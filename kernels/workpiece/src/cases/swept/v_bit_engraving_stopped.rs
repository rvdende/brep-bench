//! A block, the box from (0, −10, −10) to (30, 10, 0), with a line engraved into its top by a V bit
//! that stops inside it at both ends.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0, -10.0, -10.0], [30.0, 10.0, 0.0])?;
    let bit = placed(&cone(s, -2.0, 3.0, 5.0)?, &|p| p + Point3::X * 5.0)?;
    let groove = pushed(&bit, Point3::X * 15.0, "groove")?;
    apply(Op::Cut, &block, &groove)
}
