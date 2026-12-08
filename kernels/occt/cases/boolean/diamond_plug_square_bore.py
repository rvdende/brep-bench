"""A diamond plug in a square through-bore. The stock is the box [-2, 2] x [-2, 2] x [0, 1], with a
square bore [-1, 1] x [-1, 1] cut through its full height. Fuse it with a prism of height 1 on the
same z interval over the diamond |x| + |y| <= 3/2. The result is one solid with four triangular
through-holes."""
from fractions import Fraction

from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakePrism
from OCP.gp import gp_Pnt, gp_Vec

from bench import Refused

R = Fraction(3, 2)


def plug(r):
    r = float(r)
    poly = BRepBuilderAPI_MakePolygon()
    for x, y in ((r, 0), (0, r), (-r, 0), (0, -r)):
        poly.Add(gp_Pnt(x, y, 0))
    poly.Close()
    face = BRepBuilderAPI_MakeFace(poly.Wire()).Face()
    return BRepPrimAPI_MakePrism(face, gp_Vec(0, 0, 1)).Shape()


def build(r=R):
    stock = BRepPrimAPI_MakeBox(gp_Pnt(-2, -2, 0), gp_Pnt(2, 2, 1)).Shape()
    bore = BRepPrimAPI_MakeBox(gp_Pnt(-1, -1, -1), gp_Pnt(1, 1, 2)).Shape()
    cut = BRepAlgoAPI_Cut(stock, bore)
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the bore")
    fuse = BRepAlgoAPI_Fuse(cut.Shape(), plug(r))
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the plug")
    return fuse.Shape()
