// A spherical sector: the part of a ball of radius `radius` about the origin inside the cone about
// the z axis with its apex at the origin and half angle `half_angle`, whose side meets the ball in
// the sector's rim. The rim chamfered by a distance and an angle: `distance` down the cone from the
// rim, the chamfer making `angle` with the cone's side, turned toward the axis, until it meets the
// ball. The chamfer is the cone that line sweeps about the axis. The runner writes the case's
// numbers below from BREP_BENCH_PARAMS, the public instance's
// (`chamfer/narrow-sector-rim-distance-2-angle-45`) where not given.
//
// Drawn as `narrow_sector_rim_distance_2_angle_45` draws it: the chamfered half-section in the
// front plane (x the radius, z up) with the chamfer as one of its sides, turned about the z axis:
// up the cone's side from the apex to `foot`, `distance` short of the rim `e`; the chamfer at
// `angle` to the side, up to `q` on the ball; the ball's arc up to the pole; down the axis. Its
// points start where the numbers put them, `q` halfway round the ball from the rim to the pole.
unit mm
use std
use std.solids

radius := 5mm
half_angle := 36.869897645844021deg
distance := 2mm
angle := 45deg

in std.front {
  o := point
  fix((0, 0)) o
  pole := point hint((0, radius))
  construction up := line(o, pole)
  e := point hint((radius * sin(half_angle), radius * cos(half_angle)))
  o distance(radius) e
  foot := point hint(((radius - distance) * sin(half_angle), (radius - distance) * cos(half_angle)))
  q := point hint((radius * sin(half_angle / 2), radius * cos(half_angle / 2)))
  half := (side := line(o, foot)) -> (chamfer := line(foot, q)) ->
          (dome := arc(center: o, start: q, end: pole)) -> vertical line(pole, o) -> close
  side angle(half_angle) up
  e coincident side
  foot distance(distance) e
  side angle(angle) chamfer
  radius(radius) dome
}

part := solid(std.solids.Revolution(half, about: std.z))
