//! A spherical sector, the ball of radius `radius` about the origin inside the cone about the z
//! axis with its apex at the origin and half angle `half_angle` (degrees); its rim chamfered
//! `distance` down the cone, at `angle` (degrees) to it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`chamfer/narrow-sector-rim-distance-2-angle-45`:
//! cos α = 4/5).
use anvil_brep::{Frame, Solid};

use crate::params::param;
use crate::shared::{ball, chamfer_angle, cone, intersect, ring};

pub fn build() -> Result<Solid, String> {
    let radius = param("radius", 5.);
    let alpha = param("half_angle", (4f64 / 5.).acos().to_degrees()).to_radians();
    // the cone, from its apex up past the ball, to 6/5 of its radius
    let height = 1.2 * radius;
    let sector = intersect(&ball([0., 0., 0.], radius)?, &cone(&Frame::world(), 0., height * alpha.tan(), height)?)?;
    let (rho, z) = (radius * alpha.sin(), radius * alpha.cos());
    chamfer_angle(&sector, ring(rho, z), ring(rho / 2., z / 2.), param("distance", 2.), param("angle", 45.))
}
