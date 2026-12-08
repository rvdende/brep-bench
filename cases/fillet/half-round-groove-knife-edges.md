+++
title = "A block grooved to two knife edges, both rounded"
tags = ["fillet", "cylinder", "planar", "groove", "tangent", "knife-edge", "sharp-edge"]

[volume]
value = 2481.2654931956214
exact = "3000 − 160√15 + 160 acos(1/4) − 35π: the grooved block's section 300 − 25π/2 less, at each knife edge, 4√60 − 8 acos(1/4) − 9π/2, all 10 deep"
tex = '3000 - 160\sqrt{15} + 160\arccos\tfrac{1}{4} - 35\pi'

[area]
value = 1176.0103852212540
exact = "1300 − 72√15 − 128 acos(1/4) + 103π: twice the section 300 − 16√15 + 16 acos(1/4) − 7π/2, and 10 times its perimeter 70 − 4√15 + 11π − 16 acos(1/4) (the bottom 10, the walls 30 − 2√15 each, the groove 5π − 10 acos(1/4), the rounds 3(π − acos(1/4)) each)"
tex = '1300 - 72\sqrt{15} - 128\arccos\tfrac{1}{4} + 103\pi'
+++

A block from the origin to (10, 10, 30): 10 wide in x, 10 deep in y, 30 tall in z. Cut from it
the cylinder of radius 5 whose axis is the line x = 5, z = 30 along y, the middle of the top face.
The cylinder's diameter is the top face's whole width, so the whole top face goes, and the
half-round groove meets each side wall, x = 0 and x = 10, tangentially along the top edge, z = 30:
two knife edges, where the wall's thickness falls to zero. Round both knife edges with a fillet of
radius 3.

In the plane y = 0 the round's circle at x = 0 is centred at (3, 30 − 2√15), 8 from the groove's
axis, so it touches the wall along z = 30 − 2√15 ≈ 22.254 and the groove along x = 15/4,
z = 30 − (5/4)√15 ≈ 25.159, where the groove has turned acos(1/4) ≈ 75.5° down from the wall. The
round turns through π − acos(1/4) ≈ 104.5°, over its top at z ≈ 25.254, just above the groove's
bottom, z = 25. The round at x = 10 is its mirror in x = 5. The rounds stay 2.5 apart, with the
groove's bottom between them.

**As a set:**

$$\Bigl(\bigl([0,10] \times [0,30]\bigr) \setminus \bigl(D_5(5, 30) \cup K \cup K'\bigr)\Bigr) \times [0,10],\quad K = \bigl\{\, z \ge 30 - 2\sqrt{15},\ z - 30 > \sqrt{15}\,(x - 5),\ (x - 3)^2 + (z - 30 + 2\sqrt{15})^2 > 9 \,\bigr\}$$

in the plane (x, z), y running along the block, where D₅(5, 30) is the disk of radius 5 about
(5, 30), K is the sliver the round at x = 0 takes away (above the round's centre, on the wall's
side of the line through it and the groove's axis, and outside the round), and K′ is K's mirror in
x = 5.
