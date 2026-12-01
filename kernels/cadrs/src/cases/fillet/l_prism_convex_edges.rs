//! The L-shaped prism on (0, 0), (9, 0), (9, 3), (3, 3), (3, 7), (0, 7), 5 high, with every edge
//! but the concave upright one at (3, 3) rounded to radius 1 in one Fillet feature.
use crate::bench::{extrude, p3};
use crate::shared::fillet::fillet;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Loop, Pick, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let l = Loop::polygon(&[[0.0, 0.0], [9.0, 0.0], [9.0, 3.0], [3.0, 3.0], [3.0, 7.0], [0.0, 7.0]]);
    let body = extrude(k, &Profile::of(Plane::xy(0.0), vec![l]), 5.0)?;
    let concave = k.edge_at(body, p3(3.0, 3.0, 2.5))?;
    let edges: Vec<_> = k.edges_but_seams(body)?.into_iter().filter(|&e| e != concave).collect();
    fillet(k, body, &edges, 1.0)
}
