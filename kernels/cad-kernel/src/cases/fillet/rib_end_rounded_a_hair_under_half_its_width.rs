//! The block (0, 0, 0)–(4, 8, 5), the two upright edges of its end y = 8 rounded to 1.99999995: the
//! end keeps a strip 10⁻⁷ wide between the rounds.
use crate::sketch::{block, edges_through};
use cad_kernel::geom::tolerance;
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

const ROUND: f64 = 2. - 5e-8;

pub fn build() -> Result<Brep, String> {
    let rib = block([0., 0., 0.], [4., 8., 5.])?;
    // both upright edges of the end, each picked halfway up, rounded together
    let edges = edges_through(&rib, &[[0., 8., 2.5], [4., 8., 2.5]])?;
    Ok(rounded(&rib, &edges, ROUND, tolerance(rib.size()))?)
}
