//! A block from (−40, −40, 0) to (40, 40, 16) with a pocket cut 10 deep into its top: the square
//! from (−25, −25) to (25, 25) with its corners rounded to 4. The rim of the pocket's floor rounded,
//! filling: 6 at the middle of each side, eased linearly to the corners' own 4 at each end of the
//! side, and 4 round each corner, an eighth of the ball of radius 4 about (±21, ±21, 10).
//!
//! Each side is rolled by `fillet::roll_varying_creased`, its ball's radius read off the point of
//! the edge it stands over and its rate jumping at the side's middle, where the round creases; each
//! corner by `fillet::roll` with the corners' own 4, a ball as wide as the arc, standing still.
//! Every piece ends in the ball's section over a seam between a side and a corner, where the radius
//! is 4 either side, so the eight are glued there into one ring (`fillet::joined`, as the kernel's
//! own recipe joins a chain of rounds) and the ring filled in at once. (Filled in one by one, two
//! sides' canals, which only touch at a corner of the floor, are traced against each other, and
//! their surfaces, carried on along the floor past their contacts, are read as touching along a
//! line and refused.)
use crate::sketch::{block, named, rounded_rectangle};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::prism;
use cad_kernel::fillet::{joined, roll, roll_varying_creased};
use cad_kernel::geom::{tolerance, V};
use cad_kernel::topo::Brep;
use std::f64::consts::FRAC_1_SQRT_2;

const HALF: f64 = 25.;
const CORNER: f64 = 4.;
const DEPTH: f64 = 10.;
const TOP: f64 = 16.;
/// The round's radius at the middle of each side.
const ROUND: f64 = 6.;

pub fn build() -> Result<Brep, String> {
    let floor = TOP - DEPTH;
    let pocket = prism(&rounded_rectangle([-HALF; 2], [HALF; 2], CORNER, floor), 0., DEPTH + 1.)?;
    let part = named(combined(&block([-40., -40., 0.], [40., 40., TOP])?, &pocket, Op::Cut, 0.)?);
    let tol = tolerance(part.size());
    // along a side, t from its nearer end: the radius 4 + 2t/21, its distance from the corner's
    // axis read square to the side (the lesser of |x| and |y| on the floor's rim)
    let straight = HALF - CORNER;
    let radius = |p: V| {
        let t = straight - p[0].abs().min(p[1].abs()).min(straight);
        CORNER + (ROUND - CORNER) * t / straight
    };
    // each side by its middle, where it creases, and the corner after it halfway round its arc;
    // every piece rolled against the part as it stands
    let sides: [V; 4] = [[0., -HALF, floor], [HALF, 0., floor], [0., HALF, floor], [-HALF, 0., floor]];
    let c = straight + CORNER * FRAC_1_SQRT_2;
    let corners: [V; 4] = [[c, -c, floor], [c, c, floor], [-c, c, floor], [-c, -c, floor]];
    let mut pieces = Vec::new();
    for (side, corner) in sides.into_iter().zip(corners) {
        let round = roll_varying_creased(&part, side, &radius, &[side], tol)
            .map_err(|e| format!("the side at {side:?}: {e}"))?;
        pieces.push(round.piece);
        pieces.push(roll(&part, corner, CORNER, tol).map_err(|e| format!("the corner at {corner:?}: {e}"))?.piece);
    }
    // glued round the rim at the sections, then filled in at once
    let ring = joined(&pieces, tol)?;
    Ok(combined(&part, &ring, Op::Union, 0.)?)
}
