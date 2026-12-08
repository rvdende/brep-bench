//! A spherical sector of the ball of radius `radius` about the origin, half angle `half_angle`
//! (degrees) about the z axis, its rim chamfered `distance` down the cone at `angle` (degrees) to
//! it. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`chamfer/narrow-sector-rim-distance-2-angle-45`: cos α = 4/5).
use crate::params::param;
use crate::solids::*;
use solidcraft_kernel::ChamferSide;

pub fn build() -> R<Body> {
    let radius = param("radius", 5.0);
    let alpha = param("half_angle", (4.0f64 / 5.0).acos().to_degrees()).to_radians();
    let ball = solidcraft_kernel::sphere(Vec3::ZERO, radius)?;
    // solidcraft-kernel has no cone: its half section, apex at the origin, turned about the z axis
    let height = 1.6 * radius;
    let cone = revolve_z(polygon(&[(0.0, 0.0), (height * alpha.tan(), height), (0.0, height)]), 360.0)?;
    let sector = common(&ball, &cone)?;
    // `distance`, at `angle` to it, down the cone: the first face flipped, the ball facing up more
    // at the rim
    let rim = v3(0.0, radius * alpha.sin(), radius * alpha.cos());
    let (distance, angle) = (param("distance", 2.0), param("angle", 45.0));
    solidcraft_kernel::chamfer_sides(&sector, &[rim], distance, ChamferSide::Angle(angle.to_radians()), true)
}
