//! A spherical sector: the ball of radius `radius` about the origin inside the cone with its apex
//! there, about the z axis, opening upward with half angle `half_angle` (degrees). The rim where
//! the cone meets the ball, chamfered by a distance and an angle: `distance` down the cone, the
//! chamfer making `angle` (degrees) with it. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`chamfer/narrow-sector-rim-distance-2-angle-45`: cos α = 4/5).
use crate::bench::p;
use crate::params::param;
use crate::shared::chamfer::{chamfer_rim, spherical_sector_of};
use crate::Refusal;
use kentron::blend::ChamferSize;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let radius = param("radius", 5.0);
    let alpha = param("half_angle", (4.0f64 / 5.0).acos().to_degrees()).to_radians();
    let size = ChamferSize::DistanceAngle(param("distance", 2.0), param("angle", 45.0).to_radians());
    let sector = spherical_sector_of(m, radius, alpha.sin_cos())?;
    // (The rim, and a point halfway up the cone's side, away from the seams.)
    let (rho, z) = (radius * alpha.sin(), radius * alpha.cos());
    let (rim, side) = (p(0.0, rho, z), p(0.0, rho / 2.0, z / 2.0));
    chamfer_rim(m, sector, rim, side, size)
}
