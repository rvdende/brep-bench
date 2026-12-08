"""A block with a blind bore, grown. A block `length` x `width` x `height` from
(-length/2, -width/2, 0), its twelve edges rounded to `fillet`, with a blind bore of diameter
`diameter` down its z axis from the top, `depth` deep, grown by `growth`: every point within
`growth` of it. Its numbers from BREP_BENCH_PARAMS, the public instance's where not given
(offset/blind-bored-block-grown-past-its-bore)."""
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused
from offset import less, offset
from params import param

LENGTH = param("length", 20)
WIDTH = param("width", 20)
HEIGHT = param("height", 10)
FILLET = param("fillet", 0)
BORE_RADIUS = param("diameter", 6) / 2
DEPTH = param("depth", 8)
GROWTH = param("growth", 4)


def build():
    block = BRepPrimAPI_MakeBox(gp_Pnt(-LENGTH / 2, -WIDTH / 2, 0),
                                gp_Pnt(LENGTH / 2, WIDTH / 2, HEIGHT)).Shape()
    if FILLET > 0:
        rounds = BRepFilletAPI_MakeFillet(block)
        edges = TopExp_Explorer(block, TopAbs_EDGE)
        while edges.More():
            rounds.Add(FILLET, TopoDS.Edge(edges.Current()))
            edges.Next()
        rounds.Build()
        if not rounds.IsDone():
            raise Refused("BRepFilletAPI_MakeFillet could not round the block's edges")
        block = rounds.Shape()
    floor = HEIGHT - DEPTH
    # The drill runs from the floor on past the top, by the block's height.
    drill = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, floor), gp.DZ_s()), BORE_RADIUS,
                                     DEPTH + HEIGHT).Shape()
    # BRepOffsetAPI_MakeOffsetShape reports itself done but makes no shape (a null one), as for
    # offset/drilled-plate-grown-past-its-hole, where a face it moves vanishes; `offset` refuses it.
    return offset(less(block, drill, "the bore"), GROWTH)
