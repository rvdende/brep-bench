//! The spherical sector of the ball of radius `radius` about the origin inside the cone with its
//! apex at the origin about the z axis, of half angle `half_angle` (degrees), its rim chamfered by a
//! distance and an angle: `distance` down the cone from the rim, the chamfer leaving the cone's side
//! at `angle` (degrees) toward the ball. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`chamfer/narrow-sector-rim-distance-2-angle-45`: cos α = 4/5).
//!
//! The sector is cadrs's sphere primitive in common with its cone primitive (apex at the origin,
//! reaching to 8/5 of the radius up the axis); the rim goes into one Chamfer feature of a distance
//! and an angle, the distance on the cone.
use crate::bench::{ball, common, cone, p3, v3};
use crate::params::param;
use crate::shared::chamfer::distance_angle_off_ball;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let radius = param("radius", 5.0);
    let alpha = param("half_angle", (4.0f64 / 5.0).acos().to_degrees()).to_radians();
    let height = 1.6 * radius;
    let b = ball(k, p3(0.0, 0.0, 0.0), radius)?;
    let c = cone(k, p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.0, height * alpha.tan(), height)?;
    let sector = common(k, b, c)?;
    distance_angle_off_ball(k, sector, param("distance", 2.0), param("angle", 45.0).to_radians())
}
