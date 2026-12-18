//! The block [-2, 2]² × [0, 1] with the square bore [-1, 1]² cut through it, joined with the
//! prism of the same height on the diamond with corners (±3/2, 0) and (0, ±3/2): the diamond's
//! corners fill the bore's sides' middles and leave four triangular openings at its corners.
use crate::bench::{block, cut, extrude, p3, union};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Loop, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let stock = block(k, p3(-2.0, -2.0, 0.0), p3(2.0, 2.0, 1.0))?;
    let bore = block(k, p3(-1.0, -1.0, 0.0), p3(1.0, 1.0, 1.0))?;
    let bored = cut(k, stock, bore)?;
    let diamond = [[1.5, 0.0], [0.0, 1.5], [-1.5, 0.0], [0.0, -1.5]];
    let plug = extrude(k, &Profile::of(Plane::xy(0.0), vec![Loop::polygon(&diamond)]), 1.0)?;
    union(k, bored, plug)
}
