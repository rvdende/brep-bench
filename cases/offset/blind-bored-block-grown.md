+++
title = "A block with a blind bore, grown"
tags = ["offset", "grow", "analytic", "torus", "vanishing-face", "parameterized"]
origin = "offset/blind-bored-block-grown-past-its-bore, stated over its seven numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case")
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
fillet = {value = 0, range = [0, "min(length, width, height)/2"], closed = "low", keep = 0.5}
diameter = {value = 6, range = [0, "min(length, width) - 2*fillet"]}
depth = {value = 8, range = [0, "height"]}
growth = {value = 4, range = [0, 100], closed = "high", draw = {log = ["diameter/40", "diameter*2.5"]}}

# where the faces over the bore's mouth change: the bore's rim's torus closing on the axis, the
# floor grown level with the top, and the floor's grown plane through the dimple's lowest point
[boundaries]
horn = {zero = "growth - diameter/2", along = "growth"}
level = {zero = "depth - growth", along = "depth", from = {growth = "diameter/4"}}
cusp = {zero = "depth - (growth - sqrt(max(growth**2 - (diameter/2)**2, 0)))", along = "depth", from = {growth = "diameter*2/3"}}

[let]
r = "diameter/2"
a = "length - 2*fillet"
b = "width - 2*fillet"
c = "height - 2*fillet"
R = "fillet + growth"
u = "min(r, sqrt(growth**2 - max(growth - depth, 0)**2))"
rho = "r - u"
q = "sqrt(max(growth**2 - u**2, 0))"
phi = "asin(min(u/growth, 1))"
V0 = "a*b*c + 2*R*(a*b + b*c + c*a) + pi*R**2*(a + b + c) + 4*pi*R**3/3"
A0 = "2*(a*b + b*c + c*a) + 2*pi*R*(a + b + c) + 4*pi*R**2"

[volume]
value = 13175.698418612252
formula = "V0 - pi*rho**2*depth - 2*pi*(growth*(r*u - u**2/2) - r*(u*q + growth**2*phi)/2 - (q**3 - growth**3)/3)"
exact = "V₀ − πρ²h − 2π(g(ru − u²/2) − r(uq + g²φ)/2 − (q³ − g³)/3), V₀ = abc + 2(ab + bc + ca)R + π(a + b + c)R² + 4πR³/3, a = L − 2s, b = W − 2s, c = H − 2s, R = s + g, r = D/2, u = min(r, √(g² − max(g − h, 0)²)), ρ = r − u, q = √(g² − u²), φ = asin(u/g)"
tex = 'V_0 - \pi\rho^2 h - 2\pi\left(g\left(ru - \tfrac{u^2}{2}\right) - \tfrac{r}{2}\left(uq + g^2\varphi\right) - \tfrac{q^3 - g^3}{3}\right),\quad V_0 = abc + 2(ab + bc + ca)R + \pi(a + b + c)R^2 + \tfrac{4}{3}\pi R^3,\quad u = \min\left(r, \sqrt{g^2 - \max(g - h, 0)^2}\right),\ \rho = r - u,\ q = \sqrt{g^2 - u^2},\ \varphi = \arcsin\tfrac{u}{g}'

[area]
value = 3059.3310498558026
formula = "A0 - pi*r**2 + pi*rho**2 + 2*pi*growth*(r*phi - growth*(1 - cos(phi))) + 2*pi*max(r - growth, 0)*max(depth - growth, 0)"
exact = "A₀ − πr² + πρ² + 2πg(rφ − g(1 − cos φ)) + 2π·max(r − g, 0)·max(h − g, 0), A₀ = 2(ab + bc + ca) + 2π(a + b + c)R + 4πR², with a, b, c, R, r, u, ρ, φ as for the volume"
tex = 'A_0 - \pi r^2 + \pi\rho^2 + 2\pi g\left(r\varphi - g(1 - \cos\varphi)\right) + 2\pi\max(r - g, 0)\max(h - g, 0),\quad A_0 = 2(ab + bc + ca) + 2\pi(a + b + c)R + 4\pi R^2'
+++

A block `length` × `width` × `height`, from (−length/2, −width/2, 0) to (length/2, width/2,
height), its twelve edges rounded to radius `fillet`, with a blind bore of diameter `diameter`
down its z axis from the top, `depth` deep, to a flat floor. Grow it by `growth`: the solid of
every point within `growth` of the bored block.

The public instance is `offset/blind-bored-block-grown-past-its-bore`: the block from
(−10, −10, 0) to (10, 10, 10), unrounded, bored 6 across and 8 deep, grown by 4. Its numbers are
graded as that case is; the case is graded at other numbers too (SPEC.md, "A parameterized
case"), and its implementations read them from `BREP_BENCH_PARAMS`.

The fillet rounds the block before it is bored, each edge a quarter of a cylinder of radius
`fillet`, each corner an eighth of a ball, and the bore's rim lies on the flat of the top, inside
the rounds (`diameter` < min(`length`, `width`) − 2·`fillet`). The bore stays blind
(`depth` < `height`).

Away from the bore the block grows as a rounded box does, into a box rounded to
`fillet` + `growth`. Over the bore's column the grown top is, at each distance from the axis, the
higher of two surfaces: the torus of radius `growth` about the bore's rim (a tube around the
rim's circle), and the floor's plane raised by `growth`. Where neither reaches, more than `growth`
from both the rim and the floor, the bore stays open, narrowed by `growth`. So as the numbers
move, the bore stays open with its floor raised; or closes under the floor's raised plane inside a
collar of torus; or fills, its mouth dipping in a spindle torus down to a point on the axis; or
fills to a flat disc at the floor's raised plane inside a collar of spindle torus. The bottom stays
flat, and there is no cavity anywhere inside.

**As a set:**

$$\Bigl(\bigl([-\tfrac{L}{2},\tfrac{L}{2}]\times[-\tfrac{W}{2},\tfrac{W}{2}]\times[0,H] \ominus B_s\bigr)\oplus B_s \setminus \{\,\rho \le \tfrac{D}{2},\ z \ge H - h\,\}\Bigr) \oplus B_{g}$$

with L, W, H, s, D, h and g the `length`, `width`, `height`, `fillet`, `diameter`, `depth` and
`growth`.
