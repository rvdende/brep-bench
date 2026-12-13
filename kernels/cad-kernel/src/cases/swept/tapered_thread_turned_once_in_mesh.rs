//! A short tapered worm thread turned once in mesh. The tool and the two
//! turns are the spiroid gear's, with a shorter thread and no blank.
//! Use the occupied intervals on the observer's circular orbits and
//! compile the spiral to a spline solid at 0.01 mm deflection.
use crate::gears::{in_mesh, tapered_thread, turn};
use cad_kernel::{sweeps::BandSweep, topo::Brep};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let at = [0., 30., 6.];
    let thread = tapered_thread(at, 30., 40.)?;
    let path = in_mesh(turn(at, [1., 0., 0.], 1.), 1. / 30.);
    BandSweep::new(&thread, &path, [0., TAU])?
        .brep(0.01)
        .map_err(String::from)
}
