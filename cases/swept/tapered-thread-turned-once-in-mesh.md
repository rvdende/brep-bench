+++
title = "A short tapered worm thread turned once in mesh"
tags = ["swept", "solid-sweep", "general-motion", "worm", "skew-axes", "helix", "envelope"]
settled = false
+++

A worm's thread on a cone, cut short to a turn and a half, turned once about its axis while the
face gear it would mesh with turns a thirtieth as far, and the solid it passes through seen from
the gear. No blank is cut.

It is the [spiroid face gear](spiroid-face-gear-hobbed-by-its-worm.md)'s worm with what is hard
about that case and little else: the thread's flanks are no screw's (they ride a cone), and seen
from the gear they turn about an axis skew to the gear's, so the walls they sweep are envelopes of
no planar motion and no constant screw. Seen from the gear the thread stays in mesh: each turn of
it keeps to the tooth space it would cut, so the sides of what it sweeps are the curved flanks of
the gear's teeth, generated, and its contact with them runs across its curved flanks and ends on
its sharp crest and root edges. The spiroid asks the same thirty times over a whole turn of the
gear, cut from a ring; this asks it once, over one turn of the worm, as a solid.

**The worm's axis** is the line through (0, 30, 6) along the x axis. For a point p write x for its
x coordinate, r for its distance from the worm's axis, and θ for its angle about the axis,
right-handed about +x: (y − 30, z − 6) = r·(cos θ, sin θ). The worm's pitch cone has radius
R(x) = 6 + x·tan 5° at x: it widens at 5° toward +x.

**The tool** is the stretch of the spiroid's thread between x = 30 and x = 40: the points with
30 ≤ x ≤ 40, |r − R(x)| ≤ 2.5 and |ξ| ≤ π/2 − (r − R(x))·tan 20°, where ξ is x − θ reduced to the
interval [−π, π) by a multiple of 2π. It is a right-hand thread of lead 2π, one start, on a cone:
its section by any plane through the axis is a row of trapezoids 2π apart (a rack of module 2),
each π wide at the pitch cone, from 2.5 inside it to 2.5 outside, its sides 20° from square to the
axis, cut off by the planes x = 30 and x = 40 (a turn and about three fifths). Its tips and roots
are cones, and it has no core: between its turns there is nothing.

**The motion.** The worm turns by t about its axis, right-handed about +x (from +y toward +z),
while the gear turns by t/30 about the z axis. Seen from the gear, the thread at t is turned by t
about the worm's axis and then by −t/30 about the z axis. t runs from 0 to 2π: one turn of the
worm, 12° of the gear. Build everything the thread passes through, seen from the gear.

**As a set:**

$$\bigcup_{t \in [0,\,2\pi]} R_z(-\tfrac{t}{30})\,R_W(t)\,T$$

where T is the thread, W the worm's axis, $R_W(t)$ the turn by t about it and $R_z$ a turn about
the z axis.
