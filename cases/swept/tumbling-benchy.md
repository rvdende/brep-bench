+++
title = "#3DBenchy tumbled along a spline"
tags = ["swept", "solid-sweep", "tumble", "general-motion", "spline", "challenge", "part", "envelope", "self-intersecting"]
origin = "the tumbling cube and torus (swept/tumbling-cube, swept/tumbling-torus) with #3DBenchy (integration/benchy) as the body"
requires = "integration/benchy"
tolerance = 2e-5
timeout = 300
settled = false
+++

The solid #3DBenchy fills as it tumbles through space: it rolls, pitches and yaws at three rates at
once while it is carried along a spline.

The boat is #3DBenchy as `integration/benchy` has it: its designer's own B-rep of 1385 faces (361
B-spline surfaces and 506 surfaces of extrusion among them), its keel on the plane z = 0, its bow
toward +x, symmetric about y = 0. This case is a **challenge** (SPEC.md, "A challenge"), open only
to a kernel that passes `integration/benchy`: each builds its own boat, as its implementation of
that case does, and tumbles it. Nothing is read at run time. A boat that passes is the reference
only within 2e-5, so the answer can be known no closer: the case's tolerance is 2e-5, as
`integration/benchy`'s is, and two kernels agreeing within it settle it.

Its pivot is the point o = (0, 0, 15), on its plane of symmetry near its centre of gravity (1.38,
0, 13.52). The boat moves by one parameter t, run from 0 to 1. At t it is placed so:

- it is turned about the line through o parallel to the x axis by 360°·t (it rolls, once over);
- then about the line through o parallel to the y axis by 180°·t (it pitches, half over);
- then about the line through o parallel to the z axis by 90°·t (it yaws, a quarter round);
- and then slid so that o, which it carries, is at c(t), the cubic Bézier curve whose control
  points are (0, 0, 15), (80, 0, 15), (120, 80, 75) and (200, 80, 75), at its parameter t.

All three turns are right-handed, about lines fixed in space (not in the boat). At t = 0 the boat
lies as the file has it. Make the solid of everything the boat passes through as t runs from 0 to 1.

No line of the boat stays fixed, and none moves along itself: the axis about which it turns swings
round from instant to instant, so every one of its faces sweeps an envelope of no simpler kind, and
where it touches the sweep runs across it and moves from face to face as the boat turns over. The
sheets its hull, wheelhouse, chimney and wheel sweep pass through one another.

**As a set:**

$$\bigcup_{t \in [0,\,1]} \Bigl( c(t) + R_z(90^\circ t)\, R_y(180^\circ t)\, R_x(360^\circ t)\,
(K - o) \Bigr), \quad o = (0, 0, 15)$$

where K is the solid of `integration/benchy`, c the Bézier curve above, and $R_x$, $R_y$, $R_z$
the turns about the axes through the origin.
