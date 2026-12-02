//! A face gear, the ring between radii 40 and 52 about the z axis from z = −6 to 2, hobbed whole by
//! a single-start worm (lead 2π, pitch radius 10) on the line through (0, 30, 10) along x, from
//! x = 0 to 52: the worm turns by t about its axis while the gear turns by t/30, t from 0 to 60π.
//!
//! The ring is a disc less a disc, each a prism; the thread its axial trapezoid screwed
//! (`build::screwed`, exact), cut to its ends and placed.
//!
//! Refused by the kernel at run time, by name. Its sweep cut from a blank (`swept::closed::cut_from`)
//! takes the worm on its rack's road (`swept::generated`), as it does the worm wheel's: read within
//! the ring, the worm's end at x = 0 plays no part. But the worm's crest and root touch the gear only
//! at that end, so the tooth spaces' floors are the crest corners' fans, and within the turns where
//! a flank reaches the ring it has points that touch at no instant of the roll (their normals square
//! to the motion's change over it), across which a crest corner's fan lies outside its faces'
//! instants: the road's chart over the screw's turn cannot hold the flank's sheet, and it says so
//! (`generated::touching`).
use crate::gears::hobbed;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let up = [0., 0., 1.];
    let outer = prism(&disc([0., 0., -6.], up, 52.), 0., 8.)?;
    let bore = prism(&disc([0., 0., -7.], up, 40.), 0., 10.)?;
    let ring = combined(&outer, &bore, Op::Cut, 0.)?;
    hobbed(&ring, [0., 30., 10.], 0., 52.)
}
