//! A prism 5 high on the L (0, 0), (9, 0), (9, 3), (3, 3), (3, 7), (0, 7), every convex edge rounded
//! to 1 in one operation and the concave upright edge at (3, 3) left sharp: at each end of it two
//! convex rounds meet the sharp edge.
use crate::sketch::{edges_through, polygon};
use cad_kernel::build::prism;
use cad_kernel::geom::{tolerance, V};
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

const HEIGHT: f64 = 5.;
const ROUND: f64 = 1.;
const L: [[f64; 2]; 6] = [[0., 0.], [9., 0.], [9., 3.], [3., 3.], [3., 7.], [0., 7.]];
/// The corner of `L` where its one concave edge stands.
const CONCAVE: usize = 3;

pub fn build() -> Result<Brep, String> {
    let floor: Vec<V> = L.iter().map(|&[x, y]| [x, y, 0.]).collect();
    let prism = prism(&polygon(&floor), 0., HEIGHT)?;
    // each side's middle on the top and on the bottom, and each convex corner's upright halfway up
    let mut on = Vec::new();
    for k in 0..L.len() {
        let ([ax, ay], [bx, by]) = (L[k], L[(k + 1) % L.len()]);
        let mid = [(ax + bx) / 2., (ay + by) / 2.];
        on.push([mid[0], mid[1], HEIGHT]);
        on.push([mid[0], mid[1], 0.]);
        if k != CONCAVE { on.push([ax, ay, HEIGHT / 2.]); }
    }
    let edges = edges_through(&prism, &on)?;
    Ok(rounded(&prism, &edges, ROUND, tolerance(prism.size()))?)
}
