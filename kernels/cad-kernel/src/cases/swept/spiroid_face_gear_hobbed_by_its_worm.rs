//! A face gear, the ring between radii 40 and 52 about the z axis whose face is a cone falling 1.4
//! across it, hobbed whole by a tapered single-start worm on the line through (0, 30, 6) along x,
//! from x = 0 to 52: the worm turns by t about its axis while the gear turns by t/30, t from 0 to
//! 60π.
//!
//! The ring is its meridian quadrilateral revolved. The thread is its section in a half-plane
//! through the worm's axis screwed along the pitch cone (`build::tapered`, exact: its corners
//! conical helices), cut to its ends (`gears::tapered_thread`). The sweep cut from the blank
//! (`sweeps::cut_from`) takes the thread on the kernel's smooth road: the walls its flanks' contact
//! curves and its edges sweep, tracked over the roll and fitted, trimmed as a plug of a few
//! neighbouring tooth spaces, one of them turned into its thirty copies and those cut from the
//! ring at once.
use crate::gears::{cut_in_mesh, tapered_thread};
use crate::sketch::polygon;
use cad_kernel::build::revolve;
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let quad = polygon(&[[40., 0., -9.], [52., 0., -9.], [52., 0., -1.7], [40., 0., -0.3]]);
    let ring = revolve(&quad, [0.; 3], [0., 0., 1.], TAU)?;
    let at = [0., 30., 6.];
    cut_in_mesh(&ring, &tapered_thread(at, 0., 52.)?, at)
}
