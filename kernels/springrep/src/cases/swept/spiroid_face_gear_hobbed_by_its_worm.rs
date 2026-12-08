//! A face gear's 30 teeth cut from a coned ring by a tapered worm thread turning in mesh: the ring
//! between radii 40 and 52 about the z axis whose face falls from z = −0.3 to −1.7, less what the
//! thread on the cone of radius 6 + x·tan 5° about the line through (0, 30, 6) along x, from x = 0
//! to 52, passes through as it turns thirty times about that line while the gear turns once.
//!
//! The thread is the one of the short tapered thread turned once in mesh, built the same way (a
//! loft along the conical spirals of its section's corners); its sweep under the two turns is
//! springrep's sweep of a solid (`sweep::solid`), which refuses it as it does the short thread's:
//! the thread's sides are splines, and under a motion whose velocity on the body changes as it
//! runs springrep sweeps only planes, cylinders, cones, extrusions and tori.
use std::f64::consts::PI;

use springrep::boolean::difference;
use springrep::sweep::solid;
use springrep::topo::Brep;

use super::tapered_thread_turned_once_in_mesh::{in_mesh, thread};
use crate::shared::e;
use crate::shared::swept::{polygon, upright};

pub fn build() -> Result<Brep, String> {
    let meridian = polygon(
        &[(40.0, -9.0), (52.0, -9.0), (52.0, -1.7), (40.0, -0.3)],
        "blank",
    );
    let blank = upright(&meridian, 0.0, 0.0, "blank")?;
    let cut = solid(&thread(0.0, 52.0)?, &in_mesh(60.0 * PI), "hob").map_err(e)?;
    difference(&blank, &cut).map_err(e)
}
