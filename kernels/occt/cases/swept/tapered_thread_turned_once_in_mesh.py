"""A short tapered worm thread turned once in mesh. A worm's thread on a cone, cut short to a turn
and a half, turned once about its axis while the face gear it would mesh with turns a thirtieth as
far, and the solid it passes through seen from the gear. No blank is cut.

The worm's axis is the line through (0, 30, 6) along the x axis; its pitch cone has radius
R(x) = 6 + x·tan 5°. The tool is the spiroid's thread between x = 30 and x = 40: a right-hand,
single-start thread of lead 2π on that cone, its section a rack of module 2 with 20° sides, 2.5
either side of the pitch cone. The worm turns by t about its axis while the gear turns by t/30
about the z axis, t from 0 to 2π; build everything the thread passes through, seen from the
gear."""
from bench import Refused


def build():
    # The tapered thread itself occt could make (a pipe shell of the rack's trapezoid along a conical
    # helix, its trihedron held to the axis), but not what it fills as it turns about its axis while
    # that axis turns about the gear's: OCCT's sweeps slide, turn or carry a shape along a path, and
    # the walls the thread's flanks sweep under that motion are an envelope.
    raise Refused("occt has no sweep of a solid under two turns about skew axes at once, and a "
                  "tapered thread's flanks under them are an envelope occt has no operation to "
                  "find")
