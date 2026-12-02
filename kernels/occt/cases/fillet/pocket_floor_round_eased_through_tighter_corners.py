"""A pocket's floor round wider than its corners, eased through them. The block from (−40, −40, 0)
to (40, 40, 16) less a pocket: the square from (−25, −25) to (25, 25) with its corners rounded to
radius 4, cut down from the top to the floor z = 6. The rim of the pocket's floor rounded, filling:
6 at the middle of each side, falling linearly to 4 at each end of the side, and 4 round each
corner, an eighth of the ball of radius 4 about (±21, ±21, 10)."""
import math

from OCP.BRep import BRep_Tool
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_Transform
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.GC import GC_MakeArcOfCircle
from OCP.GeomAbs import GeomAbs_Line
from OCP.TopExp import TopExp
from OCP.gp import gp_Pnt, gp_Trsf, gp_Vec

from bench import Refused
from rims import edges_at_height, prism

HALF = 25
CORNER = 4
FLOOR = 6
TOP = 16
ROUND = 6  # at the middle of each side
TOLERANCE = 1e-7


def outline():
    """The pocket's outline in z = 0, each side split at its middle, so the radius can rise along
    one half and fall along the other."""
    a, r = HALF, CORNER
    c, q = a - r, r / math.sqrt(2)
    sides = [((-c, -a), (0, -a), (c, -a)), ((a, -c), (a, 0), (a, c)),
             ((c, a), (0, a), (-c, a)), ((-a, c), (-a, 0), (-a, -c))]
    arcs = [((c, -a), (c + q, -c - q), (a, -c)), ((a, c), (c + q, c + q), (c, a)),
            ((-c, a), (-c - q, c + q), (-a, c)), ((-a, -c), (-c - q, -c - q), (-c, -a))]
    edges = []
    for (p0, pm, p1), (b0, bm, b1) in zip(sides, arcs):
        edges.append(BRepBuilderAPI_MakeEdge(gp_Pnt(*p0, 0), gp_Pnt(*pm, 0)).Edge())
        edges.append(BRepBuilderAPI_MakeEdge(gp_Pnt(*pm, 0), gp_Pnt(*p1, 0)).Edge())
        arc = GC_MakeArcOfCircle(gp_Pnt(*b0, 0), gp_Pnt(*bm, 0), gp_Pnt(*b1, 0)).Value()
        edges.append(BRepBuilderAPI_MakeEdge(arc).Edge())
    return edges


def build():
    lift = gp_Trsf()
    lift.SetTranslation(gp_Vec(0, 0, FLOOR))
    pocket = BRepBuilderAPI_Transform(prism(outline(), TOP - FLOOR + 1), lift).Shape()
    block = BRepPrimAPI_MakeBox(gp_Pnt(-40, -40, 0), gp_Pnt(40, 40, TOP)).Shape()
    part = BRepAlgoAPI_Cut(block, pocket).Shape()
    rim = edges_at_height(part, FLOOR)
    fillet = BRepFilletAPI_MakeFillet(part)
    fillet.Add(CORNER, rim[0])  # the rim's twelve edges, one tangent chain
    # A linear law along each half side, from 4 at the corner's seam to 6 at the side's middle
    # (where the point lies on x = 0 or y = 0); 4 round each corner.
    for i in range(1, fillet.NbEdges(1) + 1):
        edge = fillet.Edge(1, i)
        if BRepAdaptor_Curve(edge).GetType() == GeomAbs_Line:
            first = BRep_Tool.Pnt_s(TopExp.FirstVertex_s(edge))
            at_middle = abs(first.X()) < TOLERANCE or abs(first.Y()) < TOLERANCE
            fillet.SetRadius(ROUND if at_middle else CORNER, CORNER if at_middle else ROUND, 1, i)
        else:
            fillet.SetRadius(CORNER, 1, i)
    fillet.Build()
    if not fillet.IsDone():
        raise Refused("BRepFilletAPI_MakeFillet could not round the floor's rim")
    return fillet.Shape()
