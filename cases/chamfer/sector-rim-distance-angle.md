+++
title = "A spherical sector's rim chamfered by a distance and an angle"
tags = ["chamfer", "distance-angle", "sphere", "cone", "parameterized"]
origin = "chamfer/narrow-sector-rim-distance-2-angle-45, stated over its four numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# Angles are in degrees; the public half angle is acos(4/5).
[params]
radius = {value = 5, range = [0, 100], closed = "high", draw = {log = [1, 40]}}
half_angle = {value = 36.869897645844021, range = [0, 90], draw = {uniform = [5, 85]}}
distance = {value = 2, range = [0, "radius"]}
angle = {value = 45, range = [0, "half_angle + degrees(atan2((radius - distance)*sind(half_angle), radius - (radius - distance)*cosd(half_angle)))"]}

# where the chamfer's cone turns over: parallel to the axis, a cylinder, between a cone widening
# upward (the angle less than the half angle) and one narrowing upward (more); and where the
# chamfer stands square to the cone's side, from a sector wide enough to reach it
[boundaries]
cylinder = {zero = "angle - half_angle", along = "angle"}
square = {zero = "angle - 90", along = "angle", from = {half_angle = "60"}}

[let]
b = "radius - distance"
rho0 = "b*sind(half_angle)"
z0 = "b*cosd(half_angle)"
gamma = "radians(angle) - asin(b*sind(angle)/radius)"
s = "radius*sin(gamma)/sind(angle)"
beta = "radians(half_angle) - gamma"
rho1 = "radius*sin(beta)"
h = "2*radius*sin(beta/2)**2"

[volume]
value = 28.8296987523047
formula = "pi*rho0**2*z0/3 + pi*s*cosd(half_angle - angle)*(rho0**2 + rho0*rho1 + rho1**2)/3 + pi*h**2*(3*radius - h)/3"
exact = "πρ₀²z₀/3 + π(z₁ − z₀)(ρ₀² + ρ₀ρ₁ + ρ₁²)/3 + πh²(3R − h)/3: the cone up to P = (ρ₀, z₀) = b(sin α, cos α), b = R − d; the frustum from P to Q = (ρ₁, z₁) = R(sin β, cos β), the chamfer's line from P at θ to the cone's side, s long, z₁ − z₀ = s cos(α − θ); and the ball's cap above Q, h = R − z₁ = 2R sin²(β/2) high. In the triangle of the origin, P and Q, the angle at P is π − θ, so the angle at the origin is γ = θ − asin(b sin θ/R), β = α − γ and s = R sin γ/sin θ"
tex = '\tfrac{\pi}{3}\rho_0^2 z_0 + \tfrac{\pi}{3}s\cos(\alpha - \theta)\left(\rho_0^2 + \rho_0\rho_1 + \rho_1^2\right) + \tfrac{\pi}{3}h^2(3R - h),\quad (\rho_0, z_0) = b(\sin\alpha, \cos\alpha),\ b = R - d,\ \gamma = \theta - \arcsin\tfrac{b\sin\theta}{R},\ s = \tfrac{R\sin\gamma}{\sin\theta},\ \rho_1 = R\sin(\alpha - \gamma),\ h = 2R\sin^2\tfrac{\alpha - \gamma}{2}'

[area]
value = 48.450119379598858
formula = "pi*rho0*b + pi*(rho0 + rho1)*s + 2*pi*radius*h"
exact = "πρ₀b + π(ρ₀ + ρ₁)s + 2πRh, with b, P, Q, s and h as for the volume"
tex = '\pi\rho_0 b + \pi(\rho_0 + \rho_1)s + 2\pi R h'
+++

A spherical sector: the part of a ball of radius `radius` centered on the origin that lies inside
the cone with its apex at the origin, about the z axis, opening upward with half angle
`half_angle` (in degrees). The cone's side meets the ball in the sector's rim. Chamfer the rim by
a distance and an angle: `distance` down the cone from the rim, the chamfer making `angle` (in
degrees) with the cone's side, turned toward the z axis, into the sector.

The public instance is `chamfer/narrow-sector-rim-distance-2-angle-45`: radius 5, cos α = 4/5
(the half angle about 36.87°), 2 down the cone at 45°. Its numbers are graded as that case is;
the case is graded at other numbers too (SPEC.md, "A parameterized case"), and its implementations
read them from `BREP_BENCH_PARAMS`.

In the plane through the z axis the cone's side is the straight line from the origin to the rim.
The chamfer starts on it at P, `distance` from the rim, and is the straight line from P that makes
`angle` with the cone's line continued toward the rim, turned toward the z axis, into the sector,
until it meets the ball at Q. The chamfer is the cone that line sweeps about the z axis, and the
solid is the sector cut by it: the cone up to P, the chamfer from P to Q, and the ball above Q.

At an angle equal to the half angle the chamfer runs parallel to the axis and is a cylinder; less,
it is a cone widening upward, and more, one narrowing upward, its apex on the axis above the
solid. The angle stays short of the line from P through the ball's pole, so that some of the
ball is left above Q, and the chamfer never reaches the axis.

**As a set:** with ρ = √(x² + y²), R, α, d and θ the `radius`, `half_angle`, `distance` and
`angle`,

$$\bigl\{\,(x, y, z) : x^2 + y^2 + z^2 \le R^2,\ \rho\cos\alpha \le z\sin\alpha,\ \rho\cos(\alpha - \theta) - z\sin(\alpha - \theta) \le (R - d)\sin\theta\,\bigr\}$$
