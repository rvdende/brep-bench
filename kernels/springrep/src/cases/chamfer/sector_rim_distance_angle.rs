//! A spherical sector of the ball of radius `radius`, half angle `half_angle` (degrees), its rim
//! chamfered `distance` down the cone at `angle` (degrees) to the cone's side, turned toward the
//! axis. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`chamfer/narrow-sector-rim-distance-2-angle-45`: cos α = 4/5).
use springrep::topo::Brep;

use crate::params::param;
use crate::shared::chamfer::{by_distance_and_angle, sector_of};

pub fn build() -> Result<Brep, String> {
    let alpha = param("half_angle", (4f64 / 5.).acos().to_degrees()).to_radians();
    let sector = sector_of(param("radius", 5.), alpha, alpha.cos())?;
    by_distance_and_angle(&sector, "sector.cone", "sector.skin", param("distance", 2.),
                          param("angle", 45.).to_radians())
}
