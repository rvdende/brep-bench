"""A drafted cross's inside corners filled on into its rounds. Two bars standing on z = 0, each 40
high with its walls leaning 2° in as they rise, one on the rectangle from (−60, −20) to (60, 20) and
the other on the rectangle from (−20, −60) to (20, 60), every edge of each rounded to 8, are united.
Their four inside corners, upright creases where a wall of one meets a wall of the other, running
on between the bars' rounds of their top and bottom edges to the top face and the bottom, are filled
with radius 8, each fill carried along the whole crease."""
import math

from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakePolygon
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.gp import gp_Pnt

from blend import edges_where, rounded
from bench import Refused

HEIGHT = 40
DRAFT = 2
ROUND = 8
BAR = (60, 20)  # half-length and half-width at the foot


def rectangle(a, b, z):
    polygon = BRepBuilderAPI_MakePolygon()
    for x, y in [(-a, -b), (a, -b), (a, b), (-a, b)]:
        polygon.Add(gp_Pnt(x, y, z))
    polygon.Close()
    return polygon.Wire()


def bar(a, b):
    """The bar on the rectangle from (−a, −b) to (a, b), its walls leaning in as they rise (a ruled
    loft of its foot and its top, four planes), every edge rounded."""
    inset = HEIGHT * math.tan(math.radians(DRAFT))
    loft = BRepOffsetAPI_ThruSections(True, True)
    loft.AddWire(rectangle(a, b, 0))
    loft.AddWire(rectangle(a - inset, b - inset, HEIGHT))
    loft.Build()
    sharp = loft.Shape()
    return rounded(sharp, ROUND, edges_where(sharp, lambda p: True), "a bar's edges")


def build():
    a, b = BAR
    fuse = BRepAlgoAPI_Fuse(bar(a, b), bar(b, a))
    fuse.Build()
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse could not unite the bars")
    cross = fuse.Shape()
    # the creases, each picked by its middle: in a plane x = ±y, within the crossing, mid-height;
    # the fillet runs on along each tangent chain into the rounds
    creases = edges_where(cross, lambda p: abs(abs(p.X()) - abs(p.Y())) < 1e-6
                          and abs(p.X()) < b and abs(p.Z() - HEIGHT / 2) < HEIGHT / 4)
    if len(creases) != 4:
        raise Refused(f"found {len(creases)} inside creases, not 4")
    return rounded(cross, ROUND, creases, "the cross's inside corners")
