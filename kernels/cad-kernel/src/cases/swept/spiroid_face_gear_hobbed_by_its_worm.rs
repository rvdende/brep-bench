//! A face gear hobbed whole by a tapered single-start worm: its thread a rack's trapezoid carried
//! along a conical helix, each section in its half-plane through the axis.
//!
//! Refused: the tapered thread itself is not built. cad-kernel's sweeps of a section carry it only
//! by a slide, a turn or a screw (`build::carried`'s `geom::Carry::{Line, Screw}`,
//! `build::screwed`, `build::revolve`), each at a constant radius from its axis; none carries a
//! section outward as it screws, and `build::lofted`/`build::sheets` take caller-made nets, which
//! would be geometry computed outside the kernel. Nor would the cut follow: a tapered thread is no
//! screw's, so turned about its axis it is not slid along it, and the kernel's rack's road
//! (`swept::generated`, which builds the worm wheel) does not take it; its other roads under a turn
//! seen from another turn read only a convex solid of revolution (K2) or a tool all planes and
//! lines (`swept::general`), and refuse a thread's curved flanks (`Unbuilt::Curved`).
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    Err("cad-kernel has no tapered thread: it carries a section only by a slide, a turn or a screw \
         at a constant radius (`build::carried`, `build::screwed`); and its sweep cut from a blank \
         under a turn seen from another turn refuses a thread's curved flanks (`Unbuilt::Curved`)"
        .into())
}
