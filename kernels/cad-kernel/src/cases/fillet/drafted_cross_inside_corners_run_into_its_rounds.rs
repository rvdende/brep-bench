//! A cross of two bars standing on z = 0, each 40 high with its walls leaning 2° in as they rise
//! and every edge rounded to 8: one on the rectangle from (−60, −20) to (60, 20), the other on the
//! rectangle from (−20, −60) to (20, 60). Their four inside corners, the creases where a wall of
//! one meets a wall of the other, are filled with radius 8, each fill running on between the bars'
//! rounds of their top and bottom edges until it comes to nothing at the top face and the bottom.
//!
//! Each bar is drafted (`build::drafted`) and rounded on every edge (`rounds::rounded`), and the
//! two are united; `fillet::roll` then rolls the ball along each crease. Near its ends the crease
//! runs on from the walls into the rounds, tangent, but the walls lean, so the ball's contacts
//! cross the walls' seams with the rounds in a section other than the one through the crease's
//! vertex there, and `roll` refuses to run the fill on across them (geomsolver#1065's item 2).
use crate::sketch::{named, rectangle};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::drafted;
use cad_kernel::fillet::roll;
use cad_kernel::geom::tolerance;
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

const HEIGHT: f64 = 40.;
const DRAFT: f64 = 2.;
const ROUND: f64 = 8.;
/// The bars' half-length and half-width at their foot.
const BAR: [f64; 2] = [60., 20.];

/// The bar on the rectangle from (−`a`, −`b`) to (`a`, `b`), drafted and rounded.
fn bar(a: f64, b: f64) -> Result<Brep, String> {
    let sharp = drafted(&rectangle([-a, -b], [a, b], 0.), 0., HEIGHT, DRAFT.to_radians())?;
    let edges: Vec<usize> = (0..sharp.edges().len()).collect();
    Ok(rounded(&sharp, &edges, ROUND, tolerance(sharp.size()))?)
}

pub fn build() -> Result<Brep, String> {
    let [a, b] = BAR;
    let cross = named(combined(&bar(a, b)?, &bar(b, a)?, Op::Union, 0.)?);
    let tol = tolerance(cross.size());
    // each crease halfway up, where the walls stand in by 20 tan 2°
    let c = b - HEIGHT / 2. * DRAFT.to_radians().tan();
    let mut filled = cross.clone();
    for (sx, sy) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
        let at = [sx * c, sy * c, HEIGHT / 2.];
        let fill = roll(&cross, at, ROUND, tol).map_err(|e| format!("the corner at {at:?}: {e}"))?;
        filled = combined(&filled, &fill.piece, Op::Union, 0.)?;
    }
    Ok(filled)
}
