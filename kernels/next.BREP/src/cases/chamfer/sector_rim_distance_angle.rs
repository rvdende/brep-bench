//! The spherical sector of the ball of radius `radius` about the origin inside the cone with its
//! apex at the origin about the z axis, of half angle `half_angle` (degrees), its rim chamfered by a
//! distance and an angle: `distance` down the cone from the rim, the chamfer leaving the cone's side
//! at `angle` (degrees) toward the ball. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`chamfer/narrow-sector-rim-distance-2-angle-45`: cos α = 4/5).
//!
//! The sector is its section turned a whole turn about the z axis: the line from the origin to the
//! rim, the arc of the ball from there to the pole, and the axis back down.
use crate::params::param;
use crate::solids::fillet::{faces_of_edge_at, is_ball_about};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{chamfer_edges_angle, make_arc, make_line, revolve_profile_brep, BrepSolid};
use std::f64::consts::{FRAC_PI_2, TAU};

pub fn build() -> Result<BrepSolid, Refusal> {
    let radius = param("radius", 5.0);
    let alpha = param("half_angle", (4.0f64 / 5.0).acos().to_degrees()).to_radians();
    let (rho, z_rim) = (radius * alpha.sin(), radius * alpha.cos());
    let (o, x, z) = (p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let section = [
        make_line(o, p(rho, 0.0, z_rim))?,
        make_arc(o, x, z, radius, z_rim.atan2(rho), FRAC_PI_2)?,
        make_line(p(0.0, 0.0, radius), o)?,
    ];
    let sector = revolve_profile_brep(&section, o, z, TAU)?;
    // The rim, by a point on it. The kernel's distance-angle chamfer measures its distance on the
    // edge's first face, in the order of the solid's shells, and its angle from that face: the
    // cone here. It has no way to name the other face, so a body that lists the ball first is
    // refused rather than chamfered from the wrong side.
    let rim = p(0.0, -rho, z_rim);
    match faces_of_edge_at(&sector, rim).first() {
        Some(face) if !is_ball_about(face, o) => {}
        Some(_) => {
            return Err(Refusal::from(
                "the kernel's distance-angle chamfer measures from the edge's first face, which is \
                 the ball here, and cannot be told to measure from the cone",
            ))
        }
        None => return Err(Refusal::from(format!("no edge through {rim:?}"))),
    }
    let (distance, angle) = (param("distance", 2.0), param("angle", 45.0));
    Ok(chamfer_edges_angle(&sector, &[rim], None, distance, angle.to_radians(), None)?)
}
