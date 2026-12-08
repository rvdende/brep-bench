"""A spherical sector's rim chamfered by a distance and an angle. A spherical sector: the part of a
ball of radius `radius` centered on the origin that lies inside the cone with its apex at the
origin, about the z axis, opening upward with half angle `half_angle` (degrees). The cone's side
meets the ball in the sector's rim. Chamfer the rim by a distance and an angle: `distance` down the
cone from the rim, the chamfer making `angle` (degrees) with the cone's side. Its numbers from
`BREP_BENCH_PARAMS`, the public instance's where not given
(`chamfer/narrow-sector-rim-distance-2-angle-45`: cos α = 4/5).

In the plane through the z axis the cone's side is the straight line from the origin to the rim. The
chamfer starts on it at P, `distance` from the rim, and is the straight line from P that makes
`angle` with the cone's line continued toward the rim, turned toward the z axis, into the sector,
until it meets the ball at Q. The chamfer is the cone that line sweeps about the z axis, and the
solid is the sector cut by it, built as `narrow_sector_rim_distance_2_angle_45` builds it."""
from math import acos, cos, degrees, radians, sin, tan

from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCone, BRepPrimAPI_MakeSphere

from chamfer import cut_beyond_line
from params import param


def build():
    radius = param("radius", 5)
    alpha = radians(param("half_angle", degrees(acos(4 / 5))))
    down_cone, angle = param("distance", 2), radians(param("angle", 45))
    side = (sin(alpha), cos(alpha))  # the cone's side in (ρ, z), from the apex toward the rim
    ball = BRepPrimAPI_MakeSphere(radius).Shape()
    # the cone with its apex at the origin, reaching to 8/5 of the radius up the axis
    height = 1.6 * radius
    cone = BRepPrimAPI_MakeCone(0, height * tan(alpha), height).Shape()
    sector = BRepAlgoAPI_Common(ball, cone).Shape()
    # BRepFilletAPI_MakeChamfer's distance-angle chamfer (AddDA) builds this rim, but its bevel is
    # a B-spline fitted to the cone, a few 1e-7 off. The solid is built here as the case states it:
    # the sector cut by the chamfer's cone, whose line starts `distance` from the rim on the cone's
    # side and leaves that side at `angle`, turned toward the axis.
    start = ((radius - down_cone) * side[0], (radius - down_cone) * side[1])
    along = (side[0] * cos(angle) - side[1] * sin(angle),
             side[0] * sin(angle) + side[1] * cos(angle))
    return cut_beyond_line(sector, start, along, "the sector by its chamfer's cone",
                           reach=2.4 * radius)
