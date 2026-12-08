+++
title = "A diamond plug in a square through-bore"
tags = ["boolean", "union", "cut", "analytic", "extrusion"]

[volume]
value = 15.5
exact = "16 - 4 × (1/8) = 31/2"
tex = '16 - 4\cdot\tfrac{1}{8} = \tfrac{31}{2}'
[area]
value = 53.82842712474619
exact = "31 + 16 + 4 × (1 + √2/2) = 51 + 2√2"
tex = '31 + 16 + 4\left(1 + \tfrac{\sqrt{2}}{2}\right) = 51 + 2\sqrt{2}'
+++

The stock is the box [-2, 2] × [-2, 2] × [0, 1]. Cut a square bore
[-1, 1] × [-1, 1] through its full height. Fuse the bored stock with a
prismatic plug of height 1, based on the diamond with corners (3/2, 0),
(0, 3/2), (-3/2, 0), and (0, -3/2), on the same z interval.

The diamond overlaps the stock in four positive-volume wedges. The result
is one solid with four triangular openings through the full height. Do not
close those openings by moving the vertices. In the first quadrant the
opening has vertices (1, 1), (1/2, 1), and (1, 1/2).

**As a set:**

$$
(([-2,2]^2 \setminus [-1,1]^2) \cup \{(x,y): |x|+|y|\le 3/2\})\times [0,1].
$$
