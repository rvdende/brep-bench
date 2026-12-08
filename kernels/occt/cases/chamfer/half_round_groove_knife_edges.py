"""A block grooved to two knife edges, both chamfered. A block from the origin to (10, 10, 30).
Cut from it the cylinder of radius 5 whose axis is the line x = 5, z = 30 along y, the middle of
the top face. The cylinder's diameter is the top face's whole width, so the whole top face goes,
and the half-round groove meets each side wall, x = 0 and x = 10, tangentially along the top
edge, z = 30: two knife edges. Chamfer both knife edges with the same distance 3 on both faces.

Each distance is measured in a straight line from the edge, in the plane square to it (y
constant). At x = 0 the chamfer meets the wall along z = 27, and the groove along the line 3 from
the edge in a straight line, the chord 3 long: x = 0.9, z = 30 − (3/10)√91 ≈ 27.138. The chamfer
is the plane through those two lines. The chamfer at x = 10 is its mirror in x = 5."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepFilletAPI import BRepFilletAPI_MakeChamfer
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused
from blend import edges_where

WIDTH, DEPTH, HEIGHT = 10, 10, 30
GROOVE = 5
DISTANCE = 3
TOLERANCE = 1e-7


def build():
    block = BRepPrimAPI_MakeBox(WIDTH, DEPTH, HEIGHT).Shape()
    # The groove's cylinder runs past both ends of the block.
    axis = gp_Ax2(gp_Pnt(WIDTH / 2, -1, HEIGHT), gp_Dir(0, 1, 0))
    groove = BRepPrimAPI_MakeCylinder(axis, GROOVE, DEPTH + 2).Shape()
    cut = BRepAlgoAPI_Cut(block, groove)
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the groove")
    grooved = cut.Shape()
    # The knife edges: along y at z = 30, on the walls x = 0 and x = 10.
    knives = edges_where(grooved, lambda p: abs(p.Z() - HEIGHT) < TOLERANCE
                         and min(abs(p.X()), abs(p.X() - WIDTH)) < TOLERANCE)
    assert len(knives) == 2, f"{len(knives)} knife edges"
    chamfer = BRepFilletAPI_MakeChamfer(grooved)
    for knife in knives:
        chamfer.Add(DISTANCE, knife)
    chamfer.Build()
    if not chamfer.IsDone():
        raise Refused("BRepFilletAPI_MakeChamfer could not chamfer the two knife edges")
    return chamfer.Shape()
