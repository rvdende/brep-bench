//! A block `length` × `width` × `height` from (−length/2, −width/2, 0), its twelve edges rounded
//! to `fillet`, with a blind bore of diameter `diameter` down its z axis from the top, `depth` deep,
//! grown by `growth`: every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`offset/blind-bored-block-grown-past-its-bore`).
//!
//! The block's twelve edges rounded where `fillet` is not 0, the bore a disc swept from its floor
//! on past the top and cut; then grown, its edges joined round.
use crate::params::param;
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::tolerance;
use cad_kernel::offset::{grown, Join};
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 20.), param("width", 20.), param("height", 10.));
    let (fillet, radius) = (param("fillet", 0.), param("diameter", 6.) / 2.);
    let (depth, growth) = (param("depth", 8.), param("growth", 4.));
    let mut solid = block([-length / 2., -width / 2., 0.], [length / 2., width / 2., height])?;
    if fillet > 0. {
        let edges: Vec<usize> = (0..solid.edges().len()).collect();
        solid = rounded(&solid, &edges, fillet, tolerance(solid.size()))?;
    }
    let floor = height - depth;
    // the drill runs from the floor on past the top, by the block's height, so its top cuts nothing
    let drill = prism(&disc([0., 0., floor], [0., 0., 1.], radius), 0., depth + height)?;
    Ok(grown(&combined(&solid, &drill, Op::Cut, 0.)?, growth, Join::Round)?)
}
