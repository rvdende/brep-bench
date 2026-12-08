//! A short tapered worm thread turned once in mesh: the spiroid's worm cut to x = 30..40, turned
//! once about its axis while seen from the face gear turning a thirtieth as far, swept whole.
//!
//! Refused, as the spiroid is: the tapered thread itself is not built. cad-kernel's sweeps of a
//! section carry it only by a slide, a turn or a screw (`build::carried`'s
//! `geom::Carry::{Line, Screw}`, `build::screwed`, `build::revolve`), each at a constant radius
//! from its axis; none carries a section outward as it screws. Nor would the sweep follow: under a
//! turn seen from another turn its roads read only a convex solid of revolution (K2), a thread that
//! is a screw's (`swept::generated`, with a blank), or a tool all planes and lines
//! (`swept::general`), and refuse a thread's curved flanks (`Unbuilt::Curved`).
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    Err("cad-kernel has no tapered thread: it carries a section only by a slide, a turn or a screw \
         at a constant radius (`build::carried`, `build::screwed`); and its sweep under a turn seen \
         from another turn refuses a thread's curved flanks (`Unbuilt::Curved`)"
        .into())
}
