//! A worm wheel, the disc of radius 32 about the z axis from z = −6 to 6, hobbed whole by its
//! single-start worm (lead 2π, pitch radius 10) on the line through (0, 40, 0) along x, from x = −20
//! to 20: the worm turns by t about its axis while the wheel turns by t/30, t from 0 to 60π.
//!
//! The thread is its axial trapezoid screwed (`build::screwed`, exact), cut to its ends and placed.
//!
//! Built by the kernel's sweep cut from a blank (`swept::closed::cut_from`, through `gears::hobbed`)
//! on its rack's road (`swept::generated`): seen from the wheel the worm turning about its axis is
//! its endless thread slid along that axis, so each point of the thread's faces touches at one
//! instant, in closed form; one tooth space's sheets are trimmed within a sector of the wheel, cut
//! from the blank's sector and patterned round.
use crate::gears::hobbed;
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let wheel = prism(&disc([0., 0., -6.], [0., 0., 1.], 32.), 0., 12.)?;
    hobbed(&wheel, [0., 40., 0.], -20., 20.)
}
