"""A block grooved to two knife edges, both rounded. A block from the origin to (10, 10, 30). Cut
from it the cylinder of radius 5 whose axis is the line x = 5, z = 30 along y, the middle of the
top face. The cylinder's diameter is the top face's whole width, so the whole top face goes, and
the half-round groove meets each side wall, x = 0 and x = 10, tangentially along the top edge,
z = 30: two knife edges. Round both knife edges with a fillet of radius 3."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused
from blend import edges_where, rounded

WIDTH, DEPTH, HEIGHT = 10, 10, 30
GROOVE = 5
RADIUS = 3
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
    return rounded(grooved, RADIUS, knives, "the two knife edges")
