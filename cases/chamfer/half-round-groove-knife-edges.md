+++
title = "A block grooved to two knife edges, both chamfered"
tags = ["chamfer", "cylinder", "planar", "groove", "tangent", "knife-edge", "sharp-edge"]

[volume]
value = 2589.5563650964328
exact = "2973 − 15√91 + 500 asin(3/10) − 125π: the grooved block's section 300 − 25π/2 less, at each knife edge, 27/20 + (3/4)√91 − 25 asin(3/10), all 10 deep"
tex = '2973 - 15\sqrt{91} + 500\arcsin\tfrac{3}{10} - 125\pi'

[area]
value = 1272.2632988096005
exact = "1234.6 − 3√91 − 100 asin(3/10) + 25π + 20√(18 − 1.8√91): twice the section, and 10 times its perimeter, the bottom 10, the walls 27 each, the groove 5π − 20 asin(3/10), the chamfers √(18 − 1.8√91) each"
tex = '\tfrac{6173}{5} - 3\sqrt{91} - 100\arcsin\tfrac{3}{10} + 25\pi + 20\sqrt{18 - \tfrac{9}{5}\sqrt{91}}'
+++

A block from the origin to (10, 10, 30): 10 wide in x, 10 deep in y, 30 tall in z. Cut from it
the cylinder of radius 5 whose axis is the line x = 5, z = 30 along y, the middle of the top face.
The cylinder's diameter is the top face's whole width, so the whole top face goes, and the
half-round groove meets each side wall, x = 0 and x = 10, tangentially along the top edge, z = 30:
two knife edges, where the wall's thickness falls to zero. Chamfer both knife edges with the same
distance 3 on both faces.

Each distance is measured in a straight line from the edge, in the plane square to it (y
constant). At x = 0 the chamfer meets the wall along z = 27, and the groove along the line 3 from
the edge in a straight line, the chord 3 long, turned 2·asin(3/10) ≈ 34.9° about the groove's axis
from the wall: x = 0.9, z = 30 − (3/10)√91 ≈ 27.138. The chamfer is the plane through those two
lines, rising at a slope of (10 − √91)/3 ≈ 0.1535 from the wall: on a knife edge the two faces are
tangent, so the chamfer is nearly flat across them, √(18 − 1.8√91) ≈ 0.9105 wide. The chamfer at
x = 10 is its mirror in x = 5.

(Measured along the groove as an arc, 3 would stop at x ≈ 0.873: the straight line is what is
meant.)

**As a set:**

$$\Bigl(\bigl([0,10] \times [0,30]\bigr) \setminus D_5(5, 30) \cap \bigl\{\, z \le 27 + \tfrac{10 - \sqrt{91}}{3}\min(x,\ 10 - x) \,\bigr\}\Bigr) \times [0,10]$$

in the plane (x, z), y running along the block, where D₅(5, 30) is the disk of radius 5 about
(5, 30).
