//! A spherical sector: the ball of radius `radius` centred on the origin inside the cone from the
//! origin about the z axis, opening upward with half angle `half_angle` (degrees). Its rim, where
//! the cone meets the ball, chamfered by a distance and an angle: `distance` down the cone from the
//! rim, the chamfer making `angle` (degrees) with the cone's side, turned toward the z axis into
//! the sector. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`chamfer/narrow-sector-rim-distance-2-angle-45`: cos α = 4/5).
//!
//! Built as `narrow_sector_rim_distance_2_angle_45` builds it: the sector's meridian, its corner
//! cut by a distance and an angle, turned once about z.
use super::spherical_sector_rim_distance_1_angle_45::sector_of;
use crate::params::param;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let alpha = param("half_angle", (4f64 / 5.).acos().to_degrees()).to_radians();
    sector_of(param("radius", 5.), alpha.sin_cos(), param("distance", 2.), param("angle", 45.))
}
