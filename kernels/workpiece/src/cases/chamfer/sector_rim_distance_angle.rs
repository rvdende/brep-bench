//! A spherical sector: the part of a ball of radius `radius` centered on the origin that lies
//! inside the cone with its apex at the origin, about the z axis, opening upward with half angle
//! `half_angle` (degrees). Chamfer its rim by a distance and an angle: `distance` down the cone from
//! the rim, the chamfer making `angle` (degrees) with the cone's side. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`chamfer/narrow-sector-rim-distance-2-angle-45`: cos α = 4/5).
use crate::blends::*;
use crate::params::param;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let radius = param("radius", 5.0);
    let alpha = param("half_angle", (4.0f64 / 5.0).acos().to_degrees()).to_radians();
    // The cone's side from the apex out to the rim, and the ball over
    // it up to its pole.
    let rim = [radius * alpha.sin(), radius * alpha.cos()];
    let arc = Piece::Arc {
        center: [0.0, 0.0],
        clockwise: false,
    };
    let sector = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, rim),
            (arc, [0.0, radius]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    let edge = pick(&sector, |_, m, _| near(m.z, rim[1]) && near(rho(m), rim[0]));
    // `distance` down the cone, then at `angle` to it, toward the axis, to the ball.
    let (distance, angle) = (param("distance", 2.0), param("angle", 45.0));
    angled_off_ball(&sector, &edge, (Point3::ZERO, radius), distance, angle)
}
