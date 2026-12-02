//! A block from (−40, −40, 0) to (40, 40, 16) with a pocket cut 10 deep into its top: the square
//! from (−25, −25) to (25, 25) with its corners rounded to 4. The rim of the pocket's floor rounded,
//! filling: 6 at the middle of each side, eased linearly to the corners' own 4 at each end of the
//! side, and 4 round each corner, an eighth of the ball of radius 4 about (±21, ±21, 10).
//!
//! Refused: `fillet::roll` rolls a ball of one radius along a run, and nothing in `fillet`,
//! `rounds` or `corners` takes a radius that changes along an edge, so the round cannot ease from
//! the sides' 6 to the corners' 4. Nor can it stay 6 round them: a ball of 6 cannot touch a
//! quarter cylinder of 4 from inside, and `roll` refuses it there (geomsolver#1065's item 3, the
//! recess ceiling of NIST's CTC-02); its refusal is quoted.
use crate::sketch::{block, named, rounded_rectangle};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::prism;
use cad_kernel::fillet::roll;
use cad_kernel::geom::tolerance;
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
    // the floor's rim halfway round the corner about (21, 21)
    let c = HALF - CORNER + CORNER * FRAC_1_SQRT_2;
    let why = match roll(&part, [c, c, floor], ROUND, tolerance(part.size())) {
        Err(e) => format!("; rolled at {ROUND} round a corner of {CORNER}: {e}"),
        Ok(_) => String::new(),
    };
    Err(format!("no variable-radius round: fillet::roll rolls a ball of one radius along a run, \
        and the round eases from {ROUND} to {CORNER} along each side{why}"))
}
