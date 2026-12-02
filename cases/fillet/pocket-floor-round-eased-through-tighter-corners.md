+++
title = "A pocket's floor round wider than its corners, eased through them"
tags = ["fillet", "round", "concave", "pocket", "tangent-chain", "variable-radius", "sphere", "planar"]
origin = "geomsolver #1065, item 3 (NIST CTC-02's recess, its ceiling's round wider than its corners)"

[volume]
value = 78517.71123528268
exact = "XYZ − Sh + (1 − π/4)·8ℓ(ρ² + ρR + R²)/3 + 4·πρ³/12 (each half side's sections (1 − π/4)r², each corner Pappus about its axis), S = (2a)² − (4 − π)ρ², X = Y = 80, Z = 16, a = 25, h = 10, ρ = 4, R = 6, ℓ = 21: 82296 − 3608π/3"
tex = 'XYZ - Sh + \left(1 - \tfrac{\pi}{4}\right)\tfrac{8\ell(\rho^2 + \rho R + R^2)}{3} + \tfrac{\pi\rho^3}{3},\quad S = (2a)^2 - (4 - \pi)\rho^2:\quad 82296 - \tfrac{3608\pi}{3}'

[area]
value = 19441.07008577397
exact = "2XY + 2(X + Y)Z + (8ℓ + 2πρ)h − 2W − πρ² + W·I, W = 4ℓ(ρ + R) = 840 (∫r along the sides, the strip the round takes from the walls and again from the floor), I = ∫₀^{π/2}√(1 + k²(1 − sin θ − cos θ)²)dθ, k = (R − ρ)/ℓ = 2/21: 17920 + 64π + 840·I, I = 1.571438280885978"
tex = '\begin{array}{l} 17920 + 64\pi + 840I \\ I = \displaystyle\int_0^{\pi/2}\sqrt{1 + \tfrac{4}{441}(1 - \sin\theta - \cos\theta)^2}\,d\theta = 1.571438280885978 \end{array}'
+++

A block 80 by 80 by 16, from (−40, −40, 0) to (40, 40, 16), with a pocket cut down into its top:
the square from (−25, −25) to (25, 25) with its four corners rounded to radius 4, cut 10 deep, so
that its floor is the plane z = 6 and its walls are four planes and four quarter cylinders of
radius 4, about the upright lines x = ±21, y = ±21.

Round the rim of the pocket's floor, filling, with a radius that varies along it: 6 at the middle of
each side, falling linearly to the corners' own 4 at each end of the side, where it meets a
corner's quarter circle, and 4 all round each corner. At a distance t from the nearer end of a side
(0 ≤ t ≤ 21) the radius is r = 4 + 2t/21. A round of 6 all the way round is no solid: a ball of
radius 6 cannot touch a corner's quarter cylinder of radius 4 from inside, so the round is eased to
the corners' radius through them.

Along a side the round's sections square to the edge are circular: in the plane square to the side
at a distance t from its end, the section is the quarter circle of radius r(t) tangent to the floor
and to the wall, and everything between that arc and the corner is added (as in
`fillet/variable-radius-concave-edge`). Round each corner the radius is the corner's own, so as in
`fillet/pocket-floor-round-as-tight-as-its-corners` the round there is an eighth of the ball of
radius 4 about (±21, ±21, 10), which the sides' rounds meet in the quarter circles of radius 4 in
the planes of the seams. Each side's round has a crease across its middle, where its radius stops
growing and starts to fall. The floor that is left is the square from (−21, −21) to (21, 21) less a
sliver under each side's round, up to 2 wide at the side's middle. The block's top rim and the
pocket's top rim are left sharp.
